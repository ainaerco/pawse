use gpui::{
    App, Bounds, Corners, Pixels, Point, Window, fill, linear_color_stop, linear_gradient, point,
    px, size,
};

use super::halo::{Halo, halo};
use super::paint::{
    Align, Area, Frame, OVERLAP, at_level, baseline, device_pixel, parts, readout_line, rect,
    sampled,
};
use crate::settings_store::SpectrumStyle;

const LABEL_ROW: f32 = 18.;
const MAX_BARS: usize = 256;
const GAP_SHARE: f32 = 1. / 3.;
/// The height of a peak's cap and its distance from the bar.
pub(super) const CAP: f32 = 2.;
pub(super) const CAP_ALPHA: f32 = 0.7;
const LED_ROWS: f32 = 20.;
const LED_ROW: (f32, f32) = (6., 12.);

/// Where the bars of one style stand in a box: whole device pixels, so every bar and every
/// gap comes out as wide as the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    pub count: usize,
    pub left: f32,
    pub pitch: f32,
    pub bar: f32,
}

impl Grid {
    pub fn new(style: SpectrumStyle, width: f32, scale: f32) -> Self {
        let (across, min, max) = match style {
            SpectrumStyle::Led => (64., 8., 18.),
            SpectrumStyle::Mirror => (140., 5., 8.),
            _ => (96., 6., 12.),
        };
        let pitch = ((width / across).clamp(min, max) * scale).round().max(2.);
        let gap = (pitch * GAP_SHARE).round().max(1.);
        let room = (width * scale).floor().max(0.);
        let count = (((room + gap) / pitch) as usize).clamp(2, MAX_BARS);
        let used = count as f32 * pitch - gap;
        Self {
            count,
            left: ((room - used) / 2.).floor().max(0.) / scale,
            pitch: pitch / scale,
            bar: (pitch - gap) / scale,
        }
    }

    pub fn x(&self, bar: usize) -> f32 {
        self.left + self.pitch * bar as f32
    }

    pub fn index_at(&self, x: f32) -> Option<usize> {
        let slot = (x - self.left + (self.pitch - self.bar) / 2.) / self.pitch;
        (slot >= 0. && slot < self.count as f32).then_some(slot as usize)
    }
}

/// The rows of an LED meter, counted from the bottom.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rows {
    count: usize,
    pitch: f32,
    lamp: f32,
}

impl Rows {
    fn new(height: f32, scale: f32) -> Self {
        let pitch = ((height / LED_ROWS).clamp(LED_ROW.0, LED_ROW.1) * scale)
            .round()
            .max(2.);
        let gap = (pitch * GAP_SHARE).round().max(1.);
        let room = (height * scale).floor();
        Self {
            count: (((room + gap) / pitch) as usize).max(1),
            pitch: pitch / scale,
            lamp: (pitch - gap) / scale,
        }
    }

    fn lit(&self, share: f32) -> usize {
        ((share * self.count as f32).round() as usize).min(self.count)
    }

    fn top(&self, bottom: f32, row: usize) -> f32 {
        bottom - self.pitch * row as f32 - self.lamp
    }
}

pub fn draw(frame: &Frame, bounds: Bounds<Pixels>, area: Area, window: &mut Window, cx: &mut App) {
    let grid = Grid::new(frame.style, area.width, area.scale);
    let origin = point(
        device_pixel(bounds.origin.x, area.scale),
        device_pixel(bounds.origin.y, area.scale),
    );
    let bottom = f32::from(device_pixel(px(area.height), area.scale));
    if bottom - LABEL_ROW < 2. {
        return;
    }
    let hovered = frame.readout.map(|(index, _)| index);
    if let Some(index) = hovered {
        rect(
            origin,
            grid.x(index) - (grid.pitch - grid.bar) / 2.,
            LABEL_ROW,
            grid.pitch,
            bottom - LABEL_ROW,
            frame.palette.fg.opacity(0.12),
            window,
        );
    }
    if frame.style == SpectrumStyle::Bars {
        baseline(frame, origin, 0., area.width, bottom, window);
    }
    halo(frame, origin, window, |halo| {
        light(frame, grid, bottom, area.scale, halo)
    });
    // One layer: nothing in it overlaps, and gpui then sorts it as a whole, not quad by quad.
    window.paint_layer(|window| match frame.style {
        SpectrumStyle::Led => lamps(frame, origin, grid, bottom, area.scale, window),
        SpectrumStyle::Mirror => mirrored(frame, origin, grid, bottom, area.scale, window),
        _ => columns(frame, origin, grid, bottom, window),
    });
    readout_line(
        frame,
        origin,
        area.width - 4.,
        LABEL_ROW / 2.,
        Align::Right,
        window,
        cx,
    );
}

/// Lights each bar as far as it is drawn, in its own colours.
fn light(frame: &Frame, grid: Grid, bottom: f32, scale: f32, halo: &mut Halo) {
    let height = bottom - LABEL_ROW;
    let rows = Rows::new(height, scale);
    for i in 0..grid.count {
        let level = at_level(frame.style, sampled(frame.analyzer.levels(), i, grid.count));
        if frame.style == SpectrumStyle::Mirror {
            let top = LABEL_ROW + (1. - level) * height / 2.;
            let color = frame.ramp_color(i, grid.count, level);
            halo.rect(
                point(grid.x(i), top),
                grid.bar,
                level * height,
                color,
                level,
            );
            continue;
        }
        let tip = match frame.style {
            SpectrumStyle::Led => rows.lit(level) as f32 / rows.count as f32,
            _ => level,
        };
        for (from, to, _) in parts(tip) {
            let color = frame.ramp_color(i, grid.count, (from + to) / 2.);
            let top = point(grid.x(i), bottom - to * height);
            halo.rect(top, grid.bar, (to - from) * height, color, level);
        }
    }
}

fn columns(frame: &Frame, origin: Point<Pixels>, grid: Grid, bottom: f32, window: &mut Window) {
    let height = bottom - LABEL_ROW;
    let radius = (grid.bar / 4.).min(2.);
    for i in 0..grid.count {
        let level = at_level(frame.style, sampled(frame.analyzer.levels(), i, grid.count));
        let peak = at_level(frame.style, sampled(frame.analyzer.peaks(), i, grid.count));
        if level * height >= 0.5 {
            for (from, to, last) in parts(level) {
                let color = |height| frame.ramp_color(i, grid.count, height);
                let (tip, over) = if last { (radius, 0.) } else { (0., OVERLAP) };
                let tall = (to - from) * height + over;
                window.paint_quad(
                    fill(
                        Bounds::new(
                            point(
                                origin.x + px(grid.x(i)),
                                origin.y + px(bottom - to * height - over),
                            ),
                            size(px(grid.bar), px(tall)),
                        ),
                        linear_gradient(
                            180.,
                            linear_color_stop(color(to), over / tall),
                            linear_color_stop(color(from), 1.),
                        ),
                    )
                    .corner_radii(Corners {
                        top_left: px(tip),
                        top_right: px(tip),
                        ..Default::default()
                    }),
                );
            }
        }
        if frame.caps && peak > 0. {
            rect(
                origin,
                grid.x(i),
                bottom - peak * height - CAP * 2.,
                grid.bar,
                CAP,
                frame.palette.fg.opacity(CAP_ALPHA),
                window,
            );
        }
    }
}

fn lamps(
    frame: &Frame,
    origin: Point<Pixels>,
    grid: Grid,
    bottom: f32,
    scale: f32,
    window: &mut Window,
) {
    let rows = Rows::new(bottom - LABEL_ROW, scale);
    for i in 0..grid.count {
        let level = at_level(frame.style, sampled(frame.analyzer.levels(), i, grid.count));
        let peak = at_level(frame.style, sampled(frame.analyzer.peaks(), i, grid.count));
        let (lit, held) = (rows.lit(level), rows.lit(peak));
        let mut lamp = |row: usize, color| {
            rect(
                origin,
                grid.x(i),
                rows.top(bottom, row),
                grid.bar,
                rows.lamp,
                color,
                window,
            );
        };
        for row in 0..lit {
            let height = row as f32 / (rows.count - 1).max(1) as f32;
            lamp(row, frame.ramp_color(i, grid.count, height));
        }
        if frame.caps && held > lit {
            lamp(held - 1, frame.palette.fg.opacity(CAP_ALPHA));
        }
    }
}

fn mirrored(
    frame: &Frame,
    origin: Point<Pixels>,
    grid: Grid,
    bottom: f32,
    scale: f32,
    window: &mut Window,
) {
    let half = (bottom - LABEL_ROW) / 2.;
    let middle = LABEL_ROW + half;
    let radius = grid.bar / 2.;
    for i in 0..grid.count {
        let level = at_level(frame.style, sampled(frame.analyzer.levels(), i, grid.count));
        let reach = (level * half).max(radius);
        if frame.coloring.is_shaded() {
            // Two halves that meet on a pixel edge, so no seam shows between them.
            let middle = f32::from(device_pixel(px(middle), scale));
            let color = |height| frame.ramp_color(i, grid.count, height);
            for up in [true, false] {
                let mut from = 0.;
                for (_, to, last) in parts(level.max(f32::EPSILON)) {
                    // The last part is long enough for its round end.
                    if !last && level * half - to * half < radius {
                        continue;
                    }
                    let end = if last { reach } else { to * half };
                    let (tip, over) = if last { (radius, 0.) } else { (0., OVERLAP) };
                    let start = from * half;
                    let tall = end - start + over;
                    let y = if up {
                        middle - end - over
                    } else {
                        middle + start
                    };
                    let (top, bottom) = if up { (tip, 0.) } else { (0., tip) };
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(origin.x + px(grid.x(i)), origin.y + px(y)),
                                size(px(grid.bar), px(tall)),
                            ),
                            linear_gradient(
                                if up { 180. } else { 0. },
                                linear_color_stop(color(to), over / tall),
                                linear_color_stop(color(from), 1.),
                            ),
                        )
                        .corner_radii(Corners {
                            top_left: px(top),
                            top_right: px(top),
                            bottom_left: px(bottom),
                            bottom_right: px(bottom),
                        }),
                    );
                    from = to;
                }
            }
            continue;
        }
        window.paint_quad(
            fill(
                Bounds::new(
                    point(origin.x + px(grid.x(i)), origin.y + px(middle - reach)),
                    size(px(grid.bar), px(reach * 2.)),
                ),
                frame.ramp_color(i, grid.count, level),
            )
            .corner_radii(px(radius)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const BARS: [SpectrumStyle; 3] = [
        SpectrumStyle::Bars,
        SpectrumStyle::Led,
        SpectrumStyle::Mirror,
    ];

    fn whole(value: f32) -> bool {
        (value - value.round()).abs() < 1e-2
    }

    #[rstest]
    fn bars_and_gaps_are_whole_device_pixels_inside_the_box(
        #[values(120., 333.3, 640., 1_199.5, 1_200.)] width: f32,
        #[values(1., 1.25, 1.5, 2.)] scale: f32,
    ) {
        for style in BARS {
            let grid = Grid::new(style, width, scale);
            assert!(whole(grid.pitch * scale), "{style:?} {grid:?}");
            assert!(whole(grid.bar * scale), "{style:?} {grid:?}");
            assert!(whole(grid.left * scale), "{style:?} {grid:?}");
            assert!(grid.bar > 0. && grid.bar < grid.pitch, "{style:?} {grid:?}");
            let end = grid.x(grid.count - 1) + grid.bar;
            assert!(end <= width + 1e-2, "{style:?} {grid:?}");
            assert!(width - end - grid.left < grid.pitch, "{style:?} {grid:?}");
        }
    }

    #[test]
    fn more_room_gives_more_bars_then_wider_ones() {
        for style in BARS {
            let narrow = Grid::new(style, 200., 2.);
            let wide = Grid::new(style, 1_200., 2.);
            assert!(narrow.count < wide.count, "{style:?}");
            assert!(narrow.bar <= wide.bar, "{style:?}");
        }
        let count = |style| Grid::new(style, 1_200., 2.).count;
        assert!(count(SpectrumStyle::Led) < count(SpectrumStyle::Bars));
        assert!(count(SpectrumStyle::Bars) < count(SpectrumStyle::Mirror));
    }

    #[test]
    fn the_pointer_finds_the_bar_it_is_over() {
        let grid = Grid::new(SpectrumStyle::Bars, 700., 2.);
        for i in 0..grid.count {
            assert_eq!(grid.index_at(grid.x(i) + 0.1), Some(i));
            assert_eq!(grid.index_at(grid.x(i) + grid.bar - 0.1), Some(i));
        }
        assert_eq!(grid.index_at(grid.left - grid.pitch), None);
        assert_eq!(grid.index_at(grid.x(grid.count)), None);
    }

    #[test]
    fn lamps_fill_the_meter_from_the_bottom() {
        for (height, scale) in [(78., 1.), (150., 1.5), (222., 2.)] {
            let rows = Rows::new(height, scale);
            assert_eq!((rows.lit(0.), rows.lit(1.)), (0, rows.count));
            assert!(rows.top(height, rows.count - 1) >= -1e-3);
            assert!((rows.top(height, 0) + rows.lamp - height).abs() < 1e-3);
            assert!(whole(rows.pitch * scale) && whole(rows.lamp * scale));
        }
    }
}
