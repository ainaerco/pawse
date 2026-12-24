//! The cover as a card floating over the background under one fixed light, above and in
//! front of it: each point of the card casts straight down, further and softer the higher
//! it stands.

use std::thread;

use super::warp::{Card, Pose, Projection};

/// Logical pixels per texel of the shadow image.
pub const TEXEL: f32 = 2.;
/// Room around the cover's box, in logical pixels, for the longest cast and its blur.
/// Constant, so the image never moves while its content does.
pub const PAD: f32 = 150.;

/// The cover side the lengths below are given for; smaller covers scale them down.
const SIDE: f32 = 600.;
/// How high the card's centre floats at rest, and how much higher once hovered.
const HEIGHT: f32 = 30.;
const LIFT: f32 = 10.;
/// How much of the tilt's depth the height takes. Below 1, so no corner reaches the
/// background.
const DEPTH: f32 = 0.4;
const MAX_THREADS: usize = 8;

/// One part of the penumbra. `cast` is how far down it lands per unit of height.
struct Layer {
    cast: f32,
    sigma: f32,
    sigma_per_height: f32,
    inset: f32,
    opacity: f32,
}

const LAYERS: [Layer; 3] = [
    // Contact: tight and dark.
    Layer {
        cast: 0.12,
        sigma: 1.,
        sigma_per_height: 0.07,
        inset: 1.,
        opacity: 0.36,
    },
    // Body.
    Layer {
        cast: 0.5,
        sigma: 2.,
        sigma_per_height: 0.22,
        inset: 5.,
        opacity: 0.32,
    },
    // Far, faint cast.
    Layer {
        cast: 1.,
        sigma: 3.,
        sigma_per_height: 0.4,
        inset: 12.,
        opacity: 0.36,
    },
];

/// The normal distribution's cumulative function, within 0.02.
fn phi(x: f32) -> f32 {
    0.5 + 0.5 * (x * 1.2).tanh()
}

fn rounded_distance(u: f32, v: f32, half_w: f32, half_h: f32, radius: f32) -> f32 {
    let qx = u.abs() - (half_w - radius);
    let qy = v.abs() - (half_h - radius);
    let (ox, oy) = (qx.max(0.), qy.max(0.));
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.) - radius
}

/// Black with the shadow's alpha, `PAD` larger than the cover on every side. `card` is in
/// logical pixels.
pub fn render(card: Card, pose: Pose) -> image::RgbaImage {
    let width = ((card.width + PAD * 2.) / TEXEL).ceil() as usize;
    let height = ((card.height + PAD * 2.) / TEXEL).ceil() as usize;
    let mut raster = image::RgbaImage::new(width as u32, height as u32);
    let projection = Projection::new(card, pose);
    let k = (card.width.max(card.height) / SIDE).clamp(0.4, 1.);
    let base = (HEIGHT + LIFT * pose.strength) * k;

    let alpha = |x: f32, y: f32| {
        let mut clear = 1.;
        for layer in &LAYERS {
            // Which point of the card lands here depends on its height, so look twice.
            let mut point = projection.unproject(x, y - base * layer.cast);
            let mut high = base;
            for _ in 0..2 {
                high = (base + DEPTH * projection.depth(point.0, point.1)).max(2. * k);
                point = projection.unproject(x, y - high * layer.cast);
            }
            let inset = layer.inset * k;
            let distance = rounded_distance(
                point.0,
                point.1,
                card.width / 2. - inset,
                card.height / 2. - inset,
                card.radius,
            );
            let sigma = layer.sigma * k + layer.sigma_per_height * high;
            // Light spreads as the card rises, so the same shadow grows fainter.
            let fade = (HEIGHT * k / high).sqrt().min(1.3);
            clear *= 1. - layer.opacity * fade * phi(-distance / sigma);
        }
        1. - clear
    };

    let threads = thread::available_parallelism().map_or(1, |n| n.get().min(MAX_THREADS));
    let stride = width * 4;
    let rows_each = height.div_ceil(threads);
    thread::scope(|scope| {
        let alpha = &alpha;
        for (band, rows) in raster.chunks_mut(rows_each * stride).enumerate() {
            scope.spawn(move || {
                for (i, out) in rows.chunks_mut(stride).enumerate() {
                    let y = ((band * rows_each + i) as f32 + 0.5) * TEXEL - PAD;
                    for (x, pixel) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let x = (x as f32 + 0.5) * TEXEL - PAD;
                        let a = alpha(x - card.width / 2., y - card.height / 2.);
                        pixel[3] = (a * 255. + 0.5) as u8;
                    }
                }
            });
        }
    });
    raster
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: Card = Card {
        width: 600.,
        height: 600.,
        radius: 12.,
        angle: 0.11,
        spread: 0.,
    };

    /// Alpha at `(x, y)` in logical pixels from the cover's top left corner.
    fn at(image: &image::RgbaImage, x: f32, y: f32) -> u8 {
        image.get_pixel(((x + PAD) / TEXEL) as u32, ((y + PAD) / TEXEL) as u32)[3]
    }

    fn hovered(x: f32, y: f32) -> image::RgbaImage {
        render(CARD, Pose { x, y, strength: 1. })
    }

    #[test]
    fn the_light_is_above() {
        let image = render(CARD, Pose::default());
        assert!(at(&image, 300., 615.) > at(&image, 300., -15.) + 40);
        assert_eq!(at(&image, -15., 300.), at(&image, 615., 300.));
    }

    #[test]
    fn the_shadow_has_the_covers_rounded_corners() {
        let image = render(CARD, Pose::default());
        // The same distance from the box: less at the corner than beside the edge.
        assert!(at(&image, 599., 605.) < at(&image, 500., 605.));
    }

    #[test]
    fn a_side_lifted_off_the_background_casts_further() {
        // Hovering the top turns it away, which brings the bottom forward.
        let top = hovered(0., -1.);
        let bottom = hovered(0., 1.);
        assert!(at(&top, 300., 660.) > at(&bottom, 300., 660.));
    }

    #[test]
    fn it_is_gone_at_the_images_edge() {
        for (x, y) in [(0., 0.), (1., 1.), (-1., -1.)] {
            let image = hovered(x, y);
            let (w, h) = (image.width(), image.height());
            let worst = (0..w)
                .flat_map(|i| [(i, 0), (i, h - 1)])
                .chain((0..h).flat_map(|i| [(0, i), (w - 1, i)]))
                .map(|(px, py)| image.get_pixel(px, py)[3])
                .max();
            assert!(worst <= Some(2), "{x} {y}: {worst:?}");
        }
    }
}
