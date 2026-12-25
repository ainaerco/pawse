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

/// The glow's opacity at the cover's edge at the height of the strongest beat.
const OPACITY: f32 = 0.3;
/// How far it reaches at most past a cover of `SIDE`; smaller covers scale it down.
const REACH: f32 = 110.;
const SIDE: f32 = 600.;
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
    pub radius: f32,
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
    radius: f32,
    /// The cover's edge, tilted: the box above is the flat one.
    outline: Outline,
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
            radius,
            outline,
        } = cover;
        let most = REACH * (width.max(height) / SIDE).clamp(0.4, 1.);
        let within = |room: f32| room.clamp(1., most);
        Self {
            width,
            height,
            radius,
            outline,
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

/// The baked image: one colour, its alpha full under the tilted cover and fading out around it.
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

fn bake(shape: Shape) -> image::RgbaImage {
    let (width, height) = shape.glow_size();
    let (width, height) = (width + TEXEL * 2., height + TEXEL * 2.);
    let texels = |length: f32| (length / TEXEL).ceil().max(1.) as u32;
    let (columns, rows) = (texels(width), texels(height));
    let Rgba { r, g, b, .. } = shape.color.into();
    // gpui takes BGRA with straight alpha.
    let [b, g, r] = [b, g, r].map(|channel| (channel * 255. + 0.5) as u8);
    let Room { side, top, bottom } = shape.reach;
    let past_cover = shape.outline.distance();
    let (half_w, half_h) = (width / 2. - TEXEL, height / 2. - TEXEL);
    image::RgbaImage::from_fn(columns, rows, |column, row| {
        // From the centre of the glow's box.
        let x = ((column as f32 + 0.5) / columns as f32 - 0.5) * width;
        let y = ((row as f32 + 0.5) / rows as f32 - 0.5) * height;
        // From the tilted cover's edge to the edge of the flat box, which rounds its corners
        // further out like the cover's.
        let past = past_cover(x, y + (bottom - top) / 2.).max(0.);
        let round = shape.radius + side.min(if y < 0. { top } else { bottom });
        let (qx, qy) = (x.abs() - half_w + round, y.abs() - half_h + round);
        let left = round - qx.max(qy).min(0.) - qx.max(0.).hypot(qy.max(0.));
        let near = if past > 0. {
            left.max(0.) / (past + left.max(0.))
        } else {
            1.
        };
        let alpha = near * near * (3. - 2. * near);
        image::Rgba([b, g, r, (alpha * 255. + 0.5) as u8])
    })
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
        let radius = 12.;
        let cover = Cover {
            width,
            height,
            radius,
            outline: Outline::posed(width, height, radius, pose.0, pose.1, pose.2),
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
    fn the_glow_starts_at_the_tilted_cover_and_ends_where_its_room_does(
        #[case] size: (f32, f32),
        #[case] room: Room,
    ) {
        for pose in [FLAT, (1., 1., 1.), (-1., 0.3, 1.), (0., -1., 1.)] {
            let shape = posed(size, room, pose);
            let Room { side, top, bottom } = shape.reach;
            assert!(side <= room.side && top <= room.top && bottom <= room.bottom);
            let image = bake(shape);
            let glow = shape.glow_size();
            let (w, h) = (image.width(), image.height());
            let past_cover = shape.outline.distance();
            for (column, row, pixel) in image.enumerate_pixels() {
                let x = ((column as f32 + 0.5) / w as f32 - 0.5) * (glow.0 + TEXEL * 2.);
                let y = ((row as f32 + 0.5) / h as f32 - 0.5) * (glow.1 + TEXEL * 2.)
                    + (bottom - top) / 2.;
                let past = past_cover(x, y);
                let at = format!("{pose:?} {column} {row}: {past} {pixel:?}");
                if past <= 0. {
                    assert_eq!(pixel[3], 255, "{at}");
                } else if past > 20. {
                    assert!(pixel[3] < 252, "{at}");
                }
                if column == 0 || row == 0 || column == w - 1 || row == h - 1 {
                    assert_eq!(pixel[3], 0, "{at}");
                }
                assert_eq!(pixel.0[..3], [0, 128, 255]);
            }
        }
    }

    #[test]
    fn the_glow_fades_around_a_corner_as_it_does_beside_an_edge() {
        let image = bake(shape((600., 600.), WIDE_OPEN));
        let middle = image.width() / 2;
        // From the middle of an edge, and from the rounded corner along its diagonal.
        let start = (110. + TEXEL) / TEXEL;
        let corner = start + 12. * (1. - 0.5_f32.sqrt()) / TEXEL;
        for past in [20., 50., 80.] {
            let out = past / TEXEL;
            let beside = image.get_pixel((start - out) as u32, middle)[3];
            let slant = (corner - out * 0.5_f32.sqrt()) as u32;
            let around = image.get_pixel(slant, slant)[3];
            assert!(beside.abs_diff(around) < 16, "{past}: {beside} {around}");
        }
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
