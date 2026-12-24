//! Rulers for the depth and the tilt while their values are being settled. Temporary: goes
//! away with `Tuning`, whose defaults become constants.

use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div, px,
};
use gpui_component::h_flex;
use ui_components::slider::{Slider, SliderEvent};

use super::{CoverTilt, DEFAULT_ANGLE, DEFAULT_DEPTH};
use crate::cover_backdrop;
use crate::theme_colors::Colors;

const MAX_DEPTH: f32 = 1.5;
const MAX_ANGLE_DEGREES: f32 = 20.;

pub struct TuningPanel {
    depth: Entity<Slider>,
    angle: Entity<Slider>,
    _subscriptions: [Subscription; 2],
}

impl TuningPanel {
    pub fn new(tilt: Entity<CoverTilt>, cx: &mut Context<Self>) -> Self {
        let depth = cx.new(|cx| {
            Slider::new(cx)
                .max(MAX_DEPTH)
                .step(0.01)
                .default_value(DEFAULT_DEPTH)
        });
        let angle = cx.new(|cx| {
            Slider::new(cx)
                .max(MAX_ANGLE_DEGREES)
                .step(0.1)
                .default_value(DEFAULT_ANGLE.to_degrees())
        });
        let on_depth = cx.subscribe(&depth, {
            let tilt = tilt.clone();
            move |_, _, event: &SliderEvent, cx| {
                let SliderEvent::Change(depth) = event;
                tilt.update(cx, |tilt, cx| tilt.set_depth(*depth, cx));
                cx.notify();
            }
        });
        let on_angle = cx.subscribe(&angle, move |_, _, event: &SliderEvent, cx| {
            let SliderEvent::Change(degrees) = event;
            tilt.update(cx, |tilt, cx| tilt.set_angle(degrees.to_radians(), cx));
            cx.notify();
        });
        Self {
            depth,
            angle,
            _subscriptions: [on_depth, on_angle],
        }
    }
}

impl Render for TuningPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = |name: &'static str, value: String, slider: &Entity<Slider>| {
            h_flex()
                .gap_2()
                .items_center()
                .child(div().w(px(44.)).child(name))
                .child(div().w(px(140.)).child(slider.clone()))
                .child(div().w(px(44.)).child(value))
        };
        let depth = format!("{:.0}%", self.depth.read(cx).value() * 100.);
        let angle = format!("{:.1}°", self.angle.read(cx).value());
        div()
            .occlude()
            .p_2()
            .rounded(px(8.))
            .text_sm()
            .text_color(Colors::foreground(cx))
            .bg(cover_backdrop::popover_bg(
                Colors::popover(cx),
                cover_backdrop::veil_factor(cx),
            ))
            .child(row("Depth", depth, &self.depth))
            .child(row("Tilt", angle, &self.angle))
    }
}
