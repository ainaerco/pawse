use std::cmp::Reverse;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, AppContext, Context, ElementId, EventEmitter, FontWeight, IntoElement,
    ParentElement, Pixels, Render, SharedString, Size, Styled, Subscription, Task, Window, div, px,
    size,
};
use gpui_component::{
    Icon, Sizable, VirtualListScrollHandle,
    button::{Button, ButtonVariants},
    h_flex,
    scroll::{ScrollableElement, ScrollbarAxis},
    v_flex, v_virtual_list,
};
use music_library::{AlbumSearchEntry, AlbumShelf, AlbumSummary};
use nucleo_matcher::{Config, Matcher};
use ui_resources::i18n::home_strings;

use crate::fuzzy::fuzzy_scored;
use crate::library_service::{LibraryEvent, LibraryService};
use crate::library_views::albums_grid::{TileParams, TileSubtitle, album_tile};
use crate::library_views::albums_view::{
    AlbumSelectedEvent, OpenLibrarySettings, empty_library, has_music_sources, no_matches,
};
use crate::library_views::cover_grid::{
    self, GRID_PAD_X, GridCovers, MeasuredGrid, TILE_GAP, TILE_PAD,
};
use crate::localization::{LangChanged, tr};
use crate::services::Services;
use crate::settings_store::SettingsStore;
use crate::theme_colors::Colors;

const TOP_PADDING: f32 = 8.;
const HEADER_HEIGHT: f32 = 44.;
const SHELF_GAP: f32 = 12.;
const SHELF_LIMIT: usize = 40;
/// Shelves load whole, so a search reaches past the tiles that fit.
const WHOLE_SHELF: usize = u32::MAX as usize;
const WINDOW_SECS: u64 = 90 * 24 * 60 * 60;
const FORGOTTEN_MIN_LISTENS: u32 = 5;

#[derive(Clone, Debug)]
pub struct HistorySelectedEvent;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShelfKind {
    RecentlyPlayed,
    RecentlyAdded,
    MostPlayed,
    Forgotten,
}

impl ShelfKind {
    const ALL: [ShelfKind; 4] = [
        ShelfKind::RecentlyPlayed,
        ShelfKind::RecentlyAdded,
        ShelfKind::MostPlayed,
        ShelfKind::Forgotten,
    ];

    fn query(self, now: u64) -> AlbumShelf {
        let window_start = now.saturating_sub(WINDOW_SECS);
        match self {
            ShelfKind::RecentlyPlayed => AlbumShelf::RecentlyPlayed,
            ShelfKind::RecentlyAdded => AlbumShelf::RecentlyAdded,
            ShelfKind::MostPlayed => AlbumShelf::MostPlayed {
                since: window_start,
            },
            ShelfKind::Forgotten => AlbumShelf::Forgotten {
                before: window_start,
                min_listens: FORGOTTEN_MIN_LISTENS,
            },
        }
    }

    fn title(self) -> SharedString {
        let strings = home_strings();
        match self {
            ShelfKind::RecentlyPlayed => &strings.recently_played,
            ShelfKind::RecentlyAdded => &strings.recently_added,
            ShelfKind::MostPlayed => &strings.most_played,
            ShelfKind::Forgotten => &strings.forgotten,
        }
        .clone()
    }

    fn hint(self) -> Option<SharedString> {
        (self == ShelfKind::MostPlayed).then(|| home_strings().last_90_days.clone())
    }
}

struct Ranked {
    kind: ShelfKind,
    albums: Vec<AlbumSummary>,
}

struct Tile {
    album: AlbumSummary,
    title: SharedString,
    artist: SharedString,
}

struct Shelf {
    kind: ShelfKind,
    tiles: Vec<Tile>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    TopPadding,
    Header(usize),
    Strip(usize),
}

pub struct HomeView {
    ranked: Vec<Ranked>,
    search_entries: Vec<AlbumSearchEntry>,
    /// Only a catalog change needs the search entries read again, not every play.
    search_stale: bool,
    filter: String,
    matcher: Matcher,
    /// What is on screen: the non-empty shelves after the search.
    shelves: Vec<Shelf>,
    loaded: bool,
    items: Rc<Vec<Item>>,
    sizes: Rc<Vec<Size<Pixels>>>,
    measured_width: Pixels,
    columns: usize,
    tile_width: f32,
    rem_size: f32,
    covers: GridCovers,
    load_task: Option<Task<()>>,
    scroll_handle: VirtualListScrollHandle,
    _library_subscription: Subscription,
    _lang_subscription: Subscription,
    _settings_observer: Subscription,
}

impl HomeView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let services = cx.global::<Services>();
        let library_event_bus = services.library_event_bus.clone();
        let lang_event_bus = services.lang_event_bus.clone();
        let access = services.library.library_access();

        let library_subscription = cx.subscribe(
            &library_event_bus,
            |this, _, event: &LibraryEvent, cx| match event {
                LibraryEvent::CatalogChanged => {
                    this.covers.reset();
                    this.search_stale = true;
                    this.reload(cx);
                }
                LibraryEvent::HistoryChanged
                | LibraryEvent::TrackLikedChanged { .. }
                | LibraryEvent::LikesImported { .. } => this.reload(cx),
                LibraryEvent::RemoteSyncFinished {
                    outcome: Ok(report),
                    ..
                } if report.redated > 0 => this.reload(cx),
                _ => {}
            },
        );
        let lang_subscription =
            cx.subscribe(&lang_event_bus, |_, _, _: &LangChanged, cx| cx.notify());
        let settings_observer = cx.observe_global::<SettingsStore>(|this, cx| {
            let rem_size = rem_size(cx);
            if this.rem_size != rem_size {
                this.rem_size = rem_size;
                this.rebuild_items();
                cx.notify();
            }
        });

        let mut this = Self {
            ranked: Vec::new(),
            search_entries: Vec::new(),
            search_stale: true,
            filter: String::new(),
            matcher: Matcher::new(Config::DEFAULT),
            shelves: Vec::new(),
            loaded: false,
            items: Rc::new(Vec::new()),
            sizes: Rc::new(Vec::new()),
            measured_width: px(0.),
            columns: 1,
            tile_width: 0.,
            rem_size: rem_size(cx),
            covers: GridCovers::new(access),
            load_task: None,
            scroll_handle: VirtualListScrollHandle::new(),
            _library_subscription: library_subscription,
            _lang_subscription: lang_subscription,
            _settings_observer: settings_observer,
        };
        this.reload(cx);
        this
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let library = cx.global::<Services>().library.clone();
        let search_stale = self.search_stale;
        let load = cx.background_spawn(async move {
            (
                load_shelves(&library, unix_now()),
                search_stale.then(|| library.album_search_entries()),
            )
        });
        self.load_task = Some(cx.spawn(async move |this, cx| {
            let (ranked, search_entries) = load.await;
            this.update(cx, |this, cx| {
                this.ranked = ranked;
                if let Some(search_entries) = search_entries {
                    this.search_entries = search_entries;
                    this.search_stale = false;
                }
                this.loaded = true;
                this.rebuild_shelves();
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn set_filter(&mut self, query: &str, cx: &mut Context<Self>) {
        let trimmed = query.trim();
        if trimmed == self.filter {
            return;
        }
        self.filter = trimmed.to_string();
        self.rebuild_shelves();
        cover_grid::scroll_to_top(&self.scroll_handle);
        cx.notify();
    }

    fn rebuild_shelves(&mut self) {
        let scores = (!self.filter.is_empty()).then(|| {
            fuzzy_scored(
                &mut self.matcher,
                &self.filter,
                self.search_entries
                    .iter()
                    .map(|entry| (entry.album_id, entry.haystack.as_str())),
            )
            .into_iter()
            .collect()
        });
        self.shelves = self
            .ranked
            .iter()
            .map(|shelf| Shelf {
                kind: shelf.kind,
                tiles: shelf_picks(&shelf.albums, scores.as_ref())
                    .into_iter()
                    .map(|album| Tile {
                        title: album.title.clone().into(),
                        artist: album.artist_name.clone().into(),
                        album: album.clone(),
                    })
                    .collect(),
            })
            .filter(|shelf| !shelf.tiles.is_empty())
            .collect();
        self.rebuild_items();
    }

    fn rebuild_items(&mut self) {
        let strip_height = cover_grid::row_height(self.tile_width, self.rem_size, true) + SHELF_GAP;
        let items = shelf_items(self.shelves.len());
        let sizes = items
            .iter()
            .map(|item| {
                let height = match item {
                    Item::TopPadding => TOP_PADDING,
                    Item::Header(_) => HEADER_HEIGHT,
                    Item::Strip(_) => strip_height,
                };
                size(px(0.), px(height))
            })
            .collect();
        self.items = Rc::new(items);
        self.sizes = Rc::new(sizes);
    }

    fn covers_mut(&mut self) -> &mut GridCovers {
        &mut self.covers
    }

    fn ensure_covers(&mut self, visible: std::ops::Range<usize>, cx: &mut Context<Self>) {
        let columns = self.columns;
        let ids: Vec<i64> = self.items[visible]
            .iter()
            .filter_map(|item| match item {
                Item::Strip(ix) => Some(&self.shelves[*ix]),
                _ => None,
            })
            .flat_map(|shelf| shelf.tiles.iter().take(columns))
            .filter_map(|tile| tile.album.cover_art_id)
            .collect();
        if !ids.is_empty() {
            self.covers
                .ensure(ids.len(), ids.into_iter(), cx, Self::covers_mut);
        }
    }

    fn header(&self, shelf_ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let kind = self.shelves[shelf_ix].kind;
        let muted_fg = Colors::muted_foreground(cx);
        h_flex()
            .w_full()
            .h(px(HEADER_HEIGHT))
            .pl(px(GRID_PAD_X + TILE_PAD))
            .pr(px(GRID_PAD_X))
            .gap_2()
            .items_center()
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(kind.title()),
            )
            .children(
                kind.hint()
                    .map(|hint| div().text_sm().text_color(muted_fg).child(hint)),
            )
            .child(div().flex_1())
            .children((shelf_ix == 0).then(|| history_button(cx)))
            .into_any_element()
    }

    fn strip(&self, shelf_ix: usize, p: &TileParams, cx: &mut Context<Self>) -> AnyElement {
        let shelf = &self.shelves[shelf_ix];
        let cache = cx.global::<Services>().cover_art_cache.clone();
        let mut cache = cache.borrow_mut();
        h_flex()
            .w_full()
            .px(px(GRID_PAD_X))
            .gap(px(TILE_GAP))
            .items_start()
            .children(shelf.tiles.iter().take(self.columns).map(|tile| {
                let album = tile.album.clone();
                album_tile(
                    ElementId::NamedInteger(shelf_id(shelf.kind).into(), tile.album.id as u64),
                    cache.peek_large(tile.album.cover_art_id).as_ref(),
                    tile.title.clone(),
                    Some(tile.artist.clone()),
                    p,
                    cx.listener(move |_, _, _, cx| {
                        cx.emit(AlbumSelectedEvent {
                            album: album.clone(),
                        });
                    }),
                )
            }))
            .into_any_element()
    }
}

fn shelf_id(kind: ShelfKind) -> &'static str {
    match kind {
        ShelfKind::RecentlyPlayed => "home-played",
        ShelfKind::RecentlyAdded => "home-added",
        ShelfKind::MostPlayed => "home-most",
        ShelfKind::Forgotten => "home-forgotten",
    }
}

fn rem_size(cx: &gpui::App) -> f32 {
    f32::from(cx.global::<SettingsStore>().font_scale().px())
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

fn load_shelves(library: &LibraryService, now: u64) -> Vec<Ranked> {
    ShelfKind::ALL
        .into_iter()
        .map(|kind| Ranked {
            kind,
            albums: library.shelf_albums(kind.query(now), WHOLE_SHELF),
        })
        .collect()
}

/// A search puts the best match first, since a shelf shows one row and does not scroll;
/// equal matches keep the shelf's own order.
fn shelf_picks<'a>(
    albums: &'a [AlbumSummary],
    scores: Option<&HashMap<i64, u32>>,
) -> Vec<&'a AlbumSummary> {
    let mut picks: Vec<&AlbumSummary> = match scores {
        None => albums.iter().take(SHELF_LIMIT).collect(),
        Some(scores) => {
            let mut found: Vec<_> = albums
                .iter()
                .filter_map(|album| Some((*scores.get(&album.id)?, album)))
                .collect();
            found.sort_by_key(|(score, _)| Reverse(*score));
            found.into_iter().map(|(_, album)| album).collect()
        }
    };
    picks.truncate(SHELF_LIMIT);
    picks
}

fn shelf_items(shelves: usize) -> Vec<Item> {
    let mut items = vec![Item::TopPadding];
    for ix in 0..shelves {
        items.extend([Item::Header(ix), Item::Strip(ix)]);
    }
    items
}

fn history_button(cx: &mut Context<HomeView>) -> Button {
    Button::new("home-history")
        .ghost()
        .small()
        .icon(Icon::default().path("icons/s1-history.svg"))
        .label(home_strings().history.clone())
        .on_click(cx.listener(|_, _, _, cx| cx.emit(HistorySelectedEvent)))
}

impl MeasuredGrid for HomeView {
    fn measured_width(&self) -> Pixels {
        self.measured_width
    }

    fn set_grid_width(&mut self, width: Pixels) {
        self.measured_width = width;
        let (columns, tile_width) = cover_grid::grid_metrics(f32::from(width));
        self.columns = columns;
        self.tile_width = tile_width;
        self.rebuild_items();
    }
}

impl EventEmitter<AlbumSelectedEvent> for HomeView {}
impl EventEmitter<HistorySelectedEvent> for HomeView {}
impl EventEmitter<OpenLibrarySettings> for HomeView {}

impl Render for HomeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.loaded && self.shelves.is_empty() {
            if self.ranked.iter().any(|shelf| !shelf.albums.is_empty()) {
                return v_flex()
                    .size_full()
                    .child(no_matches(tr().no_albums_match.clone()));
            }
            if !has_music_sources(cx) {
                return empty_library(tr().no_music_sources.clone(), cx);
            }
            return v_flex()
                .size_full()
                .px_4()
                .gap_3()
                .items_start()
                .child(
                    div()
                        .text_color(Colors::muted_foreground(cx))
                        .child(home_strings().empty.clone()),
                )
                .child(history_button(cx));
        }

        let list_area = v_flex()
            .flex_1()
            .min_h(px(0.))
            .relative()
            .overflow_hidden()
            .child(cover_grid::width_probe(cx));
        if !self.loaded || self.measured_width <= px(0.) {
            return v_flex().size_full().child(list_area);
        }

        let tiles = TileParams::new(
            self.tile_width,
            self.rem_size,
            TileSubtitle::Artist,
            Colors::list_hover(cx),
            Colors::secondary(cx),
            Colors::muted_foreground(cx),
        );
        let items = self.items.clone();
        let list_area = list_area
            .child(
                v_virtual_list(
                    cx.entity().clone(),
                    "home_shelves",
                    self.sizes.clone(),
                    move |view, visible_range, _window, cx| {
                        view.ensure_covers(visible_range.clone(), cx);
                        visible_range
                            .map(|ix| match items[ix] {
                                Item::TopPadding => div().into_any_element(),
                                Item::Header(shelf) => view.header(shelf, cx),
                                Item::Strip(shelf) => view.strip(shelf, &tiles, cx),
                            })
                            .collect::<Vec<_>>()
                    },
                )
                .track_scroll(&self.scroll_handle)
                .overflow_x_hidden()
                .flex_1(),
            )
            .scrollbar(&self.scroll_handle, ScrollbarAxis::Vertical);
        v_flex().size_full().child(list_area)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shelf_is_a_header_and_one_strip() {
        assert_eq!(shelf_items(0), [Item::TopPadding]);
        assert_eq!(
            shelf_items(2),
            [
                Item::TopPadding,
                Item::Header(0),
                Item::Strip(0),
                Item::Header(1),
                Item::Strip(1),
            ]
        );
    }

    fn album(id: i64) -> AlbumSummary {
        AlbumSummary {
            id,
            title: id.to_string(),
            year: None,
            cover_art_id: None,
            artist_name: String::new(),
            artist_id: None,
        }
    }

    fn picked(albums: &[AlbumSummary], scores: Option<&HashMap<i64, u32>>) -> Vec<i64> {
        shelf_picks(albums, scores).iter().map(|a| a.id).collect()
    }

    #[test]
    fn a_search_reaches_the_whole_shelf_best_match_first_then_shelf_order() {
        let last = SHELF_LIMIT as i64 + 10;
        let albums: Vec<_> = (1..=last).map(album).collect();
        assert_eq!(
            picked(&albums, None),
            (1..=SHELF_LIMIT as i64).collect::<Vec<_>>()
        );
        let scores = HashMap::from([(5, 50), (2, 50), (last, 90), (999, 90)]);
        assert_eq!(picked(&albums, Some(&scores)), [last, 2, 5]);
        assert!(picked(&albums, Some(&HashMap::new())).is_empty());
    }

    #[test]
    fn the_windowed_shelves_split_time_at_the_same_moment() {
        let now = 100 * 24 * 60 * 60;
        let start = 10 * 24 * 60 * 60;
        assert_eq!(
            ShelfKind::MostPlayed.query(now),
            AlbumShelf::MostPlayed { since: start }
        );
        assert_eq!(
            ShelfKind::Forgotten.query(now),
            AlbumShelf::Forgotten {
                before: start,
                min_listens: 5
            }
        );
    }
}
