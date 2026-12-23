mod warp;

use std::sync::Arc;
use std::time::Instant;

use gpui::{
    App, Bounds, Context, Corners, DispatchPhase, Entity, IntoElement, MouseExitEvent,
    MouseMoveEvent, Pixels, Point, RenderImage, Styled, Task, Window, canvas,
};

use self::warp::{Card, Pose, Source};
use crate::cover_art_cache::drop_atlas_tile;

/// Longest side of the card the CPU draws, in device pixels; a larger cover is stretched.
const MAX_SIDE: f32 = 1280.;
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

/// What the cover view draws this frame.
pub struct TiltFrame {
    /// The tilted cover, drawn in place of the flat layers; `None` at rest.
    pub image: Option<Arc<RenderImage>>,
    /// Where the card looks, -1 to 1 on each axis, for the shadow.
    pub lean: (f32, f32),
    /// How far `image` reaches past the cover's box on every side.
    pub outset: f32,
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

fn pointer_in(bounds: Bounds<Pixels>, position: Point<Pixels>) -> (f32, f32) {
    let axis = |at: Pixels, from: Pixels, len: Pixels| {
        (f32::from(at - from) / f32::from(len).max(1.) * 2. - 1.).clamp(-1., 1.)
    };
    (
        axis(position.x, bounds.origin.x, bounds.size.width),
        axis(position.y, bounds.origin.y, bounds.size.height),
    )
}

/// A copy of `origin` cropped to the card's shape and scaled to its size.
fn prepare(origin: &RenderImage, width: u32, height: u32) -> Option<Source> {
    let size = origin.size(0);
    let (w, h) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
    let view = image::ImageBuffer::<image::Rgba<u8>, &[u8]>::from_raw(w, h, origin.as_bytes(0)?)?;
    let scale = (w as f32 / width as f32).min(h as f32 / height as f32);
    let crop_w = ((width as f32 * scale).round() as u32).clamp(1, w);
    let crop_h = ((height as f32 * scale).round() as u32).clamp(1, h);
    let cropped =
        image::imageops::crop_imm(&view, (w - crop_w) / 2, (h - crop_h) / 2, crop_w, crop_h);
    let scaled = image::imageops::resize(
        &*cropped,
        width,
        height,
        image::imageops::FilterType::Triangle,
    );
    Some(Source {
        width: width as usize,
        height: height as usize,
        pixels: scaled.into_raw(),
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
        cx.notify();
    }

    /// `release`, and forgets the pointer: for when the cover leaves the screen.
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.pointer = None;
        self.release(cx);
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

    /// Steps the motion and draws the card for a cover box of `width` × `height`. Call
    /// from the render of the view that shows `layer`.
    pub fn frame(
        &mut self,
        cover: Option<Arc<RenderImage>>,
        width: f32,
        height: f32,
        radius: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TiltFrame {
        let flat = TiltFrame {
            image: None,
            lean: (0., 0.),
            outset: 0.,
        };
        let reduced = cx.reduce_motion() || self.system_reduced;
        let Some(cover) = cover.filter(|_| !reduced && width > 0. && height > 0.) else {
            self.release(cx);
            return flat;
        };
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
        self.ensure_prepared(&cover, card, cx);
        let Some(source) = self
            .prepared
            .as_ref()
            .filter(|p| Arc::ptr_eq(&p.origin, &cover))
            .map(|p| p.source.clone())
        else {
            return flat;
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
            lean: (self.pose.x, self.pose.y),
            outset: card.margin() as f32 / scale,
        }
    }

    fn ensure_prepared(&mut self, cover: &Arc<RenderImage>, card: Card, cx: &mut Context<Self>) {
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
            async move { prepare(&origin, width, height) }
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

/// Fills the cover's box: watches the pointer over it and paints the tilted cover.
pub fn layer(tilt: Entity<CoverTilt>, frame: TiltFrame) -> impl IntoElement + Styled {
    let TiltFrame { image, outset, .. } = frame;
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |bounds, hitbox, window: &mut Window, _: &mut App| {
            if let Some(image) = image {
                let drawn = bounds.dilate(gpui::px(outset));
                if let Err(e) =
                    window.paint_image(drawn, drawn, Corners::default(), image, 0, false)
                {
                    log::warn!("cover tilt: {e:?}");
                }
            }
            let left = tilt.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    let pointer = hitbox
                        .is_hovered(window)
                        .then(|| pointer_in(bounds, event.position));
                    tilt.update(cx, |tilt, cx| tilt.point_at(pointer, cx));
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    left.update(cx, |tilt, cx| tilt.point_at(None, cx));
                }
            });
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_copy_takes_the_shape_of_the_card() {
        let origin = RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(200, 100))]);
        let source = prepare(&origin, 50, 50).unwrap();
        assert_eq!((source.width, source.height), (50, 50));
        assert_eq!(source.pixels.len(), 50 * 50 * 4);
    }
}
