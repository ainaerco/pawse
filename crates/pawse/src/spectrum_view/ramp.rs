use gpui::{App, Hsla, Rgba};
use gpui_component::ActiveTheme;

use crate::cover_skin;
use crate::cover_skin::color::{Oklch, linear_to_srgb, srgb_to_linear, to_hsla, to_oklch};

/// The colours bars and rings run through.
pub const COLORS: usize = 5;
const STEPS: usize = 32;
/// How far in lightness a colour keeps from the background: the first and the last one.
const COVER_GAP: (f32, f32) = (0.28, 0.5);
/// The least difference in lightness between the two ends of a cover's scale.
const COVER_SPREAD: f32 = 0.22;
const THEME_GAP: (f32, f32) = (0.28, 0.28);
/// The level from which a shaded colour is at its brightest: about where loud music gets.
const FULL_AT: f32 = 0.7;
/// The power the level is raised to, so a bar stays dark for longer and lights up at the tip.
const CURVE: f32 = 3.;
/// How far a shaded colour is underexposed at silence, in stops, and the point of
/// the curve where it is itself.
const UNDER: f32 = 3.5;
const ITSELF_AT: f32 = 0.45;
/// How much of the grey in a colour is gone at full level.
const VIVID: f32 = 0.5;

/// How far a beat's pulse opens the exposure, in stops: half a stop is about an eighth of a
/// colour's lightness.
const PULSE_STOPS: f32 = 0.5;

/// Red, green and blue in linear light.
pub type Light = [f32; 3];

/// The main colours of the cover, or of the theme, blended into one scale.
#[derive(Debug, Clone, Copy)]
pub struct Ramp {
    colors: [Hsla; STEPS],
    /// The same colours in linear light, for `shaded`.
    light: [Light; STEPS],
    /// Away from the background: 1 is lighter, -1 darker.
    away: f32,
}

impl Ramp {
    /// The cover's colours while it also colours the theme, else the theme's own: its blue,
    /// cyan, green, yellow and red. A cover without colour leaves it to the theme too.
    /// To be read on `background`.
    pub fn current(background: Hsla, cx: &App) -> Self {
        let theme = cx.theme();
        let background = to_oklch(background).l;
        match cover_skin::main_colors(cx) {
            Some(colors) => Self::of_cover(colors, background),
            None => Self::new(
                &[theme.blue, theme.cyan, theme.green, theme.yellow, theme.red].map(to_oklch),
                background,
                THEME_GAP,
            ),
        }
    }

    /// From the colour closest to the background to the one that stands out most.
    fn of_cover(colors: &[Oklch], background: f32) -> Self {
        let away = away_from(background);
        let mut sorted = [Oklch {
            l: 0.,
            c: 0.,
            h: 0.,
        }; COLORS];
        let mut count = colors.len().min(COLORS);
        sorted[..count].copy_from_slice(&colors[..count]);
        sorted[..count].sort_by(|a, b| (a.l * away).total_cmp(&(b.l * away)));
        if count == 1 {
            sorted[1] = sorted[0];
            count = 2;
        }
        let loudest = sorted[count - 1].l;
        if (loudest - sorted[0].l) * away < COVER_SPREAD {
            sorted[0].l = loudest - away * COVER_SPREAD;
        }
        Self::new(&sorted[..count], background, COVER_GAP)
    }

    fn new(colors: &[Oklch], background: f32, gap: (f32, f32)) -> Self {
        let away = away_from(background);
        let last = colors.len().saturating_sub(1);
        let colors: [Hsla; STEPS] = std::array::from_fn(|step| {
            let share = step as f32 / (STEPS - 1) as f32;
            let at = share * last as f32;
            let i = (at as usize).min(last.saturating_sub(1));
            let (from, to) = (colors[i], colors[(i + 1).min(last)]);
            let mut color = blend(from, to, at - i as f32);
            let gap = gap.0 + (gap.1 - gap.0) * share;
            color.l = if away < 0. {
                color.l.min(background - gap)
            } else {
                color.l.max(background + gap)
            }
            .clamp(0., 1.);
            to_hsla(color, 1.)
        });
        let light = colors.map(|color| {
            let Rgba { r, g, b, .. } = color.into();
            [r, g, b].map(srgb_to_linear)
        });
        Self {
            colors,
            light,
            away,
        }
    }

    /// The factor on every colour's light while a beat pulses, 0 to 1. The colours move away
    /// from the background, so they stand out more on light themes too.
    pub fn gain(&self, pulse: f32) -> f32 {
        (self.away * PULSE_STOPS * pulse).exp2()
    }

    pub fn at(&self, share: f32, gain: f32) -> Hsla {
        let step = Self::step(share);
        if gain == 1. {
            self.colors[step]
        } else {
            shown(self.light[step], gain)
        }
    }

    pub fn shaded(&self, share: f32, level: f32, gain: f32) -> Hsla {
        exposed(self.light[Self::step(share)], level, gain)
    }

    fn step(share: f32) -> usize {
        (share.clamp(0., 1.) * (STEPS - 1) as f32).round() as usize
    }
}

/// The colour lit by `level`: underexposed at silence, itself at `ITSELF_AT`, and up to
/// `FULL_AT` at the brightest and purest the screen has in its hue. No channel is ever cut off
/// or mixed with white, so a peak does not turn pale. `gain` is the beat's (`Ramp::gain`), as
/// far as the brightest channel has room for it.
pub fn exposed(light: Light, level: f32, gain: f32) -> Hsla {
    let level = (level / FULL_AT).clamp(0., 1.).powf(CURVE);
    let lit = if level <= ITSELF_AT {
        let under = (-UNDER * (1. - level / ITSELF_AT)).exp2();
        light.map(|channel| channel * under)
    } else {
        let share = (level - ITSELF_AT) / (1. - ITSELF_AT);
        let grey = light[0].min(light[1]).min(light[2]);
        let pure = light.map(|channel| channel - grey * VIVID * share);
        let over = brightest(pure).powf(-share);
        pure.map(|channel| (channel * over).min(1.))
    };
    shown(lit, gain.min(1. / brightest(lit)))
}

fn brightest(light: Light) -> f32 {
    light[0].max(light[1]).max(light[2]).max(1e-4)
}

pub fn shown(light: Light, gain: f32) -> Hsla {
    let light = if gain == 1. {
        light
    } else {
        light.map(|channel| (channel * gain).min(1.))
    };
    let [r, g, b] = light.map(linear_to_srgb);
    Hsla::from(Rgba { r, g, b, a: 1. })
}

fn away_from(background: f32) -> f32 {
    if background > 0.5 { -1. } else { 1. }
}

pub fn mixed(from: Hsla, to: Hsla, t: f32) -> Hsla {
    to_hsla(blend(to_oklch(from), to_oklch(to), t), 1.)
}

/// In OKLab, so opposite hues meet over grey instead of running through all the others.
fn blend(from: Oklch, to: Oklch, t: f32) -> Oklch {
    let lab = |color: Oklch| {
        let (sin, cos) = color.h.to_radians().sin_cos();
        (color.c * cos, color.c * sin)
    };
    let ((a0, b0), (a1, b1)) = (lab(from), lab(to));
    let (a, b) = (a0 + (a1 - a0) * t, b0 + (b1 - b0) * t);
    Oklch {
        l: from.l + (to.l - from.l) * t,
        c: a.hypot(b),
        h: b.atan2(a).to_degrees().rem_euclid(360.),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(l: f32, c: f32, h: f32) -> Oklch {
        Oklch { l, c, h }
    }

    #[test]
    fn every_shade_keeps_its_distance_from_the_background() {
        let colors = [
            color(0.1, 0.05, 260.),
            color(0.9, 0.1, 90.),
            color(0.5, 0.15, 30.),
        ];
        for background in [0.05, 0.2, 0.45, 0.6, 0.98] {
            for count in 1..=colors.len() {
                let ramp = Ramp::of_cover(&colors[..count], background);
                for step in 0..=20 {
                    let l = to_oklch(ramp.at(step as f32 / 20., 1.)).l;
                    assert!(
                        (l - background).abs() >= COVER_GAP.0 - 0.02,
                        "{background}: {l}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_cover_scale_climbs_away_from_the_background_even_from_one_colour() {
        for colors in [
            vec![color(0.4, 0.1, 30.)],
            vec![color(0.8, 0.1, 90.), color(0.3, 0.1, 260.)],
        ] {
            let lightness =
                |background, share| to_oklch(Ramp::of_cover(&colors, background).at(share, 1.)).l;
            assert!(lightness(0.15, 1.) > lightness(0.15, 0.) + 0.1);
            assert!(lightness(0.95, 1.) < lightness(0.95, 0.) - 0.1);
        }
    }

    #[test]
    fn a_shaded_colour_gets_brighter_with_the_level_and_keeps_its_hue() {
        for light in [[0.6, 0.05, 0.02], [0.02, 0.1, 0.4], [0.75, 0.6, 0.4]] {
            let at = |level: f32| to_oklch(exposed(light, level, 1.));
            let itself = to_oklch(shown(light, 1.));
            let own_level = FULL_AT * ITSELF_AT.powf(1. / CURVE);
            for step in 0..20 {
                let (low, high) = (at(step as f32 / 20.), at((step + 1) as f32 / 20.));
                assert!(
                    high.l > low.l - 1e-3,
                    "{light:?} at {step}: {low:?} {high:?}"
                );
            }
            let peak = at(1.);
            assert!(at(0.).l < itself.l * 0.6, "{light:?}");
            assert!((at(own_level).l - itself.l).abs() < 1e-2, "{light:?}");
            assert!(
                peak.l > itself.l && peak.c > itself.c,
                "{light:?}: {peak:?}"
            );
            assert!(
                (peak.h - itself.h).abs() < 12.,
                "{light:?}: {peak:?} {itself:?}"
            );
        }
    }

    #[test]
    fn a_pulse_moves_every_colour_a_little_away_from_the_background() {
        let colors = [250., 145., 25.].map(|h| color(0.6, 0.1, h));
        for background in [0.15, 0.95] {
            let ramp = Ramp::new(&colors, background, THEME_GAP);
            assert_eq!(ramp.gain(0.), 1.);
            let gain = ramp.gain(1.);
            for share in [0., 0.3, 0.5, 1.] {
                let mut pairs = vec![(ramp.at(share, 1.), ramp.at(share, gain))];
                for level in [0., 0.25, 0.4, 0.5] {
                    let shaded = |gain| ramp.shaded(share, level, gain);
                    pairs.push((shaded(1.), shaded(gain)));
                }
                for (rest, lit) in pairs {
                    let (rest, lit) = (to_oklch(rest), to_oklch(lit));
                    let away = (lit.l - rest.l) * ramp.away;
                    assert!(
                        (rest.l * 0.08..=0.13).contains(&away),
                        "{background}: {rest:?} {lit:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_pulse_never_turns_an_exposed_colour_pale_or_to_another_hue() {
        for light in [[0.6, 0.05, 0.02], [0.02, 0.1, 0.4], [0.75, 0.6, 0.4]] {
            for step in 0..=20 {
                let at = |gain| to_oklch(exposed(light, step as f32 / 20., gain));
                let (rest, lit) = (at(1.), at(PULSE_STOPS.exp2()));
                assert!(lit.l > rest.l - 1e-3, "{light:?}: {rest:?} {lit:?}");
                assert!(lit.c > rest.c - 1e-3, "{light:?}: {rest:?} {lit:?}");
                assert!((lit.h - rest.h).abs() < 0.5, "{light:?}: {rest:?} {lit:?}");
            }
        }
    }

    #[test]
    fn theme_colours_keep_their_order() {
        let hues = [250., 200., 145., 90., 25.];
        let colors = hues.map(|h| color(0.7, 0.08, h));
        let ramp = Ramp::new(&colors, 0.2, THEME_GAP);
        assert!((to_oklch(ramp.at(0., 1.)).h - 250.).abs() < 2.);
        assert!((to_oklch(ramp.at(1., 1.)).h - 25.).abs() < 2.);
    }
}
