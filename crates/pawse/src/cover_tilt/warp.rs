use std::thread;

/// Camera distance, in long sides of the card. Smaller is a stronger perspective.
const CAMERA: f32 = 2.2;
const HOVER_ZOOM: f32 = 0.021;
/// How far a corner may reach past the cover's box, as a share of the half side. More
/// runs into the caption under the cover.
const MAX_OVERHANG: f32 = 0.02;
const SHADE: f32 = 0.056;
const GLARE: f32 = 0.1;
/// Radius of the highlight, in long sides of the card.
const GLARE_RADIUS: f32 = 0.85;
/// Room around the card for the near edge and the zoom, in long sides of the card.
const MARGIN: f32 = 0.07;
const MAX_THREADS: usize = 8;
/// How far the back layer may slide at full tilt, in long sides of the card.
const MAX_SLIDE: f32 = 0.16;

/// The cover, front layer first; one layer for a plain picture. BGRA with premultiplied
/// alpha, all of one size.
pub struct Source {
    pub layers: Vec<Vec<u8>>,
    pub width: usize,
    pub height: usize,
}

/// The card as it is drawn, in output pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    /// Rotation at full deflection, radians.
    pub angle: f32,
    /// How far the back layer stands behind the front one, in long sides of the card.
    pub spread: f32,
}

/// How far a layer slides at full tilt per unit of its distance behind the card.
fn slide_per_depth(angle: f32) -> f32 {
    angle.tan() / angle.cos()
}

/// `Card::spread` for a wanted `depth`: the same while the slide is small, eased off so the
/// back layer never slides further than `MAX_SLIDE`.
pub fn spread(depth: f32, angle: f32) -> f32 {
    let slide = depth * slide_per_depth(angle);
    if slide < 1e-4 {
        return depth;
    }
    depth * MAX_SLIDE * (slide / MAX_SLIDE).tanh() / slide
}

/// `x` and `y` are where the card looks, -1 to 1 from its centre; `strength` fades the
/// zoom and the lighting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub strength: f32,
}

impl Card {
    pub fn margin(&self) -> usize {
        (self.width.max(self.height) * MARGIN).ceil() as usize
    }
}

pub struct Projection {
    a11: f32,
    a21: f32,
    a22: f32,
    a31: f32,
    a32: f32,
    a33: f32,
    distance: f32,
    zoom: f32,
}

impl Projection {
    pub fn new(card: Card, pose: Pose) -> Self {
        // The hovered side turns away, so the face looks at the pointer.
        let (sin_yaw, cos_yaw) = (pose.x * card.angle).sin_cos();
        let (sin_pitch, cos_pitch) = (pose.y * card.angle).sin_cos();
        let mut projection = Self {
            a11: cos_yaw,
            a21: -sin_yaw * sin_pitch,
            a22: cos_pitch,
            a31: -sin_yaw * cos_pitch,
            a32: -sin_pitch,
            a33: cos_yaw * cos_pitch,
            distance: card.width.max(card.height) * CAMERA,
            zoom: 1.,
        };
        let fit = (1. + MAX_OVERHANG) / projection.reach(card);
        projection.zoom = (1. + HOVER_ZOOM * pose.strength).min(fit);
        projection
    }

    /// How far the unzoomed corners reach, in half sides of the card: 1 when flat.
    fn reach(&self, card: Card) -> f32 {
        let (w, h) = (card.width / 2., card.height / 2.);
        [(-w, -h), (w, -h), (-w, h), (w, h)]
            .into_iter()
            .map(|(u, v)| {
                let scale = self.distance / (self.distance - self.depth(u, v));
                let x = self.a11 * u * scale;
                let y = (self.a21 * u + self.a22 * v) * scale;
                (x.abs() / w).max(y.abs() / h)
            })
            .fold(0., f32::max)
    }

    /// The point of the card seen at `(x, y)`, both measured from the centre.
    pub fn unproject(&self, x: f32, y: f32) -> (f32, f32) {
        let (x, y, d) = (x / self.zoom, y / self.zoom, self.distance);
        let m11 = d * self.a11 + x * self.a31;
        let m12 = x * self.a32;
        let m21 = d * self.a21 + y * self.a31;
        let m22 = d * self.a22 + y * self.a32;
        let det = m11 * m22 - m12 * m21;
        (
            (x * d * m22 - m12 * y * d) / det,
            (m11 * y * d - x * d * m21) / det,
        )
    }

    /// How far towards the viewer the point `(u, v)` of the card stands.
    pub fn depth(&self, u: f32, v: f32) -> f32 {
        self.a31 * u + self.a32 * v
    }
}

/// Where a layer is looked up: `at = point * scale + shift`, per axis.
struct Placement {
    scale: (f32, f32),
    shift: (f32, f32),
}

/// The front layer lies on the card; the others stand evenly behind it and slide as the card
/// turns. Each grows just enough to keep its edges out of sight, in step with `strength`,
/// so nothing jumps when the tilt starts and at rest the cover is the flat picture.
fn placements(count: usize, card: Card, pose: Pose, projection: &Projection) -> Vec<Placement> {
    let long = card.width.max(card.height);
    let reach = slide_per_depth(card.angle) * pose.strength;
    (0..count)
        .map(|i| {
            let behind = i as f32 / (count - 1).max(1) as f32 * card.spread * long;
            let scale = |side: f32| (1. - behind * reach / (side / 2.)).max(0.);
            Placement {
                scale: (scale(card.width), scale(card.height)),
                shift: (
                    -behind * projection.a31 / projection.a33,
                    -behind * projection.a32 / projection.a33,
                ),
            }
        })
        .collect()
}

fn rounded_distance(u: f32, v: f32, card: Card) -> f32 {
    let qx = u.abs() - (card.width / 2. - card.radius);
    let qy = v.abs() - (card.height / 2. - card.radius);
    let (ox, oy) = (qx.max(0.), qy.max(0.));
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.) - card.radius
}

fn sample(source: &Source, layer: &[u8], x: f32, y: f32) -> [f32; 4] {
    let x = x.clamp(0., (source.width - 1) as f32);
    let y = y.clamp(0., (source.height - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = (
        (x0 + 1).min(source.width - 1),
        (y0 + 1).min(source.height - 1),
    );
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let at = |x: usize, y: usize| &layer[(y * source.width + x) * 4..][..4];
    let (p00, p10, p01, p11) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
    std::array::from_fn(|i| {
        let top = f32::from(p00[i]) + (f32::from(p10[i]) - f32::from(p00[i])) * fx;
        let bottom = f32::from(p01[i]) + (f32::from(p11[i]) - f32::from(p01[i])) * fx;
        top + (bottom - top) * fy
    })
}

/// Draws the tilted card into an image `Card::margin` larger than it on every side.
pub fn render(source: &Source, card: Card, pose: Pose) -> image::RgbaImage {
    let margin = card.margin();
    let width = card.width.round() as usize + margin * 2;
    let height = card.height.round() as usize + margin * 2;
    let mut raster = image::RgbaImage::new(width as u32, height as u32);
    if source.width == 0 || source.height == 0 {
        return raster;
    }

    let projection = Projection::new(card, pose);
    let long = card.width.max(card.height);
    let depth_scale = card.angle.sin().max(1e-3) * long / 2.;
    let placements = placements(source.layers.len(), card, pose, &projection);
    let (glare_u, glare_v) = (pose.x * card.width / 2., pose.y * card.height / 2.);
    let glare_radius_sq = (long * GLARE_RADIUS).powi(2);

    let row = |y: usize, out: &mut [u8]| {
        let sy = y as f32 + 0.5 - height as f32 / 2.;
        for (x, pixel) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let sx = x as f32 + 0.5 - width as f32 / 2.;
            let (u, v) = projection.unproject(sx, sy);
            let coverage = (0.5 - rounded_distance(u, v, card) * projection.zoom).clamp(0., 1.);
            if coverage <= 0. {
                continue;
            }
            let mut color = [0_f32; 4];
            for (layer, at) in source.layers.iter().zip(&placements) {
                let u = u * at.scale.0 + at.shift.0;
                let v = v * at.scale.1 + at.shift.1;
                let texel = sample(
                    source,
                    layer,
                    (u / card.width + 0.5) * source.width as f32 - 0.5,
                    (v / card.height + 0.5) * source.height as f32 - 0.5,
                );
                let room = 1. - color[3] / 255.;
                for (sum, channel) in color.iter_mut().zip(texel) {
                    *sum += channel * room;
                }
                if color[3] >= 254.5 {
                    break;
                }
            }
            let alpha = color[3];
            if alpha <= 0. {
                continue;
            }
            let shade =
                1. + SHADE * pose.strength * (projection.depth(u, v) / depth_scale).clamp(-1., 1.);
            let off_sq = (u - glare_u).powi(2) + (v - glare_v).powi(2);
            let glare = GLARE * pose.strength * (1. - off_sq / glare_radius_sq).max(0.).powi(2);
            for channel in &mut color[..3] {
                let lit = (*channel * 255. / alpha * shade).min(255.);
                *channel = lit + (255. - lit) * glare;
            }
            color[3] *= coverage;
            *pixel = color.map(|c| (c + 0.5) as u8);
        }
    };

    let threads = thread::available_parallelism().map_or(1, |n| n.get().min(MAX_THREADS));
    let stride = width * 4;
    let rows_each = height.div_ceil(threads);
    thread::scope(|scope| {
        let row = &row;
        for (band, rows) in raster.chunks_mut(rows_each * stride).enumerate() {
            scope.spawn(move || {
                for (i, out) in rows.chunks_mut(stride).enumerate() {
                    row(band * rows_each + i, out);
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
        width: 100.,
        height: 100.,
        radius: 10.,
        angle: 0.11,
        spread: 0.,
    };

    fn grey() -> Source {
        Source {
            layers: vec![[100, 100, 100, 255].repeat(100 * 100)],
            width: 100,
            height: 100,
        }
    }

    fn column_height(image: &image::RgbaImage, x: u32) -> usize {
        (0..image.height())
            .filter(|&y| image.get_pixel(x, y)[3] > 127)
            .count()
    }

    #[test]
    fn a_card_at_rest_is_the_flat_cover() {
        let image = render(&grey(), CARD, Pose::default());
        let margin = CARD.margin() as u32;
        assert_eq!(image.width(), 100 + margin * 2);
        assert_eq!(
            image.get_pixel(margin + 50, margin + 50).0,
            [100, 100, 100, 255]
        );
        assert_eq!(image.get_pixel(margin, margin)[3], 0, "rounded corner");
        assert_eq!(image.get_pixel(margin - 1, margin + 50)[3], 0);
        assert_eq!(image.get_pixel(margin, margin + 50)[3], 255);
    }

    #[test]
    fn the_hovered_side_turns_away() {
        let pose = Pose {
            x: 1.,
            y: 0.,
            strength: 1.,
        };
        let image = render(&grey(), CARD, pose);
        let margin = CARD.margin() as u32;
        let left = column_height(&image, margin + 12);
        let right = column_height(&image, image.width() - margin - 13);
        assert!(left > right, "left {left}, right {right}");
    }

    #[test]
    fn the_highlight_follows_the_pointer() {
        let pose = Pose {
            x: -0.6,
            y: -0.6,
            strength: 1.,
        };
        let image = render(&grey(), CARD, pose);
        let (w, h) = (image.width(), image.height());
        let near = image.get_pixel(w * 3 / 10, h * 3 / 10)[0];
        let far = image.get_pixel(w * 7 / 10, h * 7 / 10)[0];
        assert!(near > far, "near {near}, far {far}");
    }

    #[test]
    fn a_tilted_card_stays_close_to_its_box() {
        let card = Card {
            width: 400.,
            height: 400.,
            radius: 0.,
            ..CARD
        };
        let limit = 200. * (1. + MAX_OVERHANG) + 1.;
        for (x, y) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.), (0., -1.)] {
            let image = render(&grey(), card, Pose { x, y, strength: 1. });
            let (cx, cy) = (image.width() as f32 / 2., image.height() as f32 / 2.);
            for (px, py, pixel) in image.enumerate_pixels() {
                let off = (px as f32 + 0.5 - cx)
                    .abs()
                    .max((py as f32 + 0.5 - cy).abs());
                assert!(pixel[3] < 128 || off <= limit, "{x} {y}: {off}");
            }
        }
    }

    /// A clear front layer with a grey square in the middle, over a white one with a black rim.
    fn two_layers() -> Source {
        let paint = |color: fn(usize, usize) -> [u8; 4]| {
            (0..100 * 100)
                .flat_map(|i| color(i % 100, i / 100))
                .collect::<Vec<u8>>()
        };
        Source {
            layers: vec![
                paint(|x, y| {
                    if (40..60).contains(&x) && (40..60).contains(&y) {
                        [100, 100, 100, 255]
                    } else {
                        [0; 4]
                    }
                }),
                paint(|x, y| {
                    if x == 0 || y == 0 || x == 99 || y == 99 {
                        [0, 0, 0, 255]
                    } else {
                        [255; 4]
                    }
                }),
            ],
            width: 100,
            height: 100,
        }
    }

    #[test]
    fn the_front_layer_lies_on_the_card_and_the_back_one_slides() {
        let card = Card {
            spread: spread(0.5, CARD.angle),
            ..CARD
        };
        let pose = Pose {
            x: 1.,
            y: 0.,
            strength: 1.,
        };
        let placed = placements(3, card, pose, &Projection::new(card, pose));
        assert_eq!((placed[0].scale, placed[0].shift.0), ((1., 1.), 0.));
        assert!(placed[1].shift.0 > 0. && placed[2].shift.0 > placed[1].shift.0);
        assert!(placed[1].scale.0 < 1. && placed[2].scale.0 < placed[1].scale.0);
    }

    #[test]
    fn no_layer_shows_its_edge_at_any_tilt() {
        for angle in [0.11, 0.35] {
            for depth in [0.5, 1.5] {
                let card = Card {
                    angle,
                    spread: spread(depth, angle),
                    ..CARD
                };
                for (x, y, strength) in [
                    (1., 1., 1.),
                    (-1., 1., 1.),
                    (1., 0., 1.),
                    (0.5, -0.5, 0.5),
                    (0.1, 0.1, 0.1),
                ] {
                    let pose = Pose { x, y, strength };
                    for placed in placements(4, card, pose, &Projection::new(card, pose)) {
                        let reach = |scale: f32, shift: f32| 50. * scale + shift.abs();
                        assert!(reach(placed.scale.0, placed.shift.0) <= 50.01, "{pose:?}");
                        assert!(reach(placed.scale.1, placed.shift.1) <= 50.01, "{pose:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn layers_at_rest_are_the_flat_cover() {
        let card = Card {
            spread: spread(1.5, CARD.angle),
            ..CARD
        };
        let image = render(&two_layers(), card, Pose::default());
        let margin = CARD.margin() as u32;
        let at = |x: u32, y: u32| image.get_pixel(margin + x, margin + y).0;
        assert_eq!(at(50, 50), [100, 100, 100, 255]);
        assert_eq!(at(20, 50), [255; 4]);
        assert_eq!(at(0, 50), [0, 0, 0, 255]);
    }

    #[test]
    fn the_margin_holds_the_card_at_every_extreme() {
        for (x, y) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            let image = render(&grey(), CARD, Pose { x, y, strength: 1. });
            let (w, h) = (image.width(), image.height());
            let clipped = (0..w)
                .flat_map(|i| [(i, 0), (i, h - 1)])
                .chain((0..h).flat_map(|i| [(0, i), (w - 1, i)]))
                .any(|(px, py)| image.get_pixel(px, py)[3] > 0);
            assert!(!clipped, "{x} {y}");
        }
    }
}
