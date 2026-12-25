use std::f32::consts::{FRAC_PI_2, PI};

use gpui::{
    App, Background, BorderStyle, Bounds, Hsla, PathBuilder, Pixels, Point, Window, fill,
    linear_color_stop, linear_gradient, point, px, quad, size, transparent_black,
};

use super::bars::{CAP, CAP_ALPHA};
use super::halo::halo;
use super::paint::{
    Align, Area, Frame, OVERLAP, at_level, device_pixel, dot, parts, readout_line, sampled,
};
use super::ramp;
use crate::cover_mode_view::COVER_RADIUS;
use crate::settings_store::SpectrumStyle;

/// Where the readout stands: in the margin above the ring's box, where nothing is drawn.
const READOUT_Y: f32 = -9.;
const RAYS_ROUND: f32 = 300.;
const RAY_PITCH: (f32, f32) = (6., 14.);
/// How close to the core the hidden halves of the corner rays come.
const ROOT: f32 = 4.;
/// How far under the cover a shaded ray is darkest, as a share of the longest ray.
const RAY_DARK: f32 = 0.2;
/// Rays shorter than this are not drawn.
const RAY_MIN: f32 = 0.25;
/// How many bars on each side of the seam have their heights drawn together.
const SEAM_BARS: usize = 7;
/// The circle's radius and the longest bar, as shares of the cover's shorter side.
const CIRCLE_RADIUS: f32 = 0.2;
const CIRCLE_LENGTH: f32 = 0.255;
const CIRCLE_BARS: f32 = 128.;
const CIRCLE_PITCH: (f32, f32) = (4., 12.);
/// Half the width of the plate behind the circle's readout, for the longest text.
const READOUT_HALF: f32 = 116.;
const CIRCLE_REST: f32 = 2.;
/// The dark record under the circle's bars: how opaque it is, and how far it reaches past them,
/// as a share of the cover's shorter side. What is left up to the edge is for the tilt, which
/// moves the edge in under the record.
const RECORD: f32 = 0.84;
const RECORD_RIM: f32 = 0.01;

#[derive(Debug, Clone, Copy)]
struct Foot {
    /// On the cover's edge.
    at: Point<f32>,
    normal: Point<f32>,
    /// The room for the ray under the cover.
    depth: f32,
}

impl Foot {
    fn out(&self, length: f32) -> Point<f32> {
        point(
            self.at.x + self.normal.x * length,
            self.at.y + self.normal.y * length,
        )
    }

    /// The share of its width a corner ray has `at` from the edge: narrower towards the core,
    /// where the fan comes together.
    fn taper(&self, at: f32) -> f32 {
        let core = self.depth + ROOT;
        ((core + at) / core).min(1.)
    }

    fn mirrored(self, center: f32) -> Self {
        Self {
            at: point(2. * center - self.at.x, self.at.y),
            normal: point(-self.normal.x, self.normal.y),
            ..self
        }
    }
}

/// The cover's outline as the rays see it. They point away from a core inside the cover, so
/// their hidden halves have room at the corners, and are measured from the cover's edge.
/// Distances run along the outline of the core `radius` away from it, from the middle of the
/// bottom edge to the middle of the top one, over the left side; the right side is its mirror
/// image.
#[derive(Debug, Clone, Copy)]
struct Contour {
    center: Point<f32>,
    /// Half of the straight part of the horizontal and the vertical edges.
    flat: Point<f32>,
    radius: f32,
    /// The cover's own corner radius.
    corner: f32,
}

impl Contour {
    fn new(area: Area) -> Self {
        let half = point(
            (area.width / 2. - area.reach).max(1.),
            (area.height / 2. - area.reach).max(1.),
        );
        let radius = (COVER_RADIUS + area.reach / 2.).min(half.x).min(half.y);
        Self {
            center: point(area.width / 2., area.height / 2.),
            flat: point(half.x - radius, half.y - radius),
            radius,
            corner: COVER_RADIUS.min(radius),
        }
    }

    fn arc(&self) -> f32 {
        self.radius * FRAC_PI_2
    }

    fn half_length(&self) -> f32 {
        self.flat.x * 2. + self.flat.y * 2. + self.arc() * 2.
    }

    /// How far the cover's edge is from the core in the direction `normal`.
    fn edge(&self, normal: Point<f32>) -> f32 {
        let (x, y) = (normal.x.abs(), normal.y.abs());
        let (long, short) = (x.max(y), x.min(y));
        let inner = self.radius - self.corner;
        if self.radius * short <= inner * long {
            return self.radius / long;
        }
        let along = inner * (x + y);
        along + (along * along - 2. * inner * inner + self.corner * self.corner).sqrt()
    }

    fn on_left(&self, distance: f32) -> Foot {
        let (c, flat, arc) = (self.center, self.flat, self.arc());
        let foot = |core: Point<f32>, normal: Point<f32>| {
            let edge = self.edge(normal);
            Foot {
                at: point(core.x + normal.x * edge, core.y + normal.y * edge),
                normal,
                depth: edge - ROOT,
            }
        };
        let corner = |angle: f32, vertical: f32| {
            foot(
                point(c.x - flat.x, c.y + vertical * flat.y),
                point(-angle.sin(), angle.cos()),
            )
        };
        let mut d = distance.clamp(0., self.half_length());
        if d <= flat.x {
            return foot(point(c.x - d, c.y + flat.y), point(0., 1.));
        }
        d -= flat.x;
        if d < arc {
            return corner(d / self.radius, 1.);
        }
        d -= arc;
        if d <= flat.y * 2. {
            return foot(point(c.x - flat.x, c.y + flat.y - d), point(-1., 0.));
        }
        d -= flat.y * 2.;
        if d < arc {
            return corner(FRAC_PI_2 + d / self.radius, -1.);
        }
        d -= arc;
        foot(point(c.x - flat.x + d, c.y - flat.y), point(0., -1.))
    }

    /// The nearest distance along the contour and whether it is on the right half; nothing
    /// over the cover.
    fn nearest(&self, p: Point<f32>) -> Option<(f32, bool)> {
        let (flat, r, arc) = (self.flat, self.radius, self.arc());
        let across = (p.x - self.center.x).abs();
        let down = p.y - self.center.y;
        let past = point((across - flat.x).max(0.), (down.abs() - flat.y).max(0.));
        let away = past.x.hypot(past.y);
        if away <= 0. || away < self.edge(point(past.x / away, past.y / away)) {
            return None;
        }
        let distance = if past.x > 0. && past.y > 0. {
            let angle = past.x.atan2(past.y);
            if down > 0. {
                flat.x + r * angle
            } else {
                self.half_length() - flat.x - r * angle
            }
        } else if past.x > 0. {
            flat.x + arc + flat.y - down
        } else if down > 0. {
            across
        } else {
            self.half_length() - across
        };
        Some((distance, p.x > self.center.x))
    }
}

/// Where the rays stand, counted clockwise from the middle of the bottom edge. The places on
/// the right half mirror those on the left. On the straight edges they are a whole number
/// of device pixels apart and centred on the edge; what is left over goes to the corners,
/// which fan out.
#[derive(Debug, Clone, Copy)]
struct Rays {
    contour: Contour,
    pitch: f32,
    width: f32,
    /// Rays on half of a horizontal edge, on a corner and on a vertical edge.
    bottom: usize,
    corner: usize,
    side: usize,
}

impl Rays {
    fn new(area: Area) -> Self {
        let contour = Contour::new(area);
        let pitch = ((contour.half_length() * 2. / RAYS_ROUND).clamp(RAY_PITCH.0, RAY_PITCH.1)
            * area.scale)
            .round()
            .max(2.);
        let width = (pitch / 2.).round().max(1.) / area.scale;
        let pitch = pitch / area.scale;
        let bottom = (contour.flat.x / pitch) as usize;
        let side = (contour.flat.y * 2. / pitch) as usize;
        let mut rays = Self {
            contour,
            pitch,
            width,
            bottom,
            corner: 0,
            side,
        };
        // The cover's edge is longer than the arc the rays are spread over.
        let edge = (contour.radius - contour.corner) * 2. + contour.corner * FRAC_PI_2;
        let around = rays.corner_length() - contour.arc() + edge;
        rays.corner = ((around / pitch).round() as usize).max(1);
        rays
    }

    fn corner_length(&self) -> f32 {
        let flat = self.contour.flat;
        (flat.x - self.bottom as f32 * self.pitch)
            + self.contour.arc()
            + (flat.y - self.side as f32 * self.pitch / 2.)
    }

    fn half(&self) -> usize {
        self.bottom * 2 + self.corner * 2 + self.side
    }

    fn count(&self) -> usize {
        self.half() * 2
    }

    /// The seam's colours meet over the whole bottom edge, corner to corner.
    fn seam(&self) -> Seam {
        Seam::new(self.count(), self.bottom + self.corner / 2)
    }

    /// The distance of a ray of the left half, and whether it stands on a straight edge.
    fn distance(&self, ray: usize) -> (f32, bool) {
        let total = self.contour.half_length();
        let edge = self.bottom as f32 * self.pitch;
        let fan = self.corner_length();
        let middle = |i: usize| i as f32 + 0.5;
        let mut i = ray;
        if i < self.bottom {
            return (middle(i) * self.pitch, true);
        }
        i -= self.bottom;
        if i < self.corner {
            return (edge + middle(i) * fan / self.corner as f32, false);
        }
        i -= self.corner;
        if i < self.side {
            return (edge + fan + middle(i) * self.pitch, true);
        }
        i -= self.side;
        if i < self.corner {
            return (
                total - edge - fan + middle(i) * fan / self.corner as f32,
                false,
            );
        }
        i -= self.corner;
        (total - edge + middle(i) * self.pitch, true)
    }

    fn foot(&self, ray: usize) -> (Foot, bool) {
        let half = self.half();
        if ray < half {
            let (distance, straight) = self.distance(ray);
            (self.contour.on_left(distance), straight)
        } else {
            let (foot, straight) = self.foot(half * 2 - 1 - ray);
            (foot.mirrored(self.contour.center.x), straight)
        }
    }

    fn index_at(&self, p: Point<f32>) -> Option<usize> {
        let (distance, right) = self.contour.nearest(p)?;
        let away = |ray: usize| (self.distance(ray).0 - distance).abs();
        let ray = (0..self.half()).min_by(|&a, &b| away(a).total_cmp(&away(b)))?;
        Some(if right { self.count() - 1 - ray } else { ray })
    }
}

/// The bottom of a ring, where 20 kHz comes back to 20 Hz.
#[derive(Debug, Clone, Copy)]
struct Seam {
    count: usize,
    /// Bars on each side of it over which the two ends' colours blend.
    colors: usize,
}

impl Seam {
    fn new(count: usize, colors: usize) -> Self {
        Self {
            count,
            colors: colors.clamp(1, count / 4 + 1),
        }
    }

    /// The level of bar `i`, near the seam eased to the mean of the two bars that meet there.
    fn level(&self, i: usize, level: impl Fn(usize) -> f32) -> f32 {
        let away = i.min(self.count - 1 - i);
        let own = level(i);
        if away >= SEAM_BARS {
            return own;
        }
        let mean = (level(0) + level(self.count - 1)) / 2.;
        let pull = (1. + (PI * away as f32 / SEAM_BARS as f32).cos()) / 2.;
        own + (mean - own) * pull
    }

    /// How far up the scale bar `i` is drawn, for the analyzer's levels or peaks.
    fn shown(&self, frame: &Frame, values: &[f32], i: usize) -> f32 {
        self.level(i, |i| at_level(frame.style, sampled(values, i, self.count)))
    }

    /// For a bar in the blend: how far it is from its treble end to its bass end.
    fn share(&self, i: usize) -> Option<f32> {
        let from = self.count - self.colors;
        let place = if i >= from {
            i - from
        } else if i < self.colors {
            i + self.colors
        } else {
            return None;
        };
        Some((place as f32 + 0.5) / (self.colors * 2) as f32)
    }

    fn color(&self, frame: &Frame, i: usize, level: f32) -> Hsla {
        let color = |i: usize| frame.ramp_color(i, self.count, level);
        match self.share(i) {
            Some(share) if frame.coloring.by_frequency() => ramp::mixed(
                color(self.count - self.colors),
                color(self.colors - 1),
                share,
            ),
            _ => color(i),
        }
    }
}

/// The circle of bars on the cover, clockwise from the bottom.
#[derive(Debug, Clone, Copy)]
struct Circle {
    center: Point<f32>,
    radius: f32,
    length: f32,
    count: usize,
    width: f32,
}

impl Circle {
    fn new(area: Area) -> Self {
        let side = area.width.min(area.height);
        let radius = side * CIRCLE_RADIUS;
        let round = 2. * PI * radius;
        let pitch = (round / CIRCLE_BARS).clamp(CIRCLE_PITCH.0, CIRCLE_PITCH.1);
        let count = ((round / pitch) as usize).max(8);
        let pitch = round / count as f32;
        Self {
            center: point(area.width / 2., area.height / 2.),
            radius,
            length: side * CIRCLE_LENGTH,
            count,
            width: pitch * 0.55,
        }
    }

    /// The seam's colours meet over the bottom quarter.
    fn seam(&self) -> Seam {
        Seam::new(self.count, self.count / 8)
    }

    fn foot(&self, bar: usize) -> Foot {
        let (sin, cos) = (2. * PI * (bar as f32 + 0.5) / self.count as f32).sin_cos();
        let normal = point(-sin, cos);
        Foot {
            at: point(
                self.center.x + normal.x * self.radius,
                self.center.y + normal.y * self.radius,
            ),
            normal,
            depth: 0.,
        }
    }

    fn index_at(&self, p: Point<f32>) -> Option<usize> {
        let (x, y) = (self.center.x - p.x, p.y - self.center.y);
        let away = x.hypot(y);
        if away < self.radius || away > self.radius + self.length {
            return None;
        }
        let share = x.atan2(y).rem_euclid(2. * PI) / (2. * PI);
        Some(((share * self.count as f32) as usize).min(self.count - 1))
    }
}

pub fn point_count(style: SpectrumStyle, area: Area) -> usize {
    match style {
        SpectrumStyle::Circle => Circle::new(area).count,
        _ => Rays::new(area).count(),
    }
}

pub fn index_at(style: SpectrumStyle, area: Area, p: Point<f32>, count: usize) -> Option<usize> {
    match style {
        SpectrumStyle::Circle => Circle::new(area).index_at(p),
        _ => Rays::new(area).index_at(p),
    }
    .filter(|&index| index < count)
}

pub fn draw(frame: &Frame, bounds: Bounds<Pixels>, area: Area, window: &mut Window, cx: &mut App) {
    let origin = bounds.origin;
    if frame.style == SpectrumStyle::Circle {
        circle(frame, origin, area, window, cx);
        return;
    }
    if area.reach <= 0. {
        return;
    }
    rays(frame, origin, area, window);
    readout_line(
        frame,
        origin,
        area.width / 2.,
        READOUT_Y,
        Align::Center,
        window,
        cx,
    );
}

fn rays(frame: &Frame, origin: Point<Pixels>, area: Area, window: &mut Window) {
    let rays = Rays::new(area);
    let count = rays.count();
    let half = rays.width / 2.;
    let length = area.reach - CAP * 2.;
    let seam = rays.seam();
    let hovered = frame.readout.map(|(index, _)| index);
    let mut lit = None;
    let edge_light = |foot: &Foot| {
        frame.edge.map(|edge| {
            let at = point(foot.at.x - area.reach, foot.at.y - area.reach);
            let (w, h) = (area.width - area.reach * 2., area.height - area.reach * 2.);
            edge.at(at, w, h)
        })
    };
    halo(frame, origin, window, |halo| {
        for i in 0..count {
            let level = seam.shown(frame, frame.analyzer.levels(), i);
            let (foot, _) = rays.foot(i);
            let color = match edge_light(&foot) {
                Some(light) => edge_color(frame, light, level),
                None => seam.color(frame, i, level),
            };
            halo.bar(foot.at, foot.out(level * length), rays.width, color, level);
        }
    });
    window.paint_layer(|window| {
        for i in 0..count {
            let level = seam.shown(frame, frame.analyzer.levels(), i);
            let peak = seam.shown(frame, frame.analyzer.peaks(), i) * length;
            let (foot, straight) = rays.foot(i);
            let long = level * length;
            if hovered == Some(i) {
                lit = Some((foot, long));
            }
            // Mirrored at the cover's edge, so a tilted cover uncovers more of the ray and
            // not its end. The hidden halves stop before those of two edges meet.
            let inner = long.min(foot.depth);
            let mut piece = |ends: (f32, f32), color: Background| {
                if straight {
                    ray(origin, area, foot, ends, rays.width, color, window);
                    return;
                }
                let mut fan = PathBuilder::fill();
                bar(&mut fan, origin, foot, ends, |at| half * foot.taper(at));
                if let Ok(path) = fan.build() {
                    window.paint_path(path, color);
                }
            };
            if frame.caps && peak >= RAY_MIN {
                piece(cap(peak), frame.palette.fg.opacity(CAP_ALPHA).into());
            }
            if long < RAY_MIN {
                continue;
            }
            let ends = (-inner, long);
            let scale = (-length * RAY_DARK, length);
            if let Some(light) = edge_light(&foot) {
                let color = |level| edge_color(frame, light, level);
                paint_ray(frame, color, level, foot.normal, ends, scale, piece);
            } else {
                let color = |level| seam.color(frame, i, level);
                paint_ray(frame, color, level, foot.normal, ends, scale, piece);
            }
        }
    });
    if let Some((foot, long)) = lit {
        dot(origin, foot.out(long), frame.palette.fg, window);
    }
}

/// A colour taken from the cover's edge, as a bar shows it at `level`.
fn edge_color(frame: &Frame, light: ramp::Light, level: f32) -> Hsla {
    if frame.coloring.is_shaded() {
        ramp::exposed(light, level, frame.gain())
    } else {
        ramp::shown(light, frame.gain())
    }
}

/// Where the cap of a held peak stands when a bar at that level ends at `tip`.
fn cap(tip: f32) -> (f32, f32) {
    (tip + CAP, tip + CAP * 2.)
}

/// A ray on a straight edge. Only the position across it is snapped to device pixels: rays
/// share its fraction, so they keep one width and one gap.
fn ray(
    origin: Point<Pixels>,
    area: Area,
    foot: Foot,
    (from, to): (f32, f32),
    width: f32,
    color: Background,
    window: &mut Window,
) {
    let (a, b) = (foot.out(from), foot.out(to));
    let (x, y) = (origin.x + px(a.x.min(b.x)), origin.y + px(a.y.min(b.y)));
    let (width, long) = (px(width), px(to - from));
    let bounds = if foot.normal.x == 0. {
        let x = device_pixel(x - width / 2., area.scale);
        Bounds::new(point(x, y), size(width, long))
    } else {
        let y = device_pixel(y - width / 2., area.scale);
        Bounds::new(point(x, y), size(long, width))
    };
    window.paint_quad(fill(bounds, color));
}

fn circle(frame: &Frame, origin: Point<Pixels>, area: Area, window: &mut Window, cx: &mut App) {
    let circle = Circle::new(area);
    let seam = circle.seam();
    let reach = |level: f32| CIRCLE_REST + level * (circle.length - CAP * 2. - CIRCLE_REST);
    let long = |i: usize| {
        let level = seam.shown(frame, frame.analyzer.levels(), i);
        (level, reach(level))
    };
    let held = |i: usize| {
        let peak = seam.shown(frame, frame.analyzer.peaks(), i);
        (frame.caps && peak > 0.).then(|| cap(reach(peak)))
    };
    // A record under the bars, so they read on any artwork; its label is the cover itself.
    let rim = area.width.min(area.height) * RECORD_RIM;
    let outer = circle.radius + circle.length + rim;
    window.paint_quad(quad(
        Bounds::new(
            point(
                origin.x + px(circle.center.x - outer),
                origin.y + px(circle.center.y - outer),
            ),
            size(px(outer * 2.), px(outer * 2.)),
        ),
        px(outer),
        transparent_black(),
        px(outer - circle.radius),
        frame.palette.bg.opacity(RECORD),
        BorderStyle::Solid,
    ));
    let color = |i: usize, foot: Foot| {
        let light = frame.edge.map(|edge| {
            let (w, h) = (area.width, area.height);
            let out = (w / 2. / foot.normal.x.abs()).min(h / 2. / foot.normal.y.abs());
            let hit = point(w / 2. + foot.normal.x * out, h / 2. + foot.normal.y * out);
            edge.at(hit, w, h)
        });
        move |level| match light {
            Some(light) => edge_color(frame, light, level),
            None => seam.color(frame, i, level),
        }
    };
    halo(frame, origin, window, |halo| {
        for i in 0..circle.count {
            let (level, long) = long(i);
            let foot = circle.foot(i);
            let color = color(i, foot)(level);
            halo.bar(foot.at, foot.out(long), circle.width, color, level);
        }
    });
    window.paint_layer(|window| {
        for i in 0..circle.count {
            let (level, long) = long(i);
            let foot = circle.foot(i);
            let color = color(i, foot);
            paint_ray(
                frame,
                color,
                level,
                foot.normal,
                (0., long),
                (0., reach(1.)),
                |ends, color| {
                    let mut body = PathBuilder::fill();
                    bar(&mut body, origin, foot, ends, |_| circle.width / 2.);
                    if let Ok(path) = body.build() {
                        window.paint_path(path, color);
                    }
                },
            );
        }
        let mut caps = PathBuilder::fill();
        for i in 0..circle.count {
            if let Some(ends) = held(i) {
                bar(&mut caps, origin, circle.foot(i), ends, |_| {
                    circle.width / 2.
                });
            }
        }
        if let Ok(path) = caps.build() {
            window.paint_path(path, frame.palette.fg.opacity(CAP_ALPHA));
        }
    });
    let Some((index, _)) = frame.readout else {
        return;
    };
    let index = index.min(circle.count - 1);
    let tip = circle.foot(index).out(long(index).1);
    dot(origin, tip, frame.palette.fg, window);
    let plate = point(READOUT_HALF.min(area.width / 2.), 11.);
    window.paint_quad(
        fill(
            Bounds::new(
                point(
                    origin.x + px(circle.center.x - plate.x),
                    origin.y + px(circle.center.y - plate.y),
                ),
                size(px(plate.x * 2.), px(plate.y * 2.)),
            ),
            frame.palette.bg.opacity(0.8),
        )
        .corner_radii(px(plate.y)),
    );
    readout_line(
        frame,
        origin,
        circle.center.x,
        circle.center.y,
        Align::Center,
        window,
        cx,
    );
}

/// Adds a bar along `foot`'s normal between two distances from its edge, `half(distance)` wide
/// to either side.
fn bar(
    builder: &mut PathBuilder,
    origin: Point<Pixels>,
    foot: Foot,
    (from, to): (f32, f32),
    half: impl Fn(f32) -> f32,
) {
    let at = |distance: f32, sign: f32| {
        let (p, half) = (foot.out(distance), half(distance) * sign);
        point(
            origin.x + px(p.x - foot.normal.y * half),
            origin.y + px(p.y + foot.normal.x * half),
        )
    };
    builder.move_to(at(from, 1.));
    builder.line_to(at(to, 1.));
    builder.line_to(at(to, -1.));
    builder.line_to(at(from, -1.));
    builder.close();
}

/// Paints the ray between two distances from its edge: in one colour, or shaded. A shade
/// belongs to a distance, from silence at `scale.0` to full level at `scale.1`, so a ray that
/// grows reaches brighter shades and what was there keeps its own.
fn paint_ray(
    frame: &Frame,
    color: impl Fn(f32) -> Hsla,
    level: f32,
    normal: Point<f32>,
    (from, to): (f32, f32),
    scale: (f32, f32),
    mut piece: impl FnMut((f32, f32), Background),
) {
    if !frame.coloring.is_shaded() {
        piece((from, to), color(level).into());
        return;
    }
    let run = scale.1 - scale.0;
    if from < scale.0 {
        piece((from, to.min(scale.0 + OVERLAP)), color(0.).into());
    }
    let foot = ((from - scale.0) / run).max(0.);
    for (low, high, last) in parts((to - scale.0) / run) {
        if high <= foot {
            continue;
        }
        let low = low.max(foot);
        let over = if last { 0. } else { OVERLAP };
        let (start, end) = (scale.0 + run * low, scale.0 + run * high);
        let share = (end - start) / (end - start + over);
        let colors = [low, high].map(&color);
        piece((start, end + over), along_ray(normal, colors, share));
    }
}

/// A gradient from the start of a piece of a ray to `share` of its length. gpui measures a
/// slanted gradient on the bounds squeezed to a square, which runs through it up to 1.4 times
/// over the length of a ray; the stops are moved apart to match.
fn along_ray(normal: Point<f32>, [foot, tip]: [Hsla; 2], share: f32) -> Background {
    let (w, h) = (normal.x.abs(), normal.y.abs());
    let run = (w.powi(3) + h.powi(3)) / (w.max(h) * (w.powi(4) + h.powi(4)).sqrt());
    linear_gradient(
        normal.x.atan2(-normal.y).to_degrees(),
        linear_color_stop(foot, 0.5 - run / 2.),
        linear_color_stop(tip, 0.5 + (share - 0.5) * run),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    fn area(cover_w: f32, cover_h: f32, reach: f32, scale: f32) -> Area {
        Area {
            width: cover_w + reach * 2.,
            height: cover_h + reach * 2.,
            reach,
            scale,
        }
    }

    /// Distance from `p` to the cover's rounded rectangle; negative inside it.
    fn from_cover(area: Area, p: Point<f32>) -> f32 {
        let radius = COVER_RADIUS;
        let x = (p.x - area.width / 2.).abs() - (area.width / 2. - area.reach - radius);
        let y = (p.y - area.height / 2.).abs() - (area.height / 2. - area.reach - radius);
        x.max(0.).hypot(y.max(0.)) + x.max(y).min(0.) - radius
    }

    #[rstest]
    #[case::square(600., 600.)]
    #[case::wide(900., 400.)]
    #[case::tall(300., 800.)]
    #[case::small(120., 120.)]
    #[case::sliver(700., 40.)]
    fn rays_leave_the_cover_at_its_edge_and_end_inside_their_box(#[case] w: f32, #[case] h: f32) {
        for reach in [24., 84.] {
            let area = area(w, h, reach, 2.);
            let contour = Contour::new(area);
            let total = contour.half_length();
            for k in 0..=500 {
                let foot = contour.on_left(total * k as f32 / 500.);
                assert!(from_cover(area, foot.at).abs() < 2e-2, "{foot:?}");
                let tip = foot.out(reach);
                assert!((-1e-2..=area.width + 1e-2).contains(&tip.x), "{foot:?}");
                assert!((-1e-2..=area.height + 1e-2).contains(&tip.y), "{foot:?}");
                assert!((foot.normal.x.hypot(foot.normal.y) - 1.).abs() < 1e-3);
            }
        }
    }

    #[rstest]
    #[case::square(600., 600.)]
    #[case::wide(900., 400.)]
    #[case::small(140., 120.)]
    #[case::large(1_600., 1_200.)]
    fn rays_never_overlap_even_around_the_corners(
        #[case] w: f32,
        #[case] h: f32,
        #[values(24., 50., 90.)] reach: f32,
        #[values(1., 1.5, 2.)] scale: f32,
    ) {
        let rays = Rays::new(area(w, h, reach, scale));
        let half = |(foot, straight): (Foot, bool), at: f32| {
            rays.width / 2. * if straight { 1. } else { foot.taper(at) }
        };
        for i in 0..rays.count() {
            let (a, b) = (rays.foot(i), rays.foot((i + 1) % rays.count()));
            for k in 0..=40 {
                let at = -a.0.depth + (a.0.depth + reach) * k as f32 / 40.;
                let p = a.0.out(at);
                let from = point(p.x - b.0.at.x, p.y - b.0.at.y);
                let near = (from.x * b.0.normal.x + from.y * b.0.normal.y).clamp(-b.0.depth, reach);
                let q = b.0.out(near);
                let gap = (p.x - q.x).hypot(p.y - q.y) - half(a, at) - half(b, near);
                assert!(gap > 0., "{i} at {at}: {gap} of {rays:?}");
            }
        }
    }

    #[test]
    fn the_hidden_halves_of_the_rays_stay_under_the_cover() {
        for (w, h) in [(600., 600.), (900., 400.), (200., 120.)] {
            let area = area(w, h, 50., 2.);
            let rays = Rays::new(area);
            for i in 0..rays.count() {
                let foot = rays.foot(i).0;
                assert!(foot.depth > 0., "{foot:?}");
                for part in [0.1, 0.5, 1.] {
                    let p = foot.out(-foot.depth * part);
                    assert!(from_cover(area, p) < 0., "{i}: {p:?}");
                }
            }
        }
    }

    #[rstest]
    fn rays_on_the_edges_are_evenly_spaced_device_pixels(
        #[values(120., 533.4, 800.)] w: f32,
        #[values(200., 611.7)] h: f32,
        #[values(1., 1.25, 2.)] scale: f32,
    ) {
        let rays = Rays::new(area(w, h, 60., scale));
        let pitch = rays.pitch * scale;
        assert!((pitch - pitch.round()).abs() < 1e-3);
        assert!(rays.width < rays.pitch);
        let mut before = -rays.distance(0).0;
        let mut at = rays.foot(0).0.mirrored(rays.contour.center.x).at;
        for i in 0..rays.half() {
            let (distance, straight) = rays.distance(i);
            assert!(distance > before, "{i} of {rays:?}");
            let foot = rays.foot(i).0.at;
            let step = (foot.x - at.x).hypot(foot.y - at.y);
            assert!(
                step > rays.width && step < rays.pitch * 1.8,
                "{i}: {step} of {rays:?}"
            );
            if straight && i > 0 && rays.distance(i - 1).1 {
                assert!((step - rays.pitch).abs() < 1e-2, "{i}: {step}");
            }
            (before, at) = (distance, foot);
        }
        let last = rays.contour.half_length() - before;
        assert!((last - rays.distance(0).0).abs() < 1e-2, "{last}");
    }

    #[test]
    fn rings_run_clockwise_from_the_bottom() {
        let area = area(600., 600., 80., 2.);
        for (style, edge) in [(SpectrumStyle::Rays, 20.), (SpectrumStyle::Circle, 150.)] {
            let count = point_count(style, area);
            let index = |x: f32, y: f32| index_at(style, area, point(x, y), count).unwrap();
            let far = area.width - edge;
            assert_eq!(index(379., far), 0, "{style:?}");
            assert_eq!(index(381., far), count - 1, "{style:?}");
            assert!(index(edge, 380.).abs_diff(count / 4) <= 1, "{style:?}");
            assert!(index(381., edge).abs_diff(count / 2) <= 1, "{style:?}");
            assert!(index(far, 380.).abs_diff(count * 3 / 4) <= 1, "{style:?}");
        }
    }

    #[test]
    fn heights_and_colours_meet_at_the_seam() {
        let seam = Seam::new(200, 24);
        let level = |i: usize| if i < 100 { 0.8 } else { 0.1 };
        let eased: Vec<f32> = (0..200).map(|i| seam.level(i, level)).collect();
        assert_eq!(eased[0], eased[199]);
        for k in 0..SEAM_BARS {
            assert!((eased[k + 1] - eased[k]).abs() < 0.1, "{eased:?}");
            assert!((eased[199 - k] - eased[198 - k]).abs() < 0.1, "{eased:?}");
        }
        assert_eq!((eased[SEAM_BARS], eased[199 - SEAM_BARS]), (0.8, 0.1));

        let around: Vec<f32> = (176..200)
            .chain(0..24)
            .map(|i| seam.share(i).unwrap())
            .collect();
        assert!(around[0] < 0.03 && around[47] > 0.97);
        assert!(around.windows(2).all(|w| w[1] > w[0] && w[1] - w[0] < 0.03));
        assert_eq!((seam.share(24), seam.share(175)), (None, None));
    }

    #[test]
    fn the_pointer_finds_the_ray_it_is_over_and_nothing_on_the_cover() {
        let area = area(640., 420., 80., 1.5);
        let rays = Rays::new(area);
        let count = rays.count();
        for i in 0..count {
            let foot = rays.foot(i).0;
            for height in [1., 60.] {
                let found = index_at(SpectrumStyle::Rays, area, foot.out(height), count);
                assert_eq!(found, Some(i));
            }
        }
        for p in [point(360., 290.), point(82., 290.), point(90., 90.)] {
            assert_eq!(index_at(SpectrumStyle::Rays, area, p, count), None, "{p:?}");
        }
    }

    #[rstest]
    #[case::square(600., 600.)]
    #[case::wide(900., 400.)]
    #[case::small(120., 120.)]
    #[case::large(1_600., 1_600.)]
    fn the_circle_stays_on_the_cover_and_its_bars_apart(#[case] w: f32, #[case] h: f32) {
        let area = area(w, h, 0., 2.);
        let circle = Circle::new(area);
        assert!(circle.radius + circle.length < w.min(h) / 2.);
        for i in 0..circle.count {
            let foot = circle.foot(i);
            assert_eq!(circle.index_at(foot.out(circle.length / 2.)), Some(i));
            let next = circle.foot((i + 1) % circle.count).at;
            let step = (next.x - foot.at.x).hypot(next.y - foot.at.y);
            assert!(step > circle.width * 1.4, "{i}: {step}");
        }
        assert_eq!(circle.index_at(circle.center), None);
    }
}
