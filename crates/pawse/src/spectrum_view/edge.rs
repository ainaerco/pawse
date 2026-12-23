use gpui::{Hsla, ImageId, Point, RenderImage, Rgba};

use super::ramp::{self, Light};
use crate::cover_skin::color::{srgb_to_linear, to_hsla, to_oklch};

const SAMPLES: usize = 128;
/// How deep from the edge a sample averages, as a share of the cover's shorter side.
const DEPTH: f32 = 0.012;
/// How far in lightness a colour keeps from the background.
const GAP: f32 = 0.22;

/// The colours along the four edges of the cover, for the bars that point there.
pub struct Edge {
    image: ImageId,
    background: Hsla,
    /// From left to right along the top and the bottom, from top to bottom along the sides.
    top: [Light; SAMPLES],
    bottom: [Light; SAMPLES],
    left: [Light; SAMPLES],
    right: [Light; SAMPLES],
}

impl Edge {
    pub fn of(image: &RenderImage, background: Hsla) -> Option<Self> {
        let bytes = image.as_bytes(0)?;
        let size = image.size(0);
        let (w, h) = (size.width.0.max(0) as usize, size.height.0.max(0) as usize);
        if w == 0 || h == 0 || bytes.len() < w * h * 4 {
            return None;
        }
        let deep = ((w.min(h) as f32 * DEPTH) as usize).max(1);
        let dark = to_oklch(background).l;
        // The mean of a cell: columns `x`, rows `y`.
        let mean = |x: (usize, usize), y: (usize, usize)| {
            let mut sum = [0_f32; 3];
            for row in y.0..y.1 {
                for p in bytes[(row * w + x.0) * 4..(row * w + x.1) * 4]
                    .as_chunks::<4>()
                    .0
                {
                    for (sum, channel) in sum.iter_mut().zip([p[2], p[1], p[0]]) {
                        *sum += srgb_to_linear(f32::from(channel) / 255.);
                    }
                }
            }
            let cells = ((x.1 - x.0) * (y.1 - y.0)) as f32;
            readable(sum.map(|channel| channel / cells), dark)
        };
        let cell = |i: usize, length: usize| {
            let from = i * length / SAMPLES;
            (from, ((i + 1) * length / SAMPLES).max(from + 1))
        };
        Some(Self {
            image: image.id,
            background,
            top: std::array::from_fn(|i| mean(cell(i, w), (0, deep))),
            bottom: std::array::from_fn(|i| mean(cell(i, w), (h - deep, h))),
            left: std::array::from_fn(|i| mean((0, deep), cell(i, h))),
            right: std::array::from_fn(|i| mean((w - deep, w), cell(i, h))),
        })
    }

    pub fn is_of(&self, image: &RenderImage, background: Hsla) -> bool {
        self.image == image.id && self.background == background
    }

    /// The colour of the edge closest to a point of the cover `width` by `height` big.
    pub fn at(&self, p: Point<f32>, width: f32, height: f32) -> Light {
        let sides = [
            (p.y, &self.top, p.x / width),
            (height - p.y, &self.bottom, p.x / width),
            (p.x, &self.left, p.y / height),
            (width - p.x, &self.right, p.y / height),
        ];
        let (_, side, share) = sides
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or(sides[0]);
        let place = (share * SAMPLES as f32 - 0.5).clamp(0., (SAMPLES - 1) as f32);
        let i = (place as usize).min(SAMPLES - 2);
        let t = place - i as f32;
        std::array::from_fn(|channel| {
            side[i][channel] + (side[i + 1][channel] - side[i][channel]) * t
        })
    }
}

/// The colour itself, or, too close to the background, the same hue moved away from it.
fn readable(light: Light, background: f32) -> Light {
    let mut color = to_oklch(ramp::shown(light, 1.));
    if (color.l - background).abs() >= GAP {
        return light;
    }
    color.l = if background > 0.5 {
        background - GAP
    } else {
        background + GAP
    };
    let Rgba { r, g, b, .. } = to_hsla(color, 1.).into();
    [r, g, b].map(srgb_to_linear)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::point;
    use rstest::rstest;

    /// A cover whose top is red, bottom green, left blue and right yellow, grey in the middle.
    fn cover(w: u32, h: u32) -> RenderImage {
        let raster = image::RgbaImage::from_fn(w, h, |x, y| {
            let (x, y) = (x as f32 / w as f32, y as f32 / h as f32);
            let [r, g, b] = match x.min(1. - x).min(y).min(1. - y) {
                near if near > 0.2 => [128, 128, 128],
                near if near == y => [255, 0, 0],
                near if near == 1. - y => [0, 255, 0],
                near if near == x => [0, 0, 255],
                _ => [255, 255, 0],
            };
            // gpui keeps its images in BGRA.
            image::Rgba([b, g, r, 255])
        });
        RenderImage::new(vec![image::Frame::new(raster)])
    }

    #[rstest]
    #[case::square(400, 400)]
    #[case::wide(600, 200)]
    #[case::tiny(3, 2)]
    fn each_side_gives_its_own_colour(#[case] w: u32, #[case] h: u32) {
        let edge = Edge::of(&cover(w, h), gpui::black()).unwrap();
        let at = |x, y| edge.at(point(x, y), 300., 100.);
        if w > 3 {
            for (light, red, green, blue) in [
                (at(150., 0.), 1., 0., 0.),
                (at(150., 100.), 0., 1., 0.),
                (at(300., 50.), 1., 1., 0.),
            ] {
                let near = [red, green, blue];
                assert!(
                    light.iter().zip(near).all(|(a, b)| (a - b).abs() < 0.05),
                    "{light:?} {near:?}"
                );
            }
            let [r, g, b] = at(0., 50.);
            assert!(b > r && b > g, "{r} {g} {b}");
        }
        for x in [-1., 0., 299., 301.] {
            assert!(at(x, 20.).iter().all(|c| c.is_finite()));
        }
    }

    #[test]
    fn a_colour_too_close_to_the_background_moves_away_from_it() {
        for (background, light) in [(0.95, [0.9; 3]), (0.1, [0.002; 3]), (0.5, [0.12; 3])] {
            let moved = to_oklch(ramp::shown(readable(light, background), 1.));
            assert!(
                (moved.l - background).abs() > GAP - 0.02,
                "{background}: {moved:?}"
            );
        }
        let far = [0.6, 0.1, 0.1];
        assert_eq!(readable(far, 0.1), far);
    }

    #[test]
    fn the_edge_is_read_again_for_another_cover_or_background() {
        let (one, other) = (cover(40, 40), cover(40, 40));
        let edge = Edge::of(&one, gpui::black()).unwrap();
        assert!(edge.is_of(&one, gpui::black()));
        assert!(!edge.is_of(&one, gpui::white()) && !edge.is_of(&other, gpui::black()));
    }
}
