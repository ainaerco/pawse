mod bars;
mod edge;
mod glow;
mod halo;
mod paint;
mod ramp;
mod rings;
pub mod settings;

use std::sync::Arc;
use std::time::{Duration, Instant};

use audio_output::SignalTap;
use gpui::{
    AppContext, Bounds, Context, DispatchPhase, Font, Hsla, InteractiveElement, IntoElement,
    MouseExitEvent, MouseMoveEvent, ParentElement, Pixels, Point, Render, RenderImage,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Task, Window, canvas, div,
    point,
};
use gpui_component::ActiveTheme;
use spectrum::{Analyzer, Beat, Heard, Settings, ZONES};

use crate::frame_grid;
use crate::services::Services;
use crate::settings_store::{SettingsStore, SpectrumFrameRate, SpectrumStyle};
use crate::theme_colors::Colors;
use edge::Edge;
use glow::Glow;
pub use glow::{Cover, GlowFrame, Room, glow_under};
use paint::{Area, Coloring, Frame, Palette};
use ramp::Ramp;

pub const WIDE_MAX_WIDTH: f32 = 1_200.;
pub const COVER_FRACTION: f32 = 0.3;

const IDLE_POLL: Duration = Duration::from_millis(250);
const LATENCY_REFRESH: Duration = Duration::from_secs(3);
const MOTION_REFRESH: Duration = Duration::from_secs(3);
const ZONE_TEXT_REFRESH: Duration = Duration::from_millis(125);
const HIDDEN_AFTER: Duration = Duration::from_secs(1);
const DEFAULT_POINTS: usize = 256;
const MAX_POINTS: usize = 1_024;

pub struct Block {
    pub gap: f32,
    min: f32,
    share: f32,
    max: f32,
}

impl Block {
    pub fn fit(&self, stack: f32, keep: f32) -> Option<f32> {
        let height = (stack * self.share)
            .clamp(self.min, self.max)
            .min(stack - keep - self.gap);
        (height >= self.min).then_some(height)
    }

    /// How far the box reaches past the cover on every side, gap included, in a room this big.
    pub fn reach(&self, room_w: f32, room_h: f32, keep: f32) -> Option<f32> {
        let room = room_w.min(room_h);
        let length = (room * self.share)
            .clamp(self.min, self.max)
            .min((room - keep) / 2. - self.gap);
        (length >= self.min).then_some(self.gap + length)
    }
}

pub enum Placement {
    Overlay,
    Below(Block),
    Strip(Block),
    Around(Block),
    /// The whole cover.
    OnCover,
}

pub fn placement(style: SpectrumStyle) -> Placement {
    match style {
        SpectrumStyle::Cover => Placement::Overlay,
        SpectrumStyle::Silhouette => Placement::Strip(Block {
            gap: 0.,
            min: 40.,
            share: 0.09,
            max: 112.,
        }),
        SpectrumStyle::Zones => Placement::Below(Block {
            gap: 22.,
            min: 110.,
            share: 0.22,
            max: 260.,
        }),
        SpectrumStyle::Analyzer => Placement::Below(Block {
            gap: 26.,
            min: 210.,
            share: 0.38,
            max: 420.,
        }),
        SpectrumStyle::Bars | SpectrumStyle::Led | SpectrumStyle::Mirror => {
            Placement::Below(Block {
                gap: 14.,
                min: 96.,
                share: 0.2,
                max: 240.,
            })
        }
        SpectrumStyle::Circle => Placement::OnCover,
        SpectrumStyle::Rays => Placement::Around(Block {
            gap: 0.,
            min: 24.,
            share: 0.09,
            max: 90.,
        }),
    }
}

/// Whether the style can colour its bars by the cover's edge: those that point at it.
pub fn takes_edge_colors(style: SpectrumStyle) -> bool {
    matches!(style, SpectrumStyle::Rays | SpectrumStyle::Circle)
}

fn release_seconds(style: SpectrumStyle) -> f32 {
    match style {
        SpectrumStyle::Cover => 0.34,
        SpectrumStyle::Silhouette => 0.3,
        SpectrumStyle::Zones => 0.22,
        SpectrumStyle::Analyzer => 0.16,
        SpectrumStyle::Bars => 0.2,
        SpectrumStyle::Led => 0.16,
        SpectrumStyle::Mirror | SpectrumStyle::Rays | SpectrumStyle::Circle => 0.26,
    }
}

/// Bars that stand further apart than the smoothing is wide would miss what sounds between
/// them, so each then averages the whole slice it stands for.
fn band_settings(style: SpectrumStyle, settings: Settings, count: usize) -> Settings {
    if !paint::is_discrete(style) {
        return settings;
    }
    let octaves = (spectrum::MAX_HZ / spectrum::MIN_HZ).log2();
    let spacing = octaves / count.saturating_sub(1).max(1) as f32;
    Settings {
        smoothing_octaves: settings.smoothing_octaves.max(spacing),
        ..settings
    }
}

pub struct SpectrumView {
    analyzer: Analyzer,
    beat: Beat,
    beat_response: bool,
    /// Whether the picture answers the beat as of the last tick.
    feels_beats: bool,
    glow: Glow,
    /// The system's own setting, and when it was last read.
    motion_reduced: bool,
    motion_at: Option<Instant>,
    track: Option<i64>,
    style: SpectrumStyle,
    settings: Settings,
    coloring: Coloring,
    caps: bool,
    edge_colors: bool,
    /// What the cover view shows as the cover.
    cover: Option<Arc<RenderImage>>,
    edge: Option<Box<Edge>>,
    period: Duration,
    window_active: bool,
    rate: u32,
    legend: SharedString,
    tap: Option<Arc<SignalTap>>,
    wanted: bool,
    cover_luma: f32,
    bounds: Bounds<Pixels>,
    reach: f32,
    scale: f32,
    hover: Option<Point<f32>>,
    readout: Option<(usize, SharedString)>,
    readout_at: Instant,
    zone_text: [SharedString; ZONES.len()],
    zone_text_at: Instant,
    last_tick: Instant,
    painted_at: Instant,
    idle: bool,
    latency_at: Option<Instant>,
    frames: Option<Task<()>>,
    _settings_subscription: Subscription,
}

impl SpectrumView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let settings_subscription =
            cx.observe_global::<SettingsStore>(|this: &mut Self, cx| this.apply_settings(cx));
        let mut view = Self {
            analyzer: Analyzer::new(),
            beat: Beat::default(),
            beat_response: false,
            feels_beats: false,
            glow: Glow::default(),
            motion_reduced: false,
            motion_at: None,
            track: None,
            style: SpectrumStyle::default(),
            settings: Settings::default(),
            coloring: Coloring::Level,
            caps: true,
            edge_colors: false,
            cover: None,
            edge: None,
            period: frame_grid::FAST,
            window_active: true,
            rate: 0,
            legend: SharedString::default(),
            tap: None,
            wanted: false,
            cover_luma: 1.,
            bounds: Bounds::default(),
            reach: 0.,
            scale: 1.,
            hover: None,
            readout: None,
            readout_at: Instant::now(),
            zone_text: std::array::from_fn(|_| SharedString::new_static("—")),
            zone_text_at: Instant::now(),
            last_tick: Instant::now(),
            painted_at: Instant::now(),
            idle: false,
            latency_at: None,
            frames: None,
            _settings_subscription: settings_subscription,
        };
        view.analyzer.set_points(DEFAULT_POINTS);
        view.apply_settings(cx);
        view
    }

    pub fn set_cover_luma(&mut self, luma: f32) {
        self.cover_luma = luma;
    }

    /// The next track's hits are not compared with this one's.
    pub fn set_track(&mut self, track: Option<i64>) {
        if self.track != track {
            self.track = track;
            self.beat.reset();
        }
    }

    /// Decides whether the picture answers the beat now; ends the pulse when it does not.
    fn refresh_beat(&mut self, now: Instant, cx: &mut Context<Self>) {
        let mut feels = self.beat_response && paint::shows_beats(self.style) && !cx.reduce_motion();
        if feels {
            if self
                .motion_at
                .is_none_or(|at| now.duration_since(at) >= MOTION_REFRESH)
            {
                self.motion_at = Some(now);
                self.motion_reduced = window_level::system_reduce_motion();
            }
            feels = !self.motion_reduced;
        }
        self.feels_beats = feels;
        if !feels {
            self.end_beat(cx);
        }
    }

    fn end_beat(&mut self, cx: &mut Context<Self>) {
        self.feels_beats = false;
        self.beat.reset();
        self.glow.release(cx);
    }

    /// The light behind this cover while a beat pulses.
    pub fn glow(
        &mut self,
        cover: Cover,
        room: Room,
        color: Hsla,
        cx: &mut Context<Self>,
    ) -> Option<GlowFrame> {
        if !self.feels_beats {
            return None;
        }
        let pulse = self.beat.pulse();
        self.glow.frame(cover, room, color, pulse, cx)
    }

    pub fn set_cover(&mut self, cover: Option<Arc<RenderImage>>) {
        self.cover = cover.filter(|_| self.edge_colors);
    }

    /// Reads the cover's edge once per cover and background.
    fn refresh_edge(&mut self, background: Hsla) {
        let Some(cover) = &self.cover else {
            self.edge = None;
            return;
        };
        let same = |edge: &Edge| edge.is_of(cover, background);
        if !self.edge.as_deref().is_some_and(same) {
            self.edge = Edge::of(cover, background).map(Box::new);
        }
    }

    /// How far the box reaches past the cover it stands around; 0 for the other placements.
    pub fn set_reach(&mut self, reach: f32) {
        self.reach = reach;
    }

    fn area(&self) -> Area {
        Area {
            width: f32::from(self.bounds.size.width),
            height: f32::from(self.bounds.size.height),
            reach: self.reach,
            scale: self.scale,
        }
    }

    fn clear_hover(&mut self, cx: &mut Context<Self>) {
        if self.hover.take().is_some() {
            self.readout = None;
            cx.notify();
        }
    }

    pub fn set_wanted(&mut self, wanted: bool, cx: &mut Context<Self>) {
        if self.wanted == wanted {
            return;
        }
        self.wanted = wanted;
        if wanted {
            self.last_tick = Instant::now();
            self.painted_at = self.last_tick;
            self.idle = false;
            self.frames = Some(cx.spawn(async move |this, cx| {
                loop {
                    let Ok(wait) = this.update(cx, |view, cx| view.tick(cx)) else {
                        return;
                    };
                    cx.background_executor().timer(wait).await;
                }
            }));
        } else {
            self.frames = None;
            if let Some(tap) = self.tap.take() {
                tap.set_active(false);
            }
            self.analyzer.reset();
            self.end_beat(cx);
            self.motion_at = None;
            self.hover = None;
            self.readout = None;
            self.cover = None;
        }
    }

    fn refresh_readout(&mut self, now: Instant) {
        let count = self.analyzer.frequencies().len();
        let index = self
            .hover
            .filter(|_| paint::has_readout(self.style))
            .and_then(|at| paint::hover_index(self.style, self.area(), at, count));
        let Some(index) = index else {
            self.readout = None;
            return;
        };
        let same = self.readout.as_ref().is_some_and(|(i, _)| *i == index);
        if same && now.duration_since(self.readout_at) < ZONE_TEXT_REFRESH {
            return;
        }
        self.readout_at = now;
        let hz = self.analyzer.frequencies()[index];
        let db = self.analyzer.levels()[index];
        self.readout = Some((index, paint::readout_text(self.style, hz, db)));
    }

    fn apply_settings(&mut self, cx: &mut Context<Self>) {
        let store = cx.global::<SettingsStore>();
        let style = store.spectrum_style();
        let settings = Settings {
            smoothing_octaves: store.spectrum_smoothing().octaves(style),
            tilt_db_per_octave: store.spectrum_tilt().db_per_octave(),
            release_seconds: release_seconds(style),
        };
        self.period = match store.spectrum_frame_rate() {
            SpectrumFrameRate::HighRefresh => frame_grid::FASTEST,
            SpectrumFrameRate::Smooth => frame_grid::FAST,
            SpectrumFrameRate::Efficient => frame_grid::SLOW,
        };
        let edge_colors = takes_edge_colors(style) && store.spectrum_edge_colors();
        let coloring = Coloring::new(
            store.spectrum_color_by_frequency() || edge_colors,
            store.spectrum_shade_by_level(),
        );
        let caps = store.spectrum_peak_caps();
        let beat_response = store.spectrum_beat_response();
        if self.beat_response && !beat_response {
            self.end_beat(cx);
        }
        self.beat_response = beat_response;
        if coloring != self.coloring || caps != self.caps || edge_colors != self.edge_colors {
            self.edge_colors = edge_colors;
            self.coloring = coloring;
            self.caps = caps;
            cx.notify();
        }
        if style == self.style && settings == self.settings && !self.legend.is_empty() {
            return;
        }
        self.style = style;
        self.settings = settings;
        self.analyzer.set_settings(settings);
        self.refresh_legend();
        cx.notify();
    }

    fn refresh_legend(&mut self) {
        let rate = if self.rate > 0 { self.rate } else { 44_100 };
        let (longest, shortest) = (
            spectrum::window_len(rate),
            spectrum::shortest_window_len(rate),
        );
        let fraction = (1. / self.settings.smoothing_octaves).round() as u32;
        let tilt = self.settings.tilt_db_per_octave;
        let tilt = if tilt > 0. {
            format!("tilt +{tilt} dB/oct")
        } else {
            "tilt off".to_string()
        };
        self.legend =
            format!("FFT {longest}–{shortest} · 1/{fraction} oct · {tilt} · zones dBFS RMS").into();
    }

    fn sync_tap(&mut self, cx: &mut Context<Self>) {
        let tap = cx.global::<Services>().player.signal_tap();
        let same = match (&tap, &self.tap) {
            (Some(new), Some(old)) => Arc::ptr_eq(new, old),
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        if let Some(old) = self.tap.take() {
            old.set_active(false);
        }
        if let Some(new) = &tap {
            new.set_active(true);
        }
        self.tap = tap;
        self.beat.reset();
        self.latency_at = None;
    }

    fn refresh_latency(&mut self, cx: &mut Context<Self>) {
        let Some(tap) = &self.tap else {
            return;
        };
        if self
            .latency_at
            .is_some_and(|at| at.elapsed() < LATENCY_REFRESH)
        {
            return;
        }
        let output = cx.global::<Services>().output.clone();
        if !Arc::ptr_eq(tap, &output.signal_tap()) {
            return;
        }
        self.latency_at = Some(Instant::now());
        cx.background_spawn(async move { output.refresh_tap_latency() })
            .detach();
    }

    fn tick(&mut self, cx: &mut Context<Self>) -> Duration {
        self.sync_tap(cx);
        if let Some(count) = paint::point_count(self.style, self.area()) {
            let count = count.clamp(2, MAX_POINTS);
            self.analyzer.set_points(count);
            self.analyzer
                .set_settings(band_settings(self.style, self.settings, count));
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        let read_at = self.tap.as_ref().map_or(0, |tap| tap.sample_rate());
        let heard = self.tap.as_ref().and_then(|tap| {
            tap.read(
                self.analyzer.signal_tail_mut(read_at),
                spectrum::window_len(read_at) / 2,
            )
        });
        self.refresh_beat(now, cx);
        let rate = heard.map(|heard| heard.rate);
        if rate.is_none()
            && self
                .analyzer
                .is_settled(paint::draws_peaks(self.style, self.caps))
            && self.beat.is_settled()
        {
            self.idle = true;
            return IDLE_POLL;
        }
        if std::mem::take(&mut self.idle) {
            self.painted_at = now;
        }
        if now.duration_since(self.painted_at) > HIDDEN_AFTER {
            cx.notify();
            return IDLE_POLL;
        }
        if rate.is_some() {
            self.refresh_latency(cx);
        }
        if let Some(rate) = rate
            && rate != self.rate
        {
            self.rate = rate;
            self.refresh_legend();
        }
        self.analyzer
            .update(rate, heard.map_or(0, |heard| heard.ahead), dt);
        if self.feels_beats {
            let heard = heard.map(|heard| Heard {
                samples: self.analyzer.signal_tail(read_at),
                rate: heard.rate,
                ahead: heard.ahead,
                end: heard.end,
                from: heard.from,
            });
            self.beat.update(heard, dt);
        }
        if self.style == SpectrumStyle::Analyzer
            && now.duration_since(self.zone_text_at) >= ZONE_TEXT_REFRESH
        {
            self.zone_text_at = now;
            for (z, text) in self.zone_text.iter_mut().enumerate() {
                let level = self.analyzer.zone_level(z);
                *text = if level < -90. {
                    SharedString::new_static("—")
                } else {
                    paint::db_value(level).into()
                };
            }
        }
        self.refresh_readout(now);
        cx.notify();
        let period = if cx.reduce_motion() {
            frame_grid::SLOWEST
        } else if self.window_active {
            self.period
        } else {
            self.period.max(frame_grid::FAST)
        };
        frame_grid::wait(period, Duration::ZERO)
    }
}

impl Drop for SpectrumView {
    fn drop(&mut self) {
        if let Some(tap) = self.tap.take() {
            tap.set_active(false);
        }
    }
}

impl Render for SpectrumView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.window_active = window.is_window_active();
        if !cfg!(target_os = "macos") && !window.is_window_hovered() && self.hover.take().is_some()
        {
            self.readout = None;
        }
        // The circle lies on its dark record, whatever the theme is.
        let (fg, bg) = if self.style == SpectrumStyle::Circle {
            (gpui::white(), gpui::black())
        } else {
            (Colors::foreground(cx), Colors::background(cx))
        };
        let palette = Palette {
            accent: Colors::primary(cx),
            fg,
            bg,
            muted: Colors::muted_foreground(cx),
            ramp: Ramp::current(bg, cx),
        };
        self.refresh_edge(bg);
        let ui_font = window.text_style().font();
        let mono_font = Font {
            family: cx.theme().mono_font_family.clone(),
            ..ui_font.clone()
        };
        let name_font = paint::semibold(&ui_font);
        let measure = cx.entity();
        let entity = cx.entity();
        let left = cx.entity();
        div()
            .id("spectrum")
            .size_full()
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if !*hovered {
                    this.clear_hover(cx);
                }
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let at = event.position - this.bounds.origin;
                this.hover = Some(point(f32::from(at.x), f32::from(at.y)));
                this.refresh_readout(Instant::now());
                cx.notify();
            }))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let scale = window.scale_factor();
                        measure.update(cx, |this, _| {
                            this.bounds = bounds;
                            this.scale = scale;
                            this.painted_at = Instant::now();
                        });
                    },
                    move |bounds, (), window, cx| {
                        window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture {
                                left.update(cx, |this, cx| this.clear_hover(cx));
                            }
                        });
                        entity.update(cx, |this, cx| {
                            let frame = Frame {
                                analyzer: &this.analyzer,
                                style: this.style,
                                coloring: this.coloring,
                                caps: this.caps,
                                edge: this.edge.as_deref(),
                                palette,
                                cover_luma: this.cover_luma,
                                pulse: this.beat.pulse(),
                                hovered: this.hover.is_some(),
                                readout: this.readout.as_ref().map(|(i, text)| (*i, text)),
                                zone_text: &this.zone_text,
                                legend: &this.legend,
                                ui_font: &ui_font,
                                name_font: &name_font,
                                mono_font: &mono_font,
                            };
                            paint::draw(&frame, bounds, this.area(), window, cx);
                        });
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn a_ring_keeps_the_cover_and_is_left_out_without_room() {
        let Placement::Around(block) = placement(SpectrumStyle::Rays) else {
            panic!("rays stand around the cover");
        };
        for room in [200., 300., 600., 1_000., 3_000.] {
            let reach = block.reach(room, room * 2., 120.).unwrap();
            assert!(reach >= block.gap + block.min && reach <= block.gap + block.max);
            assert!(room - reach * 2. >= 120. - 1e-3, "{room}: {reach}");
            assert_eq!(block.reach(room * 2., room, 120.), Some(reach));
        }
        assert_eq!(block.reach(160., 900., 120.), None);
    }

    #[test]
    fn sparse_bars_cover_what_lies_between_them() {
        let settings = Settings {
            smoothing_octaves: 1. / 12.,
            ..Settings::default()
        };
        let octaves = |style, count| band_settings(style, settings, count).smoothing_octaves;
        assert!(octaves(SpectrumStyle::Bars, 21) > 0.45);
        assert_eq!(octaves(SpectrumStyle::Bars, 200), 1. / 12.);
        assert_eq!(octaves(SpectrumStyle::Zones, 21), 1. / 12.);
    }

    /// Levels are averages per bin, so pink noise with 3 dB per octave stays level however
    /// wide a bar's band is.
    #[rstest]
    fn pink_noise_is_level_across_the_bars(#[values(24, 100)] count: usize) {
        const RATE: u32 = 48_000;
        let mut seed = 1_u32;
        let mut rows = [0_f32; 16];
        let mut noise = |i: usize| {
            let mut white = || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as f32 / u32::MAX as f32 - 0.5
            };
            let row = (i.trailing_zeros() as usize).min(rows.len() - 1);
            rows[row] = white();
            (rows.iter().sum::<f32>() + white()) / 16.
        };
        let settings = Settings {
            smoothing_octaves: 1. / 6.,
            tilt_db_per_octave: 3.,
            release_seconds: 0.2,
        };
        let mut analyzer = Analyzer::new();
        analyzer.set_points(count);
        analyzer.set_settings(band_settings(SpectrumStyle::Bars, settings, count));
        let mut mean = vec![0_f32; count];
        let (mut at, runs) = (0, 60);
        for _ in 0..runs {
            for sample in analyzer.signal_tail_mut(RATE) {
                at += 1;
                *sample = noise(at);
            }
            analyzer.update(Some(RATE), spectrum::window_len(RATE) / 2, 0.25);
            for (sum, &level) in mean.iter_mut().zip(analyzer.levels()) {
                *sum += level / runs as f32;
            }
        }
        let side = |from: f32, to: f32| {
            let bars: Vec<f32> = analyzer
                .frequencies()
                .iter()
                .zip(&mean)
                .filter(|&(&hz, _)| hz >= from && hz < to)
                .map(|(_, &level)| level)
                .collect();
            bars.iter().sum::<f32>() / bars.len() as f32
        };
        let (low, high) = (side(100., 800.), side(1_500., 10_000.));
        assert!((low - high).abs() < 2., "{low} vs {high}");
    }
}
