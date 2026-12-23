mod draft;

use std::mem::discriminant;
use std::time::Duration;

use gpui::prelude::FluentBuilder;
use gpui::{
    Anchor, AnyElement, App, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Task, Window, div, px,
};
use gpui_component::{
    Disableable, Icon, Selectable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    dialog::{Cancel, Confirm, DialogFooter},
    h_flex,
    input::{Input, InputEvent, InputState},
    menu::{DropdownMenu, PopupMenuItem},
    notification::Notification,
    scroll::ScrollableElement,
    v_flex,
};
use music_library::{
    DateField, DateOp, NumberField, NumberOp, SmartMatch, SmartRules, SmartSort, TextField, TextOp,
};
use ui_resources::i18n::{smart_playlist_strings, view_menu_strings};

use crate::localization::tr;
use crate::services::Services;
use crate::theme_colors::Colors;
use draft::{Field, Op, RuleDraft, Template, read_limit, starts_descending};

const DIALOG_WIDTH: f32 = 680.;
const DIALOG_TOP_FRACTION: f32 = 0.1;
const DIALOG_CHROME_HEIGHT: f32 = 150.;
const MIN_FORM_HEIGHT: f32 = 160.;
const FORM_RIGHT_GAP: f32 = 14.;
const LABEL_WIDTH: f32 = 110.;
const FIELD_WIDTH: f32 = 206.;
const OP_WIDTH: f32 = 216.;
const LIMIT_WIDTH: f32 = 120.;
const COUNT_DEBOUNCE: Duration = Duration::from_millis(250);

const SORTS: [SmartSort; 8] = [
    SmartSort::Artist,
    SmartSort::Title,
    SmartSort::Year,
    SmartSort::Duration,
    SmartSort::Added,
    SmartSort::Plays,
    SmartSort::LastPlayed,
    SmartSort::Random { seed: 0 },
];

struct Row {
    id: usize,
    field: Field,
    op: Op,
    value: Entity<InputState>,
    _subscription: Subscription,
}

struct SmartEditor {
    playlist_id: Option<i64>,
    name: Entity<InputState>,
    matching: SmartMatch,
    rows: Vec<Row>,
    next_row: usize,
    sort: SmartSort,
    descending: bool,
    limit: Entity<InputState>,
    count: Option<SharedString>,
    count_task: Option<Task<()>>,
    scroll: ScrollHandle,
    _subscriptions: [Subscription; 2],
}

pub fn open_new(window: &mut Window, cx: &mut App) {
    let editor = cx.new(|cx| {
        let mut this = SmartEditor::new(None, "", SmartRules::default(), window, cx);
        this.add_row(None, window, cx);
        this
    });
    open(editor, smart_playlist_strings().new.clone(), window, cx);
}

pub fn open_edit(playlist_id: i64, window: &mut Window, cx: &mut App) {
    let library = cx.global::<Services>().library.clone();
    let rules = match library.smart_rules(playlist_id) {
        Ok(Some(rules)) => rules,
        Ok(None) => return,
        Err(e) => {
            log::warn!("{e}");
            window.push_notification(
                Notification::warning(smart_playlist_strings().unreadable.clone()),
                cx,
            );
            return;
        }
    };
    let name = library.playlist_name(playlist_id).unwrap_or_default();
    let editor = cx.new(|cx| SmartEditor::new(Some(playlist_id), &name, rules, window, cx));
    open(editor, smart_playlist_strings().edit.clone(), window, cx);
}

fn open(editor: Entity<SmartEditor>, title: SharedString, window: &mut Window, cx: &mut App) {
    let name = editor.read(cx).name.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        let this = editor.read(cx);
        let ready = this.ready(cx).is_some();
        let saver = editor.clone();
        dialog
            .w(px(DIALOG_WIDTH))
            .close_button(false)
            .title(title.clone())
            .child(editor.clone())
            .footer(
                DialogFooter::new()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .text_color(Colors::muted_foreground(cx))
                            .when(!ready, |el| {
                                el.child(smart_playlist_strings().incomplete.clone())
                            }),
                    )
                    .child(
                        Button::new("cancel")
                            .label(tr().cancel.clone())
                            .on_click(|_, window, cx| window.dispatch_action(Box::new(Cancel), cx)),
                    )
                    .child(
                        Button::new("ok")
                            .label(tr().tag_save.clone())
                            .primary()
                            .disabled(!ready)
                            .on_click(|_, window, cx| {
                                window.dispatch_action(Box::new(Confirm { secondary: false }), cx)
                            }),
                    ),
            )
            .on_ok(move |_, window, cx| save(&saver, window, cx))
    });
    // Opening the dialog takes the focus.
    name.update(cx, |name, cx| name.focus(window, cx));
}

impl SmartEditor {
    fn new(
        playlist_id: Option<i64>,
        name: &str,
        rules: SmartRules,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = name.to_string();
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr().playlist_name.clone())
                .default_value(name)
        });
        let limit = cx.new(|cx| {
            InputState::new(window, cx).placeholder(smart_playlist_strings().no_limit.clone())
        });
        let subscriptions = [
            cx.subscribe(&name, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.subscribe(&limit, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.changed(cx);
                }
            }),
        ];
        let mut this = Self {
            playlist_id,
            name,
            matching: SmartMatch::All,
            rows: Vec::new(),
            next_row: 0,
            sort: SmartSort::Artist,
            descending: false,
            limit,
            count: None,
            count_task: None,
            scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        };
        this.fill(rules, window, cx);
        this
    }

    fn fill(&mut self, rules: SmartRules, window: &mut Window, cx: &mut Context<Self>) {
        self.matching = rules.matching;
        self.sort = rules.sort;
        self.descending = rules.descending;
        let limit = rules.limit.map(|n| n.to_string()).unwrap_or_default();
        self.limit
            .update(cx, |input, cx| input.set_value(limit, window, cx));
        self.rows.clear();
        for rule in &rules.rules {
            self.add_row(Some(RuleDraft::of(rule)), window, cx);
        }
        self.changed(cx);
    }

    fn use_template(&mut self, template: Template, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.name.read(cx).value();
        let typed = typed.trim();
        if typed.is_empty() || Template::ALL.iter().any(|t| template_name(*t) == typed) {
            self.name.update(cx, |name, cx| {
                name.set_value(template_name(template), window, cx)
            });
        }
        self.fill(template.rules(), window, cx);
    }

    fn add_row(&mut self, draft: Option<RuleDraft>, window: &mut Window, cx: &mut Context<Self>) {
        let draft = draft.unwrap_or_else(|| {
            let field = self
                .rows
                .last()
                .map_or(Field::Text(TextField::Artist), |row| row.field);
            RuleDraft {
                field,
                op: field.ops()[0],
                value: String::new(),
            }
        });
        let value = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(draft.field.placeholder())
                .default_value(draft.value)
        });
        let subscription = cx.subscribe(&value, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.changed(cx);
            }
        });
        self.rows.push(Row {
            id: self.next_row,
            field: draft.field,
            op: draft.op,
            value,
            _subscription: subscription,
        });
        self.next_row += 1;
        self.changed(cx);
    }

    fn row(&mut self, id: usize) -> Option<&mut Row> {
        self.rows.iter_mut().find(|row| row.id == id)
    }

    fn set_field(&mut self, id: usize, field: Field, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.row(id) else {
            return;
        };
        let same_kind = discriminant(&row.field) == discriminant(&field);
        // Text stays text, but "10" plays is no year and no length.
        let keeps_value = same_kind && !matches!(field, Field::Number(_)) || row.field == field;
        row.field = field;
        if !same_kind {
            row.op = field.ops()[0];
        }
        row.value.update(cx, |input, cx| {
            input.set_placeholder(field.placeholder(), window, cx);
            if !keeps_value {
                input.set_value("", window, cx);
            }
        });
        self.changed(cx);
    }

    fn set_op(&mut self, id: usize, op: Op, cx: &mut Context<Self>) {
        if let Some(row) = self.row(id) {
            row.op = op;
            self.changed(cx);
        }
    }

    fn set_sort(&mut self, sort: SmartSort, cx: &mut Context<Self>) {
        if discriminant(&sort) != discriminant(&self.sort) {
            self.sort = match sort {
                SmartSort::Random { .. } => fresh_random(),
                sort => sort,
            };
            self.descending = starts_descending(sort);
            cx.notify();
        }
    }

    fn turn_sort(&mut self, cx: &mut Context<Self>) {
        match self.sort {
            SmartSort::Random { .. } => self.sort = fresh_random(),
            _ => self.descending = !self.descending,
        }
        cx.notify();
    }

    /// `None` while a rule or the limit is unfinished.
    fn rules(&self, cx: &App) -> Option<SmartRules> {
        Some(SmartRules {
            matching: self.matching,
            rules: self
                .rows
                .iter()
                .map(|row| {
                    RuleDraft {
                        field: row.field,
                        op: row.op,
                        value: row.value.read(cx).value().to_string(),
                    }
                    .rule()
                })
                .collect::<Option<_>>()?,
            sort: self.sort,
            descending: self.descending,
            limit: read_limit(&self.limit.read(cx).value())?,
        })
    }

    fn ready(&self, cx: &App) -> Option<(String, SmartRules)> {
        let name = self.name.read(cx).value().trim().to_string();
        (!name.is_empty()).then_some((name, self.rules(cx)?))
    }

    /// Recounts the matching tracks once typing pauses.
    fn changed(&mut self, cx: &mut Context<Self>) {
        let rules = self.rules(cx);
        if rules.is_none() {
            self.count = None;
        }
        self.count_task = rules.map(|rules| {
            let library = cx.global::<Services>().library.clone();
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(COUNT_DEBOUNCE).await;
                let count = library.count_smart_rules(rules).await;
                let _ = this.update(cx, |this, cx| {
                    this.count = count.map(|count| tr().n_tracks(count).into());
                    cx.notify();
                });
            })
        });
        cx.notify();
    }
}

/// Whether the dialog may close.
fn save(editor: &Entity<SmartEditor>, window: &mut Window, cx: &mut App) -> bool {
    let this = editor.read(cx);
    let Some((name, rules)) = this.ready(cx) else {
        return false;
    };
    let saved =
        cx.global::<Services>()
            .library
            .save_smart_playlist(this.playlist_id, &name, &rules);
    if !saved {
        window.push_notification(Notification::error(tr().library_update_failed.clone()), cx);
    }
    saved
}

fn fresh_random() -> SmartSort {
    SmartSort::Random {
        seed: rand::random(),
    }
}

fn template_name(template: Template) -> SharedString {
    let s = smart_playlist_strings();
    match template {
        Template::RecentlyAdded => &s.recently_added,
        Template::MostPlayed => &s.most_played,
        Template::Forgotten => &s.forgotten,
        Template::NeverPlayed => &s.never_played,
    }
    .clone()
}

fn field_label(field: Field) -> SharedString {
    let s = smart_playlist_strings();
    let menu = view_menu_strings();
    match field {
        Field::Text(TextField::Title) => &menu.title,
        Field::Text(TextField::Artist) => &menu.artist,
        Field::Text(TextField::Album) => &menu.album,
        Field::Text(TextField::AlbumArtist) => &tr().rule_field_album_artist,
        Field::Text(TextField::Genre) => &menu.genre,
        Field::Number(NumberField::Year) => &menu.year,
        Field::Number(NumberField::DurationSecs) => &s.length,
        Field::Number(NumberField::Plays) => &s.plays,
        Field::Date(DateField::LastPlayed) => &s.last_played,
        Field::Date(DateField::Added) => &s.date_added,
        Field::Liked => &tr().tab_liked,
    }
    .clone()
}

fn op_label(op: Op) -> SharedString {
    let s = smart_playlist_strings();
    match op {
        Op::Text(TextOp::Is) | Op::Number(NumberOp::Is) => &s.is,
        Op::Text(TextOp::IsNot) => &s.is_not,
        Op::Text(TextOp::Contains) => &s.contains,
        Op::Text(TextOp::NotContains) => &s.not_contains,
        Op::Number(NumberOp::AtLeast) => &s.at_least,
        Op::Number(NumberOp::AtMost) => &s.at_most,
        Op::Date(DateOp::WithinDays) => &s.within_days,
        Op::Date(DateOp::NotWithinDays) => &s.not_within_days,
        Op::Liked(true) => &s.yes,
        Op::Liked(false) => &s.no,
    }
    .clone()
}

fn sort_label(sort: SmartSort) -> SharedString {
    let s = smart_playlist_strings();
    let menu = view_menu_strings();
    match sort {
        SmartSort::Artist => &menu.artist,
        SmartSort::Title => &menu.title,
        SmartSort::Year => &menu.year,
        SmartSort::Duration => &s.length,
        SmartSort::Added => &s.date_added,
        SmartSort::Plays => &s.plays,
        SmartSort::LastPlayed => &s.last_played,
        SmartSort::Random { .. } => &s.random,
    }
    .clone()
}

fn direction_label(sort: SmartSort, descending: bool) -> SharedString {
    let s = smart_playlist_strings();
    let menu = view_menu_strings();
    let (up, down) = match sort {
        SmartSort::Artist | SmartSort::Title => (&menu.a_to_z, &menu.z_to_a),
        SmartSort::Year | SmartSort::Added | SmartSort::LastPlayed => {
            (&menu.oldest_first, &menu.newest_first)
        }
        SmartSort::Duration => (&s.shortest_first, &s.longest_first),
        SmartSort::Plays => (&s.fewest_first, &s.most_first),
        SmartSort::Random { .. } => (&s.reshuffle, &s.reshuffle),
    };
    if descending { down } else { up }.clone()
}

/// A button that opens a list of `choices` and calls `pick` with the chosen one.
fn choice<T: Copy + 'static>(
    button: Button,
    choices: impl Iterator<Item = (T, SharedString, bool)>,
    editor: &Entity<SmartEditor>,
    pick: impl Fn(&mut SmartEditor, T, &mut Window, &mut Context<SmartEditor>) + Copy + 'static,
) -> AnyElement {
    let choices: Vec<_> = choices.collect();
    let current = choices
        .iter()
        .find(|(_, _, checked)| *checked)
        .map(|(_, label, _)| label.clone())
        .unwrap_or_default();
    let editor = editor.clone();
    button
        .small()
        .w_full()
        .label(current)
        .dropdown_caret(true)
        .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, _| {
            choices
                .iter()
                .cloned()
                .fold(menu, |menu, (value, label, checked)| {
                    let editor = editor.clone();
                    menu.item(PopupMenuItem::new(label).checked(checked).on_click(
                        move |_, window, cx| {
                            editor.update(cx, |this, cx| pick(this, value, window, cx));
                        },
                    ))
                })
        })
        .into_any_element()
}

impl SmartEditor {
    fn rule_row(&self, row: &Row, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let editor = cx.entity();
        let (id, field, op) = (row.id, row.field, row.op);
        h_flex()
            .w_full()
            .gap_2()
            .child(
                div().w(px(FIELD_WIDTH)).flex_shrink_0().child(choice(
                    Button::new(("smart-rule-field", id)),
                    Field::ALL
                        .into_iter()
                        .map(|choice| (choice, field_label(choice), choice == field)),
                    &editor,
                    move |this, field, window, cx| this.set_field(id, field, window, cx),
                )),
            )
            .child(
                div().w(px(OP_WIDTH)).flex_shrink_0().child(choice(
                    Button::new(("smart-rule-op", id)),
                    field
                        .ops()
                        .iter()
                        .map(|&choice| (choice, op_label(choice), choice == op)),
                    &editor,
                    move |this, op, _, cx| this.set_op(id, op, cx),
                )),
            )
            .child(div().flex_1().min_w_0().when(field.has_value(), |el| {
                el.child(Input::new(&row.value).small())
            }))
            .child(
                Button::new(("smart-rule-remove", id))
                    .small()
                    .ghost()
                    .icon(Icon::default().path("icons/s1-x.svg"))
                    .tooltip(tr().delete.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.rows.retain(|row| row.id != id);
                        this.changed(cx);
                    })),
            )
    }

    fn form(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let s = smart_playlist_strings();
        let muted = Colors::muted_foreground(cx);
        let editor = cx.entity();
        let label = |text: SharedString| {
            div()
                .w(px(LABEL_WIDTH))
                .flex_shrink_0()
                .text_sm()
                .text_color(muted)
                .child(text)
        };
        let templates = self.playlist_id.is_none().then(|| {
            h_flex()
                .flex_wrap()
                .gap_2()
                .children(Template::ALL.into_iter().enumerate().map(|(ix, template)| {
                    Button::new(("smart-template", ix))
                        .small()
                        .label(template_name(template))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.use_template(template, window, cx)
                        }))
                }))
        });
        let matching = [
            ("smart-match-all", SmartMatch::All, &s.match_all),
            ("smart-match-any", SmartMatch::Any, &s.match_any),
        ]
        .map(|(id, matching, label)| {
            Button::new(id)
                .small()
                .ghost()
                .label(label.clone())
                .selected(self.matching == matching)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.matching = matching;
                    this.changed(cx);
                }))
        });
        let rows: Vec<_> = self
            .rows
            .iter()
            .map(|row| self.rule_row(row, cx).into_any_element())
            .collect();
        let sort = self.sort;
        v_flex()
            .gap_4()
            .children(templates)
            .child(Input::new(&self.name).small())
            .child(
                v_flex()
                    .gap_2()
                    .when(rows.len() > 1, |el| {
                        el.child(h_flex().flex_wrap().gap_1().children(matching))
                    })
                    .children(rows)
                    .child(
                        h_flex()
                            .gap_3()
                            .child(
                                Button::new("smart-rule-add")
                                    .small()
                                    .icon(Icon::default().path("icons/s1-plus.svg"))
                                    .label(s.add_rule.clone())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.add_row(None, window, cx);
                                        if let Some(row) = this.rows.last() {
                                            row.value
                                                .update(cx, |value, cx| value.focus(window, cx));
                                        }
                                    })),
                            )
                            .children(
                                self.count
                                    .clone()
                                    .map(|count| div().text_sm().text_color(muted).child(count)),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(label(view_menu_strings().sort_by.clone()))
                    .child(div().w(px(FIELD_WIDTH)).flex_shrink_0().child(choice(
                        Button::new("smart-sort"),
                        SORTS.into_iter().map(|choice| {
                            (
                                choice,
                                sort_label(choice),
                                discriminant(&choice) == discriminant(&sort),
                            )
                        }),
                        &editor,
                        |this, sort, _, cx| this.set_sort(sort, cx),
                    )))
                    .child(
                        Button::new("smart-sort-direction")
                            .small()
                            .ghost()
                            .icon(Icon::default().path(match sort {
                                SmartSort::Random { .. } => "icons/shuffle.svg",
                                _ => "icons/s1-sort.svg",
                            }))
                            .label(direction_label(sort, self.descending))
                            .on_click(cx.listener(|this, _, _, cx| this.turn_sort(cx))),
                    ),
            )
            .child(
                h_flex().gap_2().child(label(s.limit.clone())).child(
                    div()
                        .w(px(LIMIT_WIDTH))
                        .child(Input::new(&self.limit).small()),
                ),
            )
    }
}

impl Render for SmartEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size().height;
        let reserved = viewport * DIALOG_TOP_FRACTION
            + px(crate::main_view::footer_height(cx) + DIALOG_CHROME_HEIGHT);
        v_flex()
            .relative()
            .overflow_hidden()
            .max_h((viewport - reserved).max(px(MIN_FORM_HEIGHT)))
            .min_h(px(0.))
            .child(
                v_flex()
                    .id("smart-editor-form")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .pr(px(FORM_RIGHT_GAP))
                    .child(self.form(cx)),
            )
            .vertical_scrollbar(&self.scroll)
    }
}
