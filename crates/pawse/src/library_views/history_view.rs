use std::collections::HashSet;
use std::rc::Rc;

use audio_engine::EngineEvent;
use chrono::{DateTime, Local, NaiveDate};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Point, Render, SharedString, Size, StatefulInteractiveElement, Styled,
    Subscription, Task, Window, div, px, rems, size,
};
use gpui_component::{
    VirtualListScrollHandle, h_flex,
    scroll::{ScrollableElement, ScrollbarAxis},
    v_flex, v_virtual_list,
};
use music_library::Track;
use nucleo_matcher::{Config, Matcher};
use ui_components::cover_thumb::cover_thumb;
use ui_resources::i18n::home_strings;

use crate::fuzzy::fuzzy_sorted;
use crate::library_service::LibraryEvent;
use crate::library_views::albums_view::no_matches;
use crate::library_views::cover_grid::{self, LIST_PAD_X};
use crate::library_views::track_row::{
    CoverTrackRow, TITLE_MIN_WIDTH, TrackListPrefs, TrackNames, build_haystacks, track_columns,
    unavailable_label,
};
use crate::localization::{LangChanged, tr};
use crate::playback_queue::QueueSource;
use crate::services::Services;
use crate::settings_store::SettingsStore;
use crate::theme_colors::Colors;
use crate::track_list::{
    LIKE_ROW_GROUP, RowButtonColors, add_to_playlist_button, add_to_queue_button, like_button,
    track_duration,
};

const HISTORY_LIMIT: usize = 5000;
const TOP_PADDING: f32 = 12.;
const HEADER_HEIGHT: f32 = 56.;
const DAY_HEIGHT: f32 = 36.;
const TRACK_ROW_HEIGHT: f32 = 44.;
const COVER_SIZE: f32 = 32.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    TopPadding,
    Header,
    Day(usize),
    Track(usize),
}

impl Item {
    fn height(self) -> f32 {
        match self {
            Item::TopPadding => TOP_PADDING,
            Item::Header => HEADER_HEIGHT,
            Item::Day(_) => DAY_HEIGHT,
            Item::Track(_) => TRACK_ROW_HEIGHT + 1.,
        }
    }
}

struct Loaded {
    tracks: Vec<Track>,
    days: Vec<NaiveDate>,
    names: TrackNames,
    haystacks: Vec<String>,
}

pub struct HistoryView {
    tracks_all: Vec<Rc<Track>>,
    days_all: Vec<NaiveDate>,
    names: TrackNames,
    haystacks: Vec<String>,
    row_data: Vec<CoverTrackRow>,
    days: Vec<NaiveDate>,
    day_labels: Vec<SharedString>,
    labelled_on: NaiveDate,
    items: Rc<Vec<Item>>,
    item_sizes: Rc<Vec<Size<Pixels>>>,
    prefs: TrackListPrefs,
    unavailable: Option<SharedString>,
    loaded: bool,
    load_task: Option<Task<()>>,
    filter: String,
    matcher: Matcher,
    current_track_id: Option<i64>,
    is_playing: bool,
    scroll_handle: VirtualListScrollHandle,
    _subscriptions: [Subscription; 5],
}

impl HistoryView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let services = cx.global::<Services>();
        let library_event_bus = services.library_event_bus.clone();
        let engine_event_bus = services.engine_event_bus.clone();
        let lang_event_bus = services.lang_event_bus.clone();
        let playback_status = services.playback_status.clone();
        let current_track_id = services
            .playback_queue
            .borrow()
            .current_track()
            .map(|t| t.id);
        let is_playing = services
            .is_playing
            .load(std::sync::atomic::Ordering::Relaxed);

        let subscriptions = [
            cx.subscribe(
                &library_event_bus,
                |this, _, event: &LibraryEvent, cx| match event {
                    LibraryEvent::HistoryChanged | LibraryEvent::CatalogChanged => this.reload(cx),
                    LibraryEvent::TrackLikedChanged { .. } | LibraryEvent::LikesImported { .. } => {
                        this.patch_likes(event, cx);
                    }
                    _ => {}
                },
            ),
            cx.subscribe(&lang_event_bus, |this, _, _: &LangChanged, cx| {
                this.unavailable = unavailable_label(&this.tracks_all, this.prefs.unavailable);
                this.label_days();
                cx.notify();
            }),
            cx.observe_global::<SettingsStore>(|this, cx| {
                let prefs = TrackListPrefs::read(cx.global::<SettingsStore>());
                if prefs == this.prefs {
                    return;
                }
                let rows_changed = prefs.unavailable != this.prefs.unavailable;
                this.prefs = prefs;
                if rows_changed {
                    this.unavailable = unavailable_label(&this.tracks_all, prefs.unavailable);
                    this.recompute_visible(cx);
                }
                cx.notify();
            }),
            cx.subscribe(&engine_event_bus, |this, _, event: &EngineEvent, cx| {
                let playing = match event {
                    EngineEvent::Playing => true,
                    EngineEvent::Paused | EngineEvent::TrackEnded => false,
                    _ => return,
                };
                if this.is_playing != playing {
                    this.is_playing = playing;
                    cx.notify();
                }
            }),
            cx.subscribe(
                &playback_status,
                |this, status, _: &crate::playback_status::StatusChanged, cx| {
                    let id = status.read(cx).track_id();
                    if this.current_track_id != id {
                        this.current_track_id = id;
                        cx.notify();
                    }
                },
            ),
        ];

        let mut this = Self {
            tracks_all: Vec::new(),
            days_all: Vec::new(),
            names: TrackNames::default(),
            haystacks: Vec::new(),
            row_data: Vec::new(),
            days: Vec::new(),
            day_labels: Vec::new(),
            labelled_on: today(),
            items: Rc::new(Vec::new()),
            item_sizes: Rc::new(Vec::new()),
            prefs: TrackListPrefs::read(cx.global::<SettingsStore>()),
            unavailable: None,
            loaded: false,
            load_task: None,
            filter: String::new(),
            matcher: Matcher::new(Config::DEFAULT),
            current_track_id,
            is_playing,
            scroll_handle: VirtualListScrollHandle::new(),
            _subscriptions: subscriptions,
        };
        this.reload(cx);
        this
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let library = cx.global::<Services>().library.clone();
        let load = cx.background_spawn(async move {
            let (tracks, days): (Vec<Track>, Vec<NaiveDate>) = library
                .play_history(HISTORY_LIMIT)
                .into_iter()
                .map(|entry| (entry.track, local_day(entry.started_at)))
                .unzip();
            let shared: Vec<Rc<Track>> = tracks.iter().cloned().map(Rc::new).collect();
            let names = TrackNames::load(&library, &shared);
            let haystacks = build_haystacks(&shared, &names.artists);
            Loaded {
                tracks,
                days,
                names,
                haystacks,
            }
        });
        self.load_task = Some(cx.spawn(async move |this, cx| {
            let loaded = load.await;
            this.update(cx, |this, cx| this.show(loaded, cx)).ok();
        }));
    }

    fn show(&mut self, loaded: Loaded, cx: &mut Context<Self>) {
        let old_height = self.content_height();
        self.tracks_all = loaded.tracks.into_iter().map(Rc::new).collect();
        self.days_all = loaded.days;
        self.names = loaded.names;
        self.haystacks = loaded.haystacks;
        self.unavailable = unavailable_label(&self.tracks_all, self.prefs.unavailable);
        self.recompute_visible(cx);
        let offset = self.scroll_handle.offset();
        if self.loaded && offset.y < px(0.) {
            let grown = self.content_height() - old_height;
            let y = (offset.y - px(grown)).min(px(0.));
            self.scroll_handle.set_offset(Point::new(offset.x, y));
        }
        self.loaded = true;
        cx.notify();
    }

    fn content_height(&self) -> f32 {
        self.items.iter().map(|item| item.height()).sum()
    }

    fn patch_likes(&mut self, event: &LibraryEvent, cx: &mut Context<Self>) {
        let Some((ids, liked)) = event.liked_update() else {
            return;
        };
        for track in &mut self.tracks_all {
            if ids.contains(&track.id) && track.liked != liked {
                Rc::make_mut(track).liked = liked;
            }
        }
        for row in &mut self.row_data {
            if ids.contains(&row.base.id) {
                row.base.liked = liked;
            }
        }
        cx.notify();
    }

    pub fn filter(&self) -> &str {
        &self.filter
    }

    pub fn set_filter(&mut self, query: &str, cx: &mut Context<Self>) {
        let trimmed = query.trim().to_string();
        if trimmed == self.filter {
            return;
        }
        self.filter = trimmed;
        self.recompute_visible(cx);
        cover_grid::scroll_to_top(&self.scroll_handle);
        cx.notify();
    }

    fn recompute_visible(&mut self, cx: &mut Context<Self>) {
        let mut order: Vec<usize> = if self.filter.is_empty() {
            (0..self.tracks_all.len()).collect()
        } else {
            fuzzy_sorted(
                &mut self.matcher,
                &self.filter,
                self.haystacks
                    .iter()
                    .enumerate()
                    .map(|(ix, h)| (ix, h.as_str())),
            )
        };
        order.sort_unstable();
        order.retain(|&ix| self.prefs.unavailable || self.tracks_all[ix].available);

        let row_days: Vec<NaiveDate> = order.iter().map(|&ix| self.days_all[ix]).collect();
        let services = cx.global::<Services>();
        let mut cover_cache = services.cover_art_cache.borrow_mut();
        self.row_data = order
            .into_iter()
            .map(|ix| {
                CoverTrackRow::from_track(
                    &self.tracks_all[ix],
                    ix,
                    &self.names,
                    &mut cover_cache,
                    &services.library,
                )
            })
            .collect();
        drop(cover_cache);

        let (items, days) = day_items(&row_days);
        self.item_sizes = Rc::new(
            items
                .iter()
                .map(|item| size(px(300.), px(item.height())))
                .collect(),
        );
        self.items = Rc::new(items);
        self.days = days;
        self.label_days();
    }

    fn label_days(&mut self) {
        self.labelled_on = today();
        self.day_labels = self
            .days
            .iter()
            .map(|&day| day_label(day, self.labelled_on))
            .collect();
    }

    fn play(&mut self, clicked: usize, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<i64> = self.tracks_all.iter().map(|track| track.id).collect();
        let (order, index) = queue_order(&ids, clicked);
        let tracks = order
            .into_iter()
            .map(|ix| self.tracks_all[ix].clone())
            .collect();
        crate::track_list::play_replacing_queue(tracks, index, QueueSource::Unknown, window, cx);
    }
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn local_day(at: u64) -> NaiveDate {
    DateTime::from_timestamp(at as i64, 0)
        .unwrap_or_default()
        .with_timezone(&Local)
        .date_naive()
}

fn day_label(day: NaiveDate, today: NaiveDate) -> SharedString {
    let strings = home_strings();
    if day == today {
        strings.today.clone()
    } else if Some(day) == today.pred_opt() {
        strings.yesterday.clone()
    } else {
        day.format(&strings.date_format).to_string().into()
    }
}

fn day_items(row_days: &[NaiveDate]) -> (Vec<Item>, Vec<NaiveDate>) {
    let mut items = vec![Item::TopPadding, Item::Header];
    let mut days: Vec<NaiveDate> = Vec::new();
    for (row, day) in row_days.iter().enumerate() {
        if days.last() != Some(day) {
            items.push(Item::Day(days.len()));
            days.push(*day);
        }
        items.push(Item::Track(row));
    }
    (items, days)
}

fn queue_order(ids: &[i64], clicked: usize) -> (Vec<usize>, usize) {
    let mut seen = HashSet::with_capacity(ids.len());
    let after: Vec<usize> = (clicked..ids.len())
        .filter(|&ix| seen.insert(ids[ix]))
        .collect();
    let mut order: Vec<usize> = (0..clicked).filter(|&ix| seen.insert(ids[ix])).collect();
    let index = order.len();
    order.extend(after);
    (order, index)
}

struct RowParams {
    border: Hsla,
    list_hover: Hsla,
    muted: Hsla,
    muted_fg: Hsla,
    liked_enabled: bool,
    playlists_enabled: bool,
    prefs: TrackListPrefs,
    buttons: RowButtonColors,
}

impl Render for HistoryView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.labelled_on != today() {
            self.label_days();
        }
        let muted_fg = Colors::muted_foreground(cx);
        let title = || {
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(home_strings().history.clone())
        };

        if self.row_data.is_empty() {
            let page = v_flex()
                .size_full()
                .child(div().px_4().pt_3().pb_2().child(title()));
            if !self.loaded {
                return page;
            }
            if !self.tracks_all.is_empty() && !self.filter.is_empty() {
                return page.child(no_matches(tr().no_tracks_match.clone()));
            }
            let message = self
                .unavailable
                .clone()
                .unwrap_or_else(|| home_strings().history_empty.clone());
            return page.child(div().px_4().text_color(muted_fg).child(message));
        }

        let settings = cx.global::<SettingsStore>();
        let p = RowParams {
            border: Colors::border(cx),
            list_hover: Colors::list_hover(cx),
            muted: Colors::muted(cx),
            muted_fg,
            liked_enabled: settings.liked_enabled(),
            playlists_enabled: settings.playlists_enabled(),
            prefs: self.prefs,
            buttons: RowButtonColors::from_cx(cx),
        };
        let items = self.items.clone();
        v_flex()
            .size_full()
            .relative()
            .child(
                v_virtual_list(
                    cx.entity().clone(),
                    "history_list",
                    self.item_sizes.clone(),
                    move |view, visible_range, _window, cx| {
                        visible_range
                            .map(|ix| match items[ix] {
                                Item::TopPadding => {
                                    div().w_full().h(px(TOP_PADDING)).into_any_element()
                                }
                                Item::Header => h_flex()
                                    .w_full()
                                    .h(px(HEADER_HEIGHT))
                                    .px_4()
                                    .gap_3()
                                    .items_center()
                                    .child(title())
                                    .children(view.unavailable.clone().map(|label| {
                                        div().text_sm().text_color(p.muted_fg).child(label)
                                    }))
                                    .into_any_element(),
                                Item::Day(day) => cover_grid::section_header(
                                    view.day_labels[day].clone(),
                                    LIST_PAD_X,
                                    DAY_HEIGHT,
                                    p.border,
                                )
                                .into_any_element(),
                                Item::Track(row) => history_row(view, row, &p, cx),
                            })
                            .collect::<Vec<_>>()
                    },
                )
                .track_scroll(&self.scroll_handle)
                .flex_1(),
            )
            .scrollbar(&self.scroll_handle, ScrollbarAxis::Vertical)
    }
}

fn history_row(
    view: &HistoryView,
    row_ix: usize,
    p: &RowParams,
    cx: &mut Context<HistoryView>,
) -> AnyElement {
    let row = &view.row_data[row_ix];
    let track_id = row.base.id;
    let track_all_ix = row.track_all_ix;
    let is_current = Some(track_id) == view.current_track_id;
    let track_for_queue = view.tracks_all[track_all_ix].clone();

    let leading = if is_current {
        let icon = if view.is_playing {
            "icons/play.svg"
        } else {
            "icons/pause.svg"
        };
        div()
            .size(px(COVER_SIZE))
            .flex()
            .items_center()
            .justify_center()
            .child(
                gpui::svg()
                    .path(icon)
                    .size(px(12.))
                    .text_color(Colors::foreground(cx)),
            )
            .into_any_element()
    } else {
        cover_thumb(row.cover.as_ref(), COVER_SIZE, 3., p.muted, p.muted_fg)
    };

    let row_el = h_flex()
        .group(LIKE_ROW_GROUP)
        .w_full()
        .h(px(TRACK_ROW_HEIGHT))
        .pl_4()
        .pr_2()
        .gap_2()
        .items_center()
        .border_b(px(1.))
        .border_color(p.border)
        .when(is_current, |s| crate::track_list::current_row(s, cx))
        .when(!row.base.available, |s| s.opacity(0.45))
        .hover(|s| s.bg(p.list_hover))
        .child(leading)
        .child(
            div()
                .flex_1()
                .min_w(rems(TITLE_MIN_WIDTH))
                .overflow_hidden()
                .text_ellipsis()
                .text_sm()
                .when(is_current, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(row.base.title.clone()),
        );
    track_columns(row_el, row, p.prefs, p.muted_fg)
        .when(p.playlists_enabled, |el| {
            el.child(add_to_playlist_button(track_id, &p.buttons))
        })
        .when(p.liked_enabled, |el| {
            el.child(like_button(track_id, row.base.liked, &p.buttons))
        })
        .child(track_duration(cx, row.base.duration.clone()))
        .child(add_to_queue_button(track_for_queue, 26., 16., &p.buttons))
        .id(ElementId::NamedInteger("history-row".into(), row_ix as u64))
        .on_click(cx.listener(move |this, _, window, cx| this.play(track_all_ix, window, cx)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 3, d).unwrap()
    }

    #[test]
    fn a_day_opens_once_before_its_first_row() {
        let (items, days) = day_items(&[day(5), day(5), day(3)]);
        assert_eq!(
            items,
            [
                Item::TopPadding,
                Item::Header,
                Item::Day(0),
                Item::Track(0),
                Item::Track(1),
                Item::Day(1),
                Item::Track(2),
            ]
        );
        assert_eq!(days, [day(5), day(3)]);
    }

    #[test]
    fn only_the_last_two_days_are_named() {
        let strings = home_strings();
        assert_eq!(day_label(day(5), day(5)), strings.today);
        assert_eq!(day_label(day(4), day(5)), strings.yesterday);
        assert!(day_label(day(3), day(5)).contains("2026"));
    }

    #[rstest::rstest]
    #[case::from_the_top(0, &[0, 1, 3], 0)]
    #[case::a_repeat_plays_on_from_where_it_was_clicked(2, &[1, 2, 3], 1)]
    #[case::the_oldest(3, &[0, 1, 3], 2)]
    fn the_queue_follows_the_clicked_row_and_drops_repeats(
        #[case] clicked: usize,
        #[case] order: &[usize],
        #[case] index: usize,
    ) {
        let ids = [10, 20, 10, 30];
        assert_eq!(queue_order(&ids, clicked), (order.to_vec(), index));
    }
}
