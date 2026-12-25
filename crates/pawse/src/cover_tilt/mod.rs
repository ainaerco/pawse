mod shadow;
mod warp;

use std::sync::Arc;
use std::time::Instant;

use gpui::{
    App, Context, Corners, DispatchPhase, Entity, IntoElement, MouseExitEvent, MouseMoveEvent,
    Pixels, Point, RenderImage, Size, Styled, Task, Window, canvas, img, px,
};

use self::warp::{Card, Pose, Projection, Source};
use crate::cover_art_cache::drop_atlas_tile;
use crate::cover_layers::{self, CoverLayers};

/// Longest side of the card the CPU draws, in device pixels; a larger cover is stretched.
pub const MAX_SIDE: f32 = 1280.;
/// The prepared copy is redone once the card's size is this far from it.
const RESIZE_TOLERANCE: f32 = 0.2;
const FOLLOW_TAU: f32 = 0.09;
const SETTLE_TAU: f32 = 0.16;
const DT_MAX: f32 = 0.05;
const EPS: f32 = 0.002;

struct Prepared {
    origin: Arc<RenderImage>,
    source: Arc<Source>,
}

struct Drawn {
    card: Card,
    pose: Pose,
    source: Arc<Source>,
    image: Arc<RenderImage>,
}

struct DrawnShadow {
    card: Card,
    pose: Pose,
    image: Arc<RenderImage>,
}

/// What the cover view draws this frame.
pub struct TiltFrame {
    /// The tilted cover, drawn in place of the flat layers; `None` at rest.
    pub image: Option<Arc<RenderImage>>,
    /// How far `image` reaches past the cover's box on every side.
    pub outset: f32,
}

/// The edge of a cover as it is posed, for what is drawn around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outline {
    card: Card,
    pose: Pose,
}

impl Outline {
    /// How far a point, measured from the centre of the cover's box, lies outside the edge;
    /// negative inside.
    pub fn distance(&self) -> impl Fn(f32, f32) -> f32 + use<> {
        let card = self.card;
        let projection = Projection::new(card, self.pose);
        move |x, y| {
            let (u, v) = projection.unproject(x, y);
            warp::rounded_distance(u, v, card) * projection.zoom
        }
    }
}

#[derive(Default)]
pub struct CoverTilt {
    pointer: Option<(f32, f32)>,
    pose: Pose,
    stepped_at: Option<Instant>,
    system_reduced: bool,
    prepared: Option<Prepared>,
    preparing: Option<(Arc<RenderImage>, Task<()>)>,
    drawn: Option<Drawn>,
    drawn_shadow: Option<DrawnShadow>,
}

fn ease(pose: Pose, target: Pose, dt: f32, tau: f32) -> Pose {
    let k = 1. - (-dt / tau).exp();
    let step = |from: f32, to: f32| {
        let next = from + (to - from) * k;
        if (to - next).abs() < EPS { to } else { next }
    };
    Pose {
        x: step(pose.x, target.x),
        y: step(pose.y, target.y),
        strength: step(pose.strength, target.strength),
    }
}

/// Where `position` lies from the cover's `center`, -1 to 1 on each axis, reaching the ends
/// at the edges of the window.
fn pointer_from(
    center: Point<Pixels>,
    window: Size<Pixels>,
    position: Point<Pixels>,
) -> (f32, f32) {
    let axis = |at: Pixels, center: Pixels, end: Pixels| {
        let offset = f32::from(at - center);
        let room = if offset < 0. {
            f32::from(center)
        } else {
            f32::from(end - center)
        };
        (offset / room.max(1.)).clamp(-1., 1.)
    };
    (
        axis(position.x, center.x, window.width),
        axis(position.y, center.y, window.height),
    )
}

type View<'a> = image::ImageBuffer<image::Rgba<u8>, &'a [u8]>;

/// `picture` cropped to the card's shape and scaled to its size.
fn fit(picture: &View, width: u32, height: u32) -> image::RgbaImage {
    let (w, h) = picture.dimensions();
    let scale = (w as f32 / width as f32).min(h as f32 / height as f32);
    let crop_w = ((width as f32 * scale).round() as u32).clamp(1, w);
    let crop_h = ((height as f32 * scale).round() as u32).clamp(1, h);
    let cropped =
        image::imageops::crop_imm(picture, (w - crop_w) / 2, (h - crop_h) / 2, crop_w, crop_h);
    image::imageops::resize(
        &*cropped,
        width,
        height,
        image::imageops::FilterType::Triangle,
    )
}

/// The cover at the card's size: its `layers`, or `origin` as the only one.
fn prepare(
    origin: &RenderImage,
    layers: Option<&CoverLayers>,
    width: u32,
    height: u32,
) -> Option<Source> {
    let fitted = match layers {
        Some(layers) => layers
            .images
            .iter()
            .map(|layer| {
                let view = View::from_raw(layer.width(), layer.height(), layer.as_raw())?;
                Some(fit(&view, width, height).into_raw())
            })
            .collect::<Option<_>>()?,
        None => {
            let size = origin.size(0);
            let (w, h) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
            let mut only = fit(&View::from_raw(w, h, origin.as_bytes(0)?)?, width, height);
            cover_layers::premultiply(&mut only);
            vec![only.into_raw()]
        }
    };
    Some(Source {
        width: width as usize,
        height: height as usize,
        layers: fitted,
    })
}

impl CoverTilt {
    fn point_at(&mut self, pointer: Option<(f32, f32)>, cx: &mut Context<Self>) {
        if self.pointer == pointer {
            return;
        }
        // Read on every entry, so a change of the OS setting applies without a restart.
        if self.pointer.is_none() {
            self.system_reduced = window_level::system_reduce_motion();
        }
        self.pointer = pointer;
        // With reduced motion there is nothing to redraw.
        if !(self.system_reduced || cx.reduce_motion()) {
            cx.notify();
        }
    }

    /// `release`, and forgets the pointer and the shadow: for when the cover leaves the
    /// screen.
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.pointer = None;
        self.release(cx);
        if let Some(drawn) = self.drawn_shadow.take() {
            drop_atlas_tile(drawn.image, cx);
        }
    }

    /// Drops the tilt at once and frees what it holds.
    pub fn release(&mut self, cx: &mut Context<Self>) {
        self.pose = Pose::default();
        self.stepped_at = None;
        self.prepared = None;
        self.preparing = None;
        self.release_drawn(cx);
    }

    fn release_drawn(&mut self, cx: &mut Context<Self>) {
        if let Some(drawn) = self.drawn.take() {
            drop_atlas_tile(drawn.image, cx);
        }
    }

    /// The edge of a `width` × `height` cover as it is posed now.
    pub fn outline(&self, width: f32, height: f32, radius: f32) -> Outline {
        Outline {
            card: Card {
                width,
                height,
                radius,
            },
            pose: self.pose,
        }
    }

    /// The shadow of a `width` × `height` cover as it is posed now; flat at rest.
    pub fn shadow(
        &mut self,
        width: f32,
        height: f32,
        radius: f32,
        cx: &mut Context<Self>,
    ) -> Arc<RenderImage> {
        let card = Card {
            width,
            height,
            radius,
        };
        if let Some(drawn) = &self.drawn_shadow
            && drawn.card == card
            && drawn.pose == self.pose
        {
            return drawn.image.clone();
        }
        let raster = shadow::render(card, self.pose);
        let image = Arc::new(RenderImage::new(vec![image::Frame::new(raster)]));
        let old = self.drawn_shadow.replace(DrawnShadow {
            card,
            pose: self.pose,
            image: image.clone(),
        });
        if let Some(old) = old {
            drop_atlas_tile(old.image, cx);
        }
        image
    }

    /// Steps the motion and draws the card for a cover box of `width` × `height`. Call
    /// from the render of the view that shows `layer`. `layers` belong to `cover`, which
    /// shows them stacked.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        cover: Option<Arc<RenderImage>>,
        layers: Option<Arc<CoverLayers>>,
        width: f32,
        height: f32,
        radius: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TiltFrame {
        let flat = TiltFrame {
            image: None,
            outset: 0.,
        };
        let reduced = cx.reduce_motion() || self.system_reduced;
        let Some(cover) = cover.filter(|_| !reduced && width > 0. && height > 0.) else {
            self.release(cx);
            return flat;
        };
        // Windows and Linux report a pointer leaving the window only through this flag, with
        // a redraw and no `MouseExitEvent`.
        if !cfg!(target_os = "macos") && !window.is_window_hovered() {
            self.pointer = None;
        }
        if self.pointer.is_none() && self.pose == Pose::default() {
            self.stepped_at = None;
            self.release_drawn(cx);
            return flat;
        }

        let device = window.scale_factor();
        let scale = device * (MAX_SIDE / (width.max(height) * device)).min(1.);
        let card = Card {
            width: (width * scale).round(),
            height: (height * scale).round(),
            radius: radius * scale,
        };
        self.ensure_prepared(&cover, layers, card, cx);
        let Some(source) = self
            .prepared
            .as_ref()
            .filter(|p| Arc::ptr_eq(&p.origin, &cover))
            .map(|p| p.source.clone())
        else {
            // While a new picture is scaled (the full-size art replacing the thumbnail),
            // the last card stays up, so the cover does not snap flat under its shadow.
            return self.drawn.as_ref().map_or(flat, |d| TiltFrame {
                image: Some(d.image.clone()),
                outset: d.card.margin() as f32 / scale,
            });
        };

        let (target, tau) = match self.pointer {
            Some((x, y)) => (Pose { x, y, strength: 1. }, FOLLOW_TAU),
            None => (Pose::default(), SETTLE_TAU),
        };
        let now = Instant::now();
        let dt = self
            .stepped_at
            .map_or(1. / 60., |at| now.duration_since(at).as_secs_f32())
            .min(DT_MAX);
        self.pose = ease(self.pose, target, dt, tau);
        if self.pose == target {
            self.stepped_at = None;
        } else {
            self.stepped_at = Some(now);
            window.request_animation_frame();
        }
        if self.pose == Pose::default() {
            self.release_drawn(cx);
            return flat;
        }

        let stale = self.drawn.as_ref().is_none_or(|d| {
            d.card != card || d.pose != self.pose || !Arc::ptr_eq(&d.source, &source)
        });
        if stale {
            let raster = warp::render(&source, card, self.pose);
            self.release_drawn(cx);
            self.drawn = Some(Drawn {
                card,
                pose: self.pose,
                source,
                image: Arc::new(RenderImage::new(vec![image::Frame::new(raster)])),
            });
        }
        TiltFrame {
            image: self.drawn.as_ref().map(|d| d.image.clone()),
            outset: card.margin() as f32 / scale,
        }
    }

    fn ensure_prepared(
        &mut self,
        cover: &Arc<RenderImage>,
        layers: Option<Arc<CoverLayers>>,
        card: Card,
        cx: &mut Context<Self>,
    ) {
        let fits = self.prepared.as_ref().is_some_and(|p| {
            Arc::ptr_eq(&p.origin, cover)
                && (p.source.width as f32 - card.width).abs() <= card.width * RESIZE_TOLERANCE
                && (p.source.height as f32 - card.height).abs() <= card.height * RESIZE_TOLERANCE
        });
        let running = self
            .preparing
            .as_ref()
            .is_some_and(|(origin, _)| Arc::ptr_eq(origin, cover));
        if fits || running {
            return;
        }
        let origin = cover.clone();
        let (width, height) = (card.width.max(1.) as u32, card.height.max(1.) as u32);
        let load = cx.background_executor().spawn({
            let origin = origin.clone();
            async move { prepare(&origin, layers.as_deref(), width, height) }
        });
        let task = cx.spawn({
            let origin = origin.clone();
            async move |this, cx| {
                let source = load.await;
                let _ = this.update(cx, |this, cx| {
                    this.preparing = None;
                    if let Some(source) = source {
                        this.prepared = Some(Prepared {
                            origin,
                            source: Arc::new(source),
                        });
                        cx.notify();
                    }
                });
            }
        });
        self.preparing = Some((origin, task));
    }
}

/// `shadow` placed under the cover's box, which must be its `relative` parent.
pub fn shadow_under(shadow: Arc<RenderImage>) -> impl IntoElement {
    let texels = shadow.size(0);
    img(shadow)
        .absolute()
        .left(px(-shadow::PAD))
        .top(px(-shadow::PAD))
        .w(px(texels.width.0 as f32 * shadow::TEXEL))
        .h(px(texels.height.0 as f32 * shadow::TEXEL))
}

/// Fills the cover's box: watches the pointer over the whole window and paints the tilted
/// cover.
pub fn layer(tilt: Entity<CoverTilt>, frame: TiltFrame) -> impl IntoElement + Styled {
    let TiltFrame { image, outset } = frame;
    canvas(
        |_, _, _| {},
        move |bounds, (), window: &mut Window, _: &mut App| {
            if let Some(image) = image {
                let drawn = bounds.dilate(gpui::px(outset));
                if let Err(e) =
                    window.paint_image(drawn, drawn, Corners::default(), image, 0, false)
                {
                    log::warn!("cover tilt: {e:?}");
                }
            }
            let left = tilt.clone();
            // Capture, so a control that stops the event does not freeze the tilt.
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let pointer =
                        pointer_from(bounds.center(), window.viewport_size(), event.position);
                    tilt.update(cx, |tilt, cx| tilt.point_at(Some(pointer), cx));
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    left.update(cx, |tilt, cx| tilt.point_at(None, cx));
                }
            });
        },
    )
}

#[cfg(test)]
impl Outline {
    pub fn posed(width: f32, height: f32, radius: f32, x: f32, y: f32, strength: f32) -> Self {
        let tilt = CoverTilt {
            pose: Pose { x, y, strength },
            ..Default::default()
        };
        tilt.outline(width, height, radius)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_is_the_edge_of_the_drawn_card() {
        let card = Card {
            width: 200.,
            height: 120.,
            radius: 20.,
        };
        let source = Source {
            layers: vec![vec![255; 200 * 120 * 4]],
            width: 200,
            height: 120,
        };
        for (x, y, strength) in [(0., 0., 0.), (1., -1., 1.), (-0.4, 1., 1.)] {
            let raster = warp::render(&source, card, Pose { x, y, strength });
            let outside = Outline::posed(200., 120., 20., x, y, strength).distance();
            let (w, h) = (raster.width() as f32, raster.height() as f32);
            for (column, row, pixel) in raster.enumerate_pixels() {
                let away = outside(column as f32 + 0.5 - w / 2., row as f32 + 0.5 - h / 2.);
                assert!(away < 1. || pixel[3] == 0, "{column} {row}: {away}");
                assert!(away > -1. || pixel[3] == 255, "{column} {row}: {away}");
            }
        }
    }

    #[test]
    fn the_pose_eases_to_its_target_and_stops_there() {
        let target = Pose {
            x: 1.,
            y: -0.5,
            strength: 1.,
        };
        let first = ease(Pose::default(), target, 1. / 60., FOLLOW_TAU);
        assert!(first.x > 0. && first.x < 1., "{first:?}");
        let settled = (0..120).fold(first, |pose, _| ease(pose, target, 1. / 60., FOLLOW_TAU));
        assert_eq!(settled, target);
    }

    #[test]
    fn the_pointer_is_read_across_the_window() {
        let at = |x: f32, y: f32| {
            pointer_from(
                gpui::point(gpui::px(300.), gpui::px(200.)),
                gpui::size(gpui::px(1000.), gpui::px(400.)),
                gpui::point(gpui::px(x), gpui::px(y)),
            )
        };
        assert_eq!(at(300., 200.), (0., 0.));
        assert_eq!(at(0., 0.), (-1., -1.));
        assert_eq!(at(1000., 400.), (1., 1.));
        assert_eq!(at(650., 100.), (0.5, -0.5));
    }

    #[test]
    fn a_copy_takes_the_shape_of_the_card() {
        let origin = RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(200, 100))]);
        let source = prepare(&origin, None, 50, 50).unwrap();
        assert_eq!((source.width, source.height), (50, 50));
        assert_eq!(source.layers.len(), 1);
        assert_eq!(source.layers[0].len(), 50 * 50 * 4);

        let layers = CoverLayers {
            images: vec![image::RgbaImage::new(200, 100); 3],
        };
        let source = prepare(&origin, Some(&layers), 50, 50).unwrap();
        assert_eq!(source.layers.len(), 3);
        assert!(source.layers.iter().all(|l| l.len() == 50 * 50 * 4));
    }
}
