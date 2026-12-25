//! The light around the spectrum while a beat pulses. gpui blurs no paths, only boxes, on the
//! GPU, so the shapes are lit as rows of boxes that melt into one another.

use gpui::{Bounds, BoxShadow, Corners, Hsla, Pixels, Point, Window, point, px, size};

use super::paint::Frame;

/// The standard deviation of the blur.
const BLUR: f32 = 10.;
/// Boxes up to this long and this far apart show no steps once they are blurred.
pub(super) const STEP: f32 = BLUR * 2.;
/// How far from a shape there is still light.
pub(super) const REACH: f32 = BLUR * 3.;
/// The halo's opacity at the height of the strongest beat, inside a wide shape at full level.
const OPACITY: f32 = 0.6;
/// The level from which a shape is lit in full: about where loud music gets.
const FULL_AT: f32 = 0.7;

pub(super) struct Halo<'a> {
    window: &'a mut Window,
    origin: Point<Pixels>,
    pulse: f32,
}

/// Lights what `shapes` names; nothing between two beats. To be painted before the shapes.
pub(super) fn halo(
    frame: &Frame,
    origin: Point<Pixels>,
    window: &mut Window,
    shapes: impl FnOnce(&mut Halo),
) {
    if frame.pulse <= 0. {
        return;
    }
    // One layer: gpui then sorts it as a whole, not box by box.
    window.paint_layer(|window| {
        shapes(&mut Halo {
            window,
            origin,
            pulse: frame.pulse,
        })
    });
}

impl Halo<'_> {
    /// A box from its top left corner. The louder it is, the more it shines.
    pub fn rect(&mut self, at: Point<f32>, width: f32, height: f32, color: Hsla, level: f32) {
        let opacity = opacity(self.pulse, level);
        if width <= 0. || height <= 0. || opacity <= 0. {
            return;
        }
        self.window.paint_drop_shadows(
            Bounds::new(
                point(self.origin.x + px(at.x), self.origin.y + px(at.y)),
                size(px(width), px(height)),
            ),
            Corners::default(),
            &[BoxShadow {
                color: color.opacity(opacity),
                offset: point(px(0.), px(0.)),
                blur_radius: px(BLUR),
                spread_radius: px(0.),
                inset: false,
            }],
        );
    }

    /// A slanted bar between two points, as `beads`.
    pub fn bar(&mut self, from: Point<f32>, to: Point<f32>, width: f32, color: Hsla, level: f32) {
        for (center, side) in beads(from, to, width) {
            let at = point(center.x - side / 2., center.y - side / 2.);
            self.rect(at, side, side, color, level);
        }
    }
}

pub(super) fn opacity(pulse: f32, level: f32) -> f32 {
    OPACITY * pulse * (level / FULL_AT).clamp(0., 1.)
}

/// Squares along a slanted bar that cover as much as it does: blurred, they look the same.
fn beads(from: Point<f32>, to: Point<f32>, width: f32) -> impl Iterator<Item = (Point<f32>, f32)> {
    let run = point(to.x - from.x, to.y - from.y);
    let long = run.x.hypot(run.y);
    let count = (long / STEP).ceil();
    let side = (width * long / count.max(1.)).sqrt();
    (0..count as usize).map(move |i| {
        let share = (i as f32 + 0.5) / count;
        (point(from.x + run.x * share, from.y + run.y * share), side)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beads_cover_as_much_as_their_bar_and_leave_no_gap() {
        let (from, to) = (point(10., 20.), point(70., 100.));
        for width in [2., 6.] {
            let beads: Vec<_> = beads(from, to, width).collect();
            let covered: f32 = beads.iter().map(|(_, side)| side * side).sum();
            assert!((covered - 100. * width).abs() < 0.1, "{covered}");
            for pair in beads.windows(2) {
                let (a, b) = (pair[0].0, pair[1].0);
                assert!((a.x - b.x).hypot(a.y - b.y) <= STEP + 1e-3);
            }
        }
        assert_eq!(super::beads(from, from, 4.).count(), 0);
    }

    #[test]
    fn the_halo_follows_the_pulse_and_the_level() {
        assert_eq!(opacity(0., 1.), 0.);
        assert_eq!(opacity(1., 0.), 0.);
        assert_eq!(opacity(1., 1.), OPACITY);
        assert!(opacity(1., 0.3) < opacity(1., 0.6));
        assert!(opacity(0.3, 0.6) < opacity(1., 0.6));
    }
}
