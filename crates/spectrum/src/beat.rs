//! A pulse on kick and bass hits: sudden rises between 40 and 150 Hz, not loudness.

use std::collections::VecDeque;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// The kick and bass band, in Hz.
const BAND: (f64, f64) = (40.0, 150.0);
const STEPS_PER_SECOND: u32 = 200;
/// The level is measured over this many steps (25 ms): about two periods of the band's energy
/// at its low end, so a steady note reads steady.
const LEVEL_STEPS: usize = 5;
/// A level is compared with the highest one from before its own steps up to this many steps
/// back (75 ms), so two notes beating against each other are not a row of rises.
const HISTORY_STEPS: usize = 16;
/// How far back the recent rises count, in seconds.
const MEMORY_SECONDS: f32 = 1.5;
/// A hit reaches this level (-50 dB against a full-scale sine)...
const FLOOR: f32 = 0.003;
/// ...is this many times louder than what was there (3.5 dB)...
const JUMP: f32 = 1.5;
/// ...rises by this share of the largest recent rise...
const SHARE: f32 = 0.35;
/// ...by this share of the highest recent level, so a slow swell from silence is no hit...
const LEVEL_SHARE: f32 = 0.4;
/// ...and by this many times the average rise, nor is the restlessness of noise.
const OUTLIER: f32 = 6.0;
/// Steps after a hit in which there is no other (100 ms).
const HIT_STEPS: u32 = 20;
/// Steps after a hit in which its strength still grows (40 ms).
const GROWTH_STEPS: u32 = 8;
/// Steps without hits when the signal begins in the middle of a sound (100 ms).
const WARM_UP_STEPS: u32 = 20;
/// A hit starts where the level had made this share of its rise so far...
const FOOT: f32 = 0.1;
/// ...less what the band filter and the level's own steps take to show that, in seconds.
const FOOT_SECONDS: f64 = 0.006;

/// The least time between the starts of two pulses. A safety limit, not a tuning value: at
/// most three flashes in any second (WCAG 2.3.1).
const MIN_GAP_SECONDS: f32 = 0.35;
/// A hit too early for `MIN_GAP_SECONDS` is shown late by at most this much, else skipped.
const HOLD_SECONDS: f32 = 0.03;
const RISE_SECONDS: f32 = 0.02;
/// The pulse falls to a tenth in 250 ms.
const DECAY_SECONDS: f32 = 0.11;
const GONE: f32 = 0.004;

/// The window that is being heard, as the signal tap returned it.
#[derive(Debug, Clone, Copy)]
pub struct Heard<'a> {
    pub samples: &'a [f32],
    pub rate: u32,
    /// How many of the last samples are still to be heard.
    pub ahead: usize,
    /// The position of the window's end in the stream.
    pub end: u64,
    /// The position from which the stream is unbroken up to `end`.
    pub from: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hit {
    at: u64,
    /// 0 to 1, against the strongest recent one.
    strength: f32,
}

/// Turns the windows of the frame loop into a pulse from 0 to 1.
#[derive(Debug, Default)]
pub struct Beat {
    detector: Detector,
    coming: VecDeque<Hit>,
    shown: Option<Shown>,
    pulse: f32,
    /// Seconds since a pulse was first shown; kept through `reset`.
    since: Option<f32>,
}

#[derive(Debug, Clone, Copy)]
struct Shown {
    hit: Hit,
    age: f32,
    /// What was left of the pulse before.
    rest: f32,
}

impl Shown {
    fn pulse(&self) -> f32 {
        let rise = (self.age / RISE_SECONDS).min(1.0);
        let fall = (-(self.age - RISE_SECONDS).max(0.0) / DECAY_SECONDS).exp();
        let rest = self.rest * (-self.age / DECAY_SECONDS).exp();
        (self.hit.strength * rise * fall).max(rest)
    }
}

impl Beat {
    /// Forgets the sound and ends the pulse. The least gap to the last one still holds.
    pub fn reset(&mut self) {
        self.detector = Detector::default();
        self.coming.clear();
        self.shown = None;
        self.pulse = 0.0;
    }

    /// 0 to 1.
    pub fn pulse(&self) -> f32 {
        self.pulse
    }

    /// Whether the pulse is over; without sound it stays so.
    pub fn is_settled(&self) -> bool {
        self.shown.is_none()
    }

    /// Advances the pulse by `dt` seconds and takes in what is new in the window. Without one
    /// the pulse only fades.
    pub fn update(&mut self, heard: Option<Heard>, dt: f32) {
        let dt = dt.max(0.0);
        self.since = self.since.map(|since| since + dt);
        if let Some(shown) = &mut self.shown {
            shown.age += dt;
        }
        if let Some(heard) = heard.filter(|heard| heard.rate > 0) {
            if self.detector.is_broken(&heard) {
                self.reset();
            }
            self.detector.listen(&heard, &mut self.coming);
            self.show(&heard);
        }
        self.pulse = self.shown.map_or(0.0, |shown| shown.pulse());
        if self.pulse < GONE && self.shown.is_some_and(|shown| shown.age > RISE_SECONDS) {
            self.shown = None;
            self.pulse = 0.0;
        }
    }

    /// Starts the pulse of a hit that is being heard now.
    fn show(&mut self, heard: &Heard) {
        let now = heard.end.saturating_sub(heard.ahead as u64);
        while let Some(&hit) = self.coming.front()
            && hit.at <= now
        {
            // How late the hit is, and how late it is once the gap is over.
            let late = ((now - hit.at) as f64 / f64::from(heard.rate)) as f32;
            let open = self.since.map_or(f32::MAX, |since| since - MIN_GAP_SECONDS);
            if open < 0.0 && late - open <= HOLD_SECONDS {
                return;
            }
            self.coming.pop_front();
            if open < 0.0 {
                continue;
            }
            self.shown = Some(Shown {
                hit,
                age: late.min(open),
                rest: self.shown.map_or(0.0, |shown| shown.pulse()),
            });
            self.since = Some(0.0);
        }
        // Without look-ahead a hit is shown while it still grows.
        if let (Some(shown), Some(hit)) = (&mut self.shown, self.detector.last)
            && shown.hit.at == hit.at
        {
            shown.hit = hit;
        }
    }
}

#[derive(Debug, Default)]
struct Detector {
    rate: u32,
    from: u64,
    /// The position up to which the stream has been heard.
    next: u64,
    band: [Biquad; 3],
    step: Step,
    /// Energies and levels of the last steps, the newest first.
    energies: [f64; LEVEL_STEPS],
    levels: [f32; HISTORY_STEPS],
    /// Steps since the signal began, and whether it was quiet since: only then is what it
    /// begins with a rise.
    steps: u32,
    ready: bool,
    /// Steps since the last hit.
    since: u32,
    armed: bool,
    last: Option<Hit>,
    /// The largest rise and the highest level of late.
    loudest: f32,
    highest: f32,
    sum: f32,
    weight: f32,
}

#[derive(Debug, Default)]
struct Step {
    energy: f64,
    samples: u32,
}

impl Detector {
    /// Whether the window does not continue what was heard before.
    fn is_broken(&self, heard: &Heard) -> bool {
        self.rate != heard.rate || self.from != heard.from
    }

    /// Hears the samples of the window that no window before had, and adds the hits in them.
    fn listen(&mut self, heard: &Heard, hits: &mut VecDeque<Hit>) {
        let start = heard
            .end
            .saturating_sub(heard.samples.len() as u64)
            .max(heard.from);
        if self.is_broken(heard) || start > self.next {
            self.begin(heard, start);
        }
        let Some(new) = heard.end.checked_sub(self.next) else {
            return;
        };
        let length = self.rate.div_ceil(STEPS_PER_SECOND);
        for &sample in &heard.samples[heard.samples.len() - new as usize..] {
            let mut x = f64::from(sample);
            for section in &mut self.band {
                x = section.run(x);
            }
            self.next += 1;
            self.step.energy += x * x;
            self.step.samples += 1;
            if self.step.samples == length {
                let energy = std::mem::take(&mut self.step).energy / f64::from(length);
                self.end_step(energy, hits);
            }
        }
    }

    /// Starts over at `start`. After a frame so late that samples were missed the recent rises
    /// still count.
    fn begin(&mut self, heard: &Heard, start: u64) {
        let old = if self.is_broken(heard) {
            Self::default()
        } else {
            std::mem::take(self)
        };
        let rate = f64::from(heard.rate);
        *self = Self {
            rate: heard.rate,
            from: heard.from,
            next: start,
            band: [
                Biquad::high_pass(rate, BAND.0, FRAC_1_SQRT_2),
                Biquad::low_pass(rate, BAND.1, 0.541),
                Biquad::low_pass(rate, BAND.1, 1.307),
            ],
            since: HIT_STEPS,
            armed: true,
            loudest: old.loudest,
            highest: old.highest,
            sum: old.sum,
            weight: old.weight,
            ..Self::default()
        };
    }

    fn end_step(&mut self, energy: f64, hits: &mut VecDeque<Hit>) {
        self.band.iter_mut().for_each(Biquad::settle);
        self.energies.rotate_right(1);
        self.energies[0] = energy;
        let mean = self.energies.iter().sum::<f64>() / LEVEL_STEPS as f64;
        let level = (2.0 * mean).sqrt() as f32;
        self.levels.rotate_right(1);
        self.levels[0] = level;
        self.steps = self.steps.saturating_add(1);
        self.since = self.since.saturating_add(1);
        self.ready |=
            self.steps >= WARM_UP_STEPS || (self.steps >= LEVEL_STEPS as u32 && level < FLOOR);
        if !self.ready {
            return;
        }
        let before = self.levels[LEVEL_STEPS..]
            .iter()
            .copied()
            .fold(0.0, f32::max);
        let rise = (level - before).max(0.0);
        let average = self.sum / self.weight.max(1.0);
        let least = (SHARE * self.loudest)
            .max(LEVEL_SHARE * self.highest)
            .max(OUTLIER * average);
        self.highest = self.highest.max(level);
        self.loudest = self.loudest.max(rise);
        let strength = if rise > 0.0 { rise / self.loudest } else { 0.0 };
        if self.armed
            && self.since >= HIT_STEPS
            && level >= FLOOR
            && level >= JUMP * before
            && rise >= least
        {
            let foot = before + FOOT * rise;
            let steps = self.levels.iter().take_while(|&&level| level > foot);
            let since = steps.count() as f64 / f64::from(STEPS_PER_SECOND) + FOOT_SECONDS;
            let since = (since * f64::from(self.rate)) as u64;
            let at = self.next.saturating_sub(since).max(self.from);
            let hit = Hit { at, strength };
            self.last = Some(hit);
            hits.push_back(hit);
            self.armed = false;
            self.since = 0;
        } else if self.since <= GROWTH_STEPS
            && let Some(last) = &mut self.last
            && strength > last.strength
        {
            last.strength = strength;
            if let Some(hit) = hits.back_mut().filter(|hit| hit.at == last.at) {
                hit.strength = strength;
            }
        }
        self.armed |= rise <= 0.5 * least;
        let keep = (-1.0 / (MEMORY_SECONDS * STEPS_PER_SECOND as f32)).exp();
        self.loudest *= keep;
        self.highest *= keep;
        self.sum = self.sum * keep + rise;
        self.weight = self.weight * keep + 1.0;
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    state: [f64; 2],
}

impl Biquad {
    fn low_pass(rate: f64, hz: f64, q: f64) -> Self {
        Self::new(rate, hz, q, |cos| [(1.0 - cos) / 2.0, 1.0 - cos])
    }

    fn high_pass(rate: f64, hz: f64, q: f64) -> Self {
        Self::new(rate, hz, q, |cos| [(1.0 + cos) / 2.0, -1.0 - cos])
    }

    fn new(rate: f64, hz: f64, q: f64, ends: impl Fn(f64) -> [f64; 2]) -> Self {
        let (sin, cos) = (TAU * hz / rate).sin_cos();
        let alpha = sin / (2.0 * q);
        let [outer, middle] = ends(cos).map(|b| b / (1.0 + alpha));
        Self {
            b: [outer, middle, outer],
            a: [-2.0 * cos, 1.0 - alpha].map(|a| a / (1.0 + alpha)),
            state: [0.0; 2],
        }
    }

    /// Ends a decay into silence before it reaches the numbers a processor is slow with.
    fn settle(&mut self) {
        for state in &mut self.state {
            if state.abs() < 1e-30 {
                *state = 0.0;
            }
        }
    }

    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.state[0];
        self.state[0] = self.b[1] * x - self.a[0] * y + self.state[1];
        self.state[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::timing::{self, Sound};
    use crate::window_len;

    /// The pulses of a sound: when each was first shown and how high it went.
    fn pulses(sound: &Sound, frames: &[f64], ahead: f64) -> Vec<(f64, f32)> {
        let mut pulses: Vec<(f64, f32)> = Vec::new();
        timing::feel(sound, frames, ahead, |now, beat| {
            if beat.since == Some(0.0) {
                pulses.push((now, 0.0));
            }
            if let Some((_, top)) = pulses.last_mut() {
                *top = top.max(beat.pulse());
            }
        });
        pulses
    }

    /// The look-ahead the view asks for.
    fn centered(rate: u32) -> f64 {
        window_len(rate) as f64 / 2.0 / f64::from(rate)
    }

    /// 60 fps with every frame up to 12 ms late and each 25th one 120 ms late.
    fn uneven(sound: &Sound) -> Vec<f64> {
        let mut late = 0;
        let mut frames = timing::frames(sound, 60.0);
        for (i, frame) in frames.iter_mut().enumerate() {
            late = (late * 5 + 7) % 13;
            *frame += f64::from(late) / 1e3 + if i % 25 == 24 { 0.12 } else { 0.0 };
        }
        frames.sort_by(f64::total_cmp);
        frames
    }

    /// Each hit has its own pulse, first shown between `from` and `to` seconds after it.
    #[track_caller]
    fn assert_each_hit(sound: &Sound, pulses: &[(f64, f32)], from: f64, to: f64) {
        assert_eq!(pulses.len(), sound.hits.len(), "{pulses:?}");
        for (hit, (at, _)) in sound.hits.iter().zip(pulses) {
            let delay = at - hit;
            assert!((from..=to).contains(&delay), "{hit}: {delay} s");
        }
    }

    const EARLY: f64 = -0.004;

    #[rstest]
    fn every_kick_pulses_once_when_it_is_heard(
        #[values(30.0, 60.0, 120.0)] fps: f64,
        #[values(44_100, 48_000, 96_000, 192_000)] rate: u32,
    ) {
        let kick = timing::kick(rate);
        let shown = pulses(&kick, &timing::frames(&kick, fps), centered(rate));
        assert_each_hit(&kick, &shown, EARLY, 1.0 / fps + 1e-9);
        assert!(shown.iter().all(|&(_, top)| top > 0.6), "{shown:?}");
    }

    #[rstest]
    fn without_look_ahead_a_kick_pulses_as_soon_as_it_is_noticed(
        #[values(30.0, 60.0, 120.0)] fps: f64,
        #[values(44_100, 192_000)] rate: u32,
    ) {
        let kick = timing::kick(rate);
        let shown = pulses(&kick, &timing::frames(&kick, fps), 0.0);
        assert_each_hit(&kick, &shown, 0.0, 0.02 + 1.0 / fps);
    }

    #[rstest]
    fn uneven_frames_miss_and_repeat_nothing(#[values(true, false)] look_ahead: bool) {
        let kick = timing::kick(48_000);
        let ahead = if look_ahead { centered(48_000) } else { 0.0 };
        let shown = pulses(&kick, &uneven(&kick), ahead);
        assert_each_hit(&kick, &shown, EARLY, 0.16);
    }

    #[test]
    fn the_pulse_has_one_shape_at_any_frame_rate() {
        let kick = timing::kick(48_000);
        let curve = |fps: f64| {
            let mut curve = Vec::new();
            let frames = timing::frames(&kick, fps);
            timing::feel(&kick, &frames, centered(48_000), |_, beat| {
                curve.push(beat.pulse());
            });
            curve
        };
        let (slow, fast) = (curve(30.0), curve(120.0));
        for (i, pulse) in slow.iter().enumerate() {
            assert!((pulse - fast[i * 4]).abs() < 0.02, "frame {i}");
        }
        assert!(slow.iter().all(|pulse| (0.0..=1.0).contains(pulse)));
    }

    #[test]
    fn a_pulse_rises_at_once_and_is_nearly_gone_after_250_ms() {
        let kick = timing::kick(48_000);
        let hit = kick.hits[0];
        timing::feel(
            &kick,
            &timing::frames(&kick, 1_000.0),
            centered(48_000),
            |now, beat| {
                let after = now - hit;
                if (0.02..0.03).contains(&after) {
                    assert!(beat.pulse() > 0.85, "{after}: {}", beat.pulse());
                } else if (0.27..0.45).contains(&after) {
                    assert!(beat.pulse() < 0.12, "{after}: {}", beat.pulse());
                }
            },
        );
    }

    #[rstest]
    fn quiet_kicks_pulse_like_loud_ones(#[values(44_100, 96_000)] rate: u32) {
        let mut kick = timing::kick(rate);
        let loud = pulses(&kick, &timing::frames(&kick, 60.0), centered(rate));
        for sample in &mut kick.samples {
            *sample *= 0.1;
        }
        let quiet = pulses(&kick, &timing::frames(&kick, 60.0), centered(rate));
        assert_each_hit(&kick, &quiet, EARLY, 1.0 / 60.0 + 1e-9);
        for ((_, loud), (_, quiet)) in loud.iter().zip(&quiet) {
            assert!((loud - quiet).abs() < 0.05, "{loud} vs {quiet}");
        }
    }

    fn noise(rate: u32, amplitude: f32) -> Sound {
        let mut sound = timing::kick(rate);
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        for sample in &mut sound.samples {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            *sample = amplitude * (seed as f64 / u64::MAX as f64 * 2.0 - 1.0) as f32;
        }
        sound
    }

    #[rstest]
    #[case::silence(noise(48_000, 0.0))]
    #[case::low_noise(noise(48_000, 0.01))]
    #[case::hats(timing::hats(48_000))]
    #[case::metronome(timing::metronome(48_000))]
    fn sounds_without_a_bass_hit_do_not_pulse(#[case] sound: Sound) {
        for ahead in [0.0, centered(48_000)] {
            let shown = pulses(&sound, &timing::frames(&sound, 60.0), ahead);
            assert_eq!(shown, [], "{}", sound.name);
        }
    }

    #[rstest]
    #[case::one(timing::held_bass(44_100), 0.5)]
    #[case::two(timing::bass_pair(44_100, 55.0, 65.41), 0.0)]
    fn a_held_note_pulses_at_most_when_it_starts(#[case] sound: Sound, #[case] start: f64) {
        for ahead in [0.0, centered(44_100)] {
            let shown = pulses(&sound, &timing::frames(&sound, 60.0), ahead);
            assert!(shown.len() <= 1, "{shown:?}");
            assert!(shown.iter().all(|&(at, _)| at < start + 0.04), "{shown:?}");
        }
    }

    #[test]
    fn a_kick_shows_over_a_quieter_held_note() {
        let mut kick = timing::kick(48_000);
        for (n, sample) in kick.samples.iter_mut().enumerate() {
            *sample += 0.06 * (TAU * 49.0 * n as f64 / 48_000.0).sin() as f32;
        }
        let shown = pulses(&kick, &timing::frames(&kick, 60.0), centered(48_000));
        assert_each_hit(&kick, &shown, EARLY, 0.034);
    }

    /// The limit is between frames, whatever the hits do.
    #[rstest]
    fn pulses_are_never_closer_than_the_safe_gap(
        #[values(0.1, 0.15, 0.2, 0.3, 0.34, 0.345, 0.352)] period: f64,
        #[values(30.0, 60.0, 120.0)] fps: f64,
        #[values(true, false)] look_ahead: bool,
    ) {
        let kicks = timing::kicks(48_000, period);
        let ahead = if look_ahead { centered(48_000) } else { 0.0 };
        for frames in [timing::frames(&kicks, fps), uneven(&kicks)] {
            let shown = pulses(&kicks, &frames, ahead);
            assert!(!shown.is_empty());
            for pair in shown.windows(2) {
                let gap = pair[1].0 - pair[0].0;
                assert!(gap >= f64::from(MIN_GAP_SECONDS) - 1e-4, "{gap}: {shown:?}");
            }
        }
    }

    /// The window of `sound` that ends at `end`, in a stream unbroken since `from`.
    fn window(sound: &Sound, end: usize, from: u64) -> Heard<'_> {
        Heard {
            samples: &sound.samples[end - window_len(sound.rate)..end],
            rate: sound.rate,
            ahead: 0,
            end: end as u64,
            from,
        }
    }

    #[test]
    fn a_signal_joined_in_the_middle_or_after_a_stall_starts_no_pulse() {
        let bass = timing::held_bass(48_000);
        let mut beat = Beat::default();
        let mut end = 96_000;
        let from = end as u64 - 300;
        for frame in 0..120 {
            end += if frame == 60 { 24_000 } else { 800 };
            beat.update(Some(window(&bass, end, from)), 1.0 / 60.0);
            assert!(beat.is_settled(), "frame {frame}");
        }
    }

    #[test]
    fn a_seek_ends_the_pulse_and_keeps_the_gap() {
        let kick = timing::kick(48_000);
        let hit = 24_000;
        let mut beat = Beat::default();
        for end in (hit - 9_600..=hit + 2_400).step_by(800) {
            beat.update(Some(window(&kick, end, 0)), 1.0 / 60.0);
        }
        assert!(beat.pulse() > 0.3);
        let from = 1_000_000;
        beat.update(
            Some(Heard {
                from,
                end: from + 100,
                ..window(&kick, 9_600, 0)
            }),
            1.0 / 60.0,
        );
        assert_eq!(beat.pulse(), 0.0);
        assert!(beat.is_settled());
        assert!(beat.since.is_some_and(|since| since < 0.1));
        beat.reset();
        assert!(beat.since.is_some());
    }

    #[test]
    fn a_new_sample_rate_starts_over() {
        let (slow, fast) = (timing::held_bass(48_000), timing::held_bass(96_000));
        let mut beat = Beat::default();
        for i in 0..60 {
            beat.update(Some(window(&slow, 96_000 + i * 800, 0)), 1.0 / 60.0);
        }
        for i in 0..60 {
            beat.update(Some(window(&fast, 192_000 + i * 1_600, 0)), 1.0 / 60.0);
            assert!(beat.is_settled(), "frame {i}");
        }
    }

    #[test]
    fn without_sound_a_pulse_fades_out_and_settles() {
        let kick = timing::kick(48_000);
        let mut beat = Beat::default();
        for end in (14_400..=26_400).step_by(800) {
            beat.update(Some(window(&kick, end, 0)), 1.0 / 60.0);
        }
        let mut last = beat.pulse();
        assert!(last > 0.3 && !beat.is_settled());
        let mut seconds = 0.0;
        while !beat.is_settled() {
            beat.update(None, 1.0 / 60.0);
            assert!(beat.pulse() <= last);
            last = beat.pulse();
            seconds += 1.0 / 60.0;
        }
        assert_eq!(beat.pulse(), 0.0);
        assert!(seconds < 0.75, "{seconds} s");
    }
}
