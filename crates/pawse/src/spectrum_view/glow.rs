//! The soft light behind the cover that a beat brings up.

use std::sync::Arc;

use gpui::{
    AppContext, Context, Hsla, IntoElement, ObjectFit, ParentElement, RenderImage, Rgba, Styled,
    StyledImage, Task, div, img, px,
};

use super::SpectrumView;
use crate::cover_art_cache::drop_atlas_tile;
use crate::cover_skin::color::to_oklch;
use crate::cover_tilt::Outline;

/// The glow's opacity at the height of the strongest beat where it is not blurred out; at the
/// cover's edge half of it is left.
const OPACITY: f32 = 0.6;
/// How far it reaches at most past a cover of `SIDE`; smaller covers scale it down.
const REACH: f32 = 110.;
const SIDE: f32 = 600.;
/// The blur's standard deviation, as a share of the reach: little is left where it ends.
const BLUR: f32 = 0.45;
/// How far before the edge of its box the glow starts to fade out.
const FADE: f32 = 60.;
/// One more texel on each side is baked and clipped: stretched, the outermost one takes in
/// the image's neighbour in the atlas.
const TEXEL: f32 = 4.;
/// The image is stretched to a cover whose sides differ by less than this share, as while the
/// control bar slides in.
const TOLERANCE: f32 = 0.1;
/// A colour darker than `DARK` with less chroma than `GREY` would be a shadow, not a light.
const DARK: f32 = 0.6;
const GREY: f32 = 0.04;

/// The cover the glow lies behind: its flat box and its edge as it is tilted now.
#[derive(Debug, Clone, Copy)]
pub struct Cover {
    pub width: f32,
    pub height: f32,
    pub outline: Outline,
}

/// The free space around a cover, up to where the view is clipped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    pub side: f32,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Shape {
    width: f32,
    height: f32,
    /// The cover's edge, tilted: the box above is the flat one.
    outline: Outline,
    /// The standard deviation of the blur.
    blur: f32,
    /// How far the glow goes on each side.
    reach: Room,
    color: Hsla,
}

impl Shape {
    /// The glow fades out inside `room`, or a clip would cut it off in a hard edge.
    fn new(cover: Cover, room: Room, color: Hsla) -> Self {
        let Cover {
            width,
            height,
            outline,
        } = cover;
        let most = REACH * (width.max(height) / SIDE).clamp(0.4, 1.);
        let within = |room: f32| room.clamp(1., most);
        Self {
            width,
            height,
            outline,
            blur: most * BLUR,
            reach: Room {
                side: within(room.side),
                top: within(room.top),
                bottom: within(room.bottom),
            },
            color,
        }
    }

    fn glow_size(&self) -> (f32, f32) {
        let Room { side, top, bottom } = self.reach;
        (self.width + side * 2., self.height + top + bottom)
    }

    /// Whether an image baked for this shape can stand for `other`, tilt aside.
    fn fits(&self, other: &Self) -> bool {
        let near = |from: f32, to: f32, of: f32| (from - to).abs() <= of * TOLERANCE;
        let (from, to) = (self.reach, other.reach);
        self.color == other.color
            && near(self.width, other.width, other.width)
            && near(self.height, other.height, other.height)
            && near(from.side, to.side, REACH)
            && near(from.top, to.top, REACH)
            && near(from.bottom, to.bottom, REACH)
    }
}

fn shines(color: Hsla) -> bool {
    let color = to_oklch(color);
    color.l >= DARK || color.c >= GREY
}

/// The baked image: the blurred alpha of the tilted cover in one colour.
#[derive(Default)]
pub struct Glow {
    baked: Option<(Shape, Arc<RenderImage>)>,
    baking: Option<Task<()>>,
}

/// The glow as it is drawn in one frame.
#[derive(Clone)]
pub struct GlowFrame {
    image: Arc<RenderImage>,
    shape: Shape,
    opacity: f32,
}

impl Glow {
    /// The image for `shape`, or the one before it until it is baked. A tilt is followed only
    /// while the glow is `lit`.
    fn image(
        &mut self,
        shape: Shape,
        lit: bool,
        cx: &mut Context<SpectrumView>,
    ) -> Option<Arc<RenderImage>> {
        let fits = self
            .baked
            .as_ref()
            .is_some_and(|(of, _)| of.fits(&shape) && (!lit || of.outline == shape.outline));
        // One at a time: while a theme fades or the cover turns, each finished one asks for
        // the next.
        if !fits && self.baking.is_none() && shape.width >= 1. && shape.height >= 1. {
            let raster = cx.background_spawn(async move { bake(shape) });
            self.baking = Some(cx.spawn(async move |this, cx| {
                let raster = raster.await;
                let _ = this.update(cx, |this, cx| {
                    this.glow.baking = None;
                    let image = Arc::new(RenderImage::new(vec![image::Frame::new(raster)]));
                    if let Some((_, old)) = this.glow.baked.replace((shape, image)) {
                        drop_atlas_tile(old, cx);
                    }
                });
            }));
        }
        self.baked.as_ref().map(|(_, image)| image.clone())
    }

    pub fn release(&mut self, cx: &mut Context<SpectrumView>) {
        self.baking = None;
        if let Some((_, old)) = self.baked.take() {
            drop_atlas_tile(old, cx);
        }
    }

    /// What to draw behind this cover; nothing between two beats or in a colour
    /// that gives no light.
    pub fn frame(
        &mut self,
        cover: Cover,
        room: Room,
        color: Hsla,
        pulse: f32,
        cx: &mut Context<SpectrumView>,
    ) -> Option<GlowFrame> {
        if !shines(color) {
            self.release(cx);
            return None;
        }
        let shape = Shape::new(cover, room, color);
        let lit = pulse > 0.;
        let image = self.image(shape, lit, cx)?;
        lit.then_some(GlowFrame {
            image,
            shape,
            opacity: OPACITY * pulse,
        })
    }
}

/// `glow` around a cover that starts `inset` from its `relative` parent's top left corner.
/// Draw it before the cover's shadow and the rays.
pub fn glow_under(glow: GlowFrame, inset: f32) -> impl IntoElement {
    let GlowFrame {
        image,
        shape,
        opacity,
    } = glow;
    let (width, height) = shape.glow_size();
    div()
        .absolute()
        .left(px(inset - shape.reach.side))
        .top(px(inset - shape.reach.top))
        .w(px(width))
        .h(px(height))
        .overflow_hidden()
        .child(
            img(image)
                .absolute()
                .left(px(-TEXEL))
                .top(px(-TEXEL))
                .w(px(width + TEXEL * 2.))
                .h(px(height + TEXEL * 2.))
                .object_fit(ObjectFit::Fill)
                .opacity(opacity),
        )
}

/// The tilted cover's alpha, blurred, in the glow's colour.
fn bake(shape: Shape) -> image::RgbaImage {
    let (width, height) = shape.glow_size();
    let (width, height) = (width + TEXEL * 2., height + TEXEL * 2.);
    let texels = |length: f32| (length / TEXEL).ceil().max(1.) as usize;
    let (columns, rows) = (texels(width), texels(height));
    let Room { side, top, bottom } = shape.reach;
    // The middle of a texel, from the middle of the glow's box.
    let x = |column: usize| ((column as f32 + 0.5) / columns as f32 - 0.5) * width;
    let y = |row: usize| ((row as f32 + 0.5) / rows as f32 - 0.5) * height;

    let past_cover = shape.outline.distance();
    let mut alpha = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        let y = y(row) + (bottom - top) / 2.;
        alpha.extend(
            (0..columns).map(|column| (0.5 - past_cover(x(column), y) / TEXEL).clamp(0., 1.)),
        );
    }
    let blur = shape.blur / TEXEL;
    // Along the rows, then, turned, along the columns, and turned back.
    let alpha = blurred_and_turned(alpha, columns, blur);
    let alpha = blurred_and_turned(alpha, rows, blur);

    // Where the blur goes on past the box, it still fades out before its edge.
    let fade = |left: f32, reach: f32| {
        let share = (left / reach.min(FADE)).clamp(0., 1.);
        share * share * (3. - 2. * share)
    };
    let (half_w, half_h) = (width / 2. - TEXEL, height / 2. - TEXEL);
    let Rgba { r, g, b, .. } = shape.color.into();
    // gpui takes BGRA with straight alpha.
    let [b, g, r] = [b, g, r].map(|channel| (channel * 255. + 0.5) as u8);
    image::RgbaImage::from_fn(columns as u32, rows as u32, |column, row| {
        let (column, row) = (column as usize, row as usize);
        let (x, y) = (x(column), y(row));
        let alpha = alpha[row * columns + column]
            * fade(half_w - x.abs(), side)
            * fade(half_h - y.abs(), if y < 0. { top } else { bottom });
        image::Rgba([b, g, r, (alpha * 255. + 0.5) as u8])
    })
}

/// Three box blurs along the rows, close to a Gaussian of the standard deviation `blur`; the
/// result has rows and columns swapped. Outside there is nothing.
fn blurred_and_turned(mut from: Vec<f32>, columns: usize, blur: f32) -> Vec<f32> {
    let rows = from.len() / columns;
    let half = (((4. * blur * blur + 1.).sqrt() - 1.) / 2.).round() as usize;
    let share = 1. / (half * 2 + 1) as f32;
    let mut line = vec![0.; columns];
    for row in from.chunks_exact_mut(columns) {
        for _ in 0..3 {
            let mut sum: f32 = row.iter().take(half).sum();
            for (i, out) in line.iter_mut().enumerate() {
                sum += row.get(i + half).copied().unwrap_or(0.);
                *out = sum * share;
                sum -= i.checked_sub(half).map_or(0., |i| row[i]);
            }
            row.copy_from_slice(&line);
        }
    }
    (0..columns)
        .flat_map(|column| (0..rows).map(move |row| (column, row)))
        .map(|(column, row)| from[row * columns + column])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const WIDE_OPEN: Room = Room {
        side: 500.,
        top: 500.,
        bottom: 500.,
    };

    const FLAT: (f32, f32, f32) = (0., 0., 0.);

    fn posed((width, height): (f32, f32), room: Room, pose: (f32, f32, f32)) -> Shape {
        let orange = Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 1.,
        };
        let cover = Cover {
            width,
            height,
            outline: Outline::posed(width, height, 12., pose.0, pose.1, pose.2),
        };
        Shape::new(cover, room, orange.into())
    }

    fn shape(size: (f32, f32), room: Room) -> Shape {
        posed(size, room, FLAT)
    }

    #[rstest]
    #[case::square((600., 600.), WIDE_OPEN)]
    #[case::wide((900., 400.), WIDE_OPEN)]
    #[case::tall((180., 320.), WIDE_OPEN)]
    #[case::under_a_header((600., 600.), Room { top: 24., ..WIDE_OPEN })]
    #[case::beside_a_panel((900., 400.), Room { side: 40., ..WIDE_OPEN })]
    fn the_glow_fades_out_from_the_cover_and_ends_where_its_room_does(
        #[case] size: (f32, f32),
        #[case] room: Room,
    ) {
        for pose in [FLAT, (1., 1., 1.), (-1., 0.3, 1.), (0., -1., 1.)] {
            let shape = posed(size, room, pose);
            let Room { side, top, bottom } = shape.reach;
            assert!(side <= room.side && top <= room.top && bottom <= room.bottom);
            let image = bake(shape);
            let (w, h) = (image.width(), image.height());
            for (column, row, pixel) in image.enumerate_pixels() {
                if column == 0 || row == 0 || column == w - 1 || row == h - 1 {
                    assert_eq!(pixel[3], 0, "{pose:?} {column} {row}");
                }
                assert_eq!(pixel.0[..3], [0, 128, 255]);
            }
            let across: Vec<u8> = (0..w).map(|x| image.get_pixel(x, h / 2)[3]).collect();
            let down: Vec<u8> = (0..h).map(|y| image.get_pixel(w / 2, y)[3]).collect();
            for line in [across, down] {
                let (first, last) = line.split_at(line.len() / 2);
                assert!(first.is_sorted(), "{pose:?}: {first:?}");
                assert!(last.is_sorted_by(|a, b| a >= b), "{pose:?}: {last:?}");
            }
        }
    }

    /// The glow's alpha at a point measured from the cover's centre, 0 to 1.
    fn glow_at(image: &image::RgbaImage, x: f32, y: f32) -> f32 {
        let at = |v: f32, side: u32| (v / TEXEL + side as f32 / 2.) as u32;
        f32::from(image.get_pixel(at(x, image.width()), at(y, image.height()))[3]) / 255.
    }

    #[test]
    fn the_glow_is_the_covers_blurred_alpha() {
        let image = bake(shape((600., 600.), WIDE_OPEN));
        assert!(glow_at(&image, 0., 0.) > 0.99);
        let blur = 110. * BLUR;
        // What a Gaussian leaves of a straight edge, by standard deviations from it.
        for (away, left) in [(-1., 0.841), (0., 0.5), (0.5, 0.309), (1., 0.159)] {
            let alpha = glow_at(&image, 300. + away * blur, 0.);
            assert!((alpha - left).abs() < 0.04, "{away}: {alpha}");
        }
        let corner = glow_at(&image, 300., 300.);
        assert!((0.2..0.27).contains(&corner), "{corner}");
    }

    #[test]
    fn the_glow_leans_with_the_cover() {
        let image = bake(posed((600., 600.), WIDE_OPEN, (1., 0., 1.)));
        // The right side turned away, so it is the shorter one.
        let (left, right) = (glow_at(&image, -290., 300.), glow_at(&image, 290., 300.));
        assert!(left > right + 0.03, "{left} {right}");
    }

    #[rstest]
    #[case::near_black(0x17_17_17, false)]
    #[case::slate(0x58_6e_75, false)]
    #[case::near_white(0xfa_fa_fa, true)]
    #[case::deep_blue(0x00_60_de, true)]
    #[case::deep_red(0x72_02_02, true)]
    fn a_dark_grey_gives_no_light(#[case] color: u32, #[case] light: bool) {
        assert_eq!(shines(gpui::rgb(color).into()), light);
    }

    #[test]
    fn one_image_serves_a_cover_that_changes_a_little() {
        let baked = shape((600., 600.), WIDE_OPEN);
        assert!(baked.fits(&shape((640., 560.), WIDE_OPEN)));
        assert!(!baked.fits(&shape((700., 600.), WIDE_OPEN)));
        assert!(!baked.fits(&shape((600., 500.), WIDE_OPEN)));
        let narrow = Room {
            side: 40.,
            ..WIDE_OPEN
        };
        assert!(!baked.fits(&shape((600., 600.), narrow)));
        let other = Shape {
            color: gpui::white(),
            ..baked
        };
        assert!(!baked.fits(&other));
    }
}
