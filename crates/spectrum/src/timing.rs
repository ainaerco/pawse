use super::{Analyzer, Beat, Heard, SILENCE_DB, Settings, window_len};

const TAU: f64 = 2.0 * std::f64::consts::PI;
const AMPLITUDE: f64 = 0.25;

/// A generated sound with the times its hits start.
pub struct Sound {
    pub name: &'static str,
    pub rate: u32,
    pub samples: Vec<f32>,
    pub hits: Vec<f64>,
}

impl Sound {
    fn new(name: &'static str, rate: u32, seconds: f64, hits: Vec<f64>) -> Self {
        Self {
            name,
            rate,
            samples: vec![0.0; (seconds * f64::from(rate)) as usize],
            hits,
        }
    }

    fn add(&mut self, voice: impl Fn(f64) -> f64) {
        let rate = f64::from(self.rate);
        for &hit in &self.hits {
            let first = (hit * rate).round() as usize;
            for (n, slot) in self.samples.iter_mut().skip(first).enumerate() {
                *slot += (AMPLITUDE * voice(n as f64 / rate)) as f32;
            }
        }
    }
}

fn every(period: f64, count: usize) -> Vec<f64> {
    (0..count).map(|i| 0.5 + period * i as f64).collect()
}

/// A 1 kHz tone that starts abruptly and stays.
pub fn tone_start(rate: u32) -> Sound {
    let mut sound = Sound::new("tone start", rate, 1.5, vec![0.5]);
    sound.add(|t| (TAU * 1_000.0 * t).sin());
    sound
}

/// A metronome: 10 ms ticks at 2 kHz, two a second.
pub fn metronome(rate: u32) -> Sound {
    let mut sound = Sound::new("metronome", rate, 5.0, every(0.5, 8));
    sound.add(|t| {
        if t < 0.01 {
            (TAU * 2_000.0 * t).sin() * (TAU * 50.0 * t).sin()
        } else {
            0.0
        }
    });
    sound
}

/// Hi-hats: noise bursts above about 6 kHz, sixteenths at 120 BPM.
pub fn hats(rate: u32) -> Sound {
    let mut sound = Sound::new("hi-hats", rate, 5.0, every(0.125, 32));
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut noise = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        2.0 * ((seed >> 11) as f64 / (1u64 << 53) as f64) - 1.0
    };
    let keep = (-TAU * 6_000.0 / f64::from(rate)).exp();
    let (mut low, mut lower) = (0.0, 0.0);
    let burst: Vec<f64> = (0..rate as usize / 10)
        .map(|_| {
            let x = noise();
            low = keep * low + (1.0 - keep) * x;
            let high = x - low;
            lower = keep * lower + (1.0 - keep) * high;
            high - lower
        })
        .collect();
    sound.add(|t| {
        let n = (t * f64::from(rate)).round() as usize;
        burst.get(n).map_or(0.0, |x| x * (-t / 0.012).exp())
    });
    sound
}

/// A kick drum: a 55 Hz body, two a second.
pub fn kick(rate: u32) -> Sound {
    kicks(rate, 0.5)
}

/// The same kick drum every `period` seconds.
pub fn kicks(rate: u32, period: f64) -> Sound {
    let count = (4.0 / period).round() as usize;
    let mut sound = Sound::new("kick", rate, 5.0, every(period, count));
    sound.add(|t| (TAU * 55.0 * t).sin() * (-t / 0.09).exp());
    sound
}

/// A bass note that starts and stays.
pub fn held_bass(rate: u32) -> Sound {
    let mut sound = Sound::new("held bass", rate, 5.0, vec![0.5]);
    sound.add(|t| (TAU * 49.0 * t).sin());
    sound
}

/// Two bass notes held together.
pub fn bass_pair(rate: u32, low: f64, high: f64) -> Sound {
    let mut sound = Sound::new("bass notes", rate, 2.0, vec![0.0]);
    sound.add(|t| (TAU * low * t).sin() + (TAU * high * t).sin());
    sound
}

/// Plays `sound` through an analyzer the way the view does and returns the levels of every
/// frame. `ahead` is how many seconds past the moment being heard the window may read.
pub fn play(sound: &Sound, settings: Settings, points: usize, fps: f32, ahead: f64) -> Played {
    let mut analyzer = Analyzer::new();
    analyzer.set_points(points);
    analyzer.set_settings(settings);
    let rate = f64::from(sound.rate);
    let len = window_len(sound.rate) as i64;
    let ahead = (ahead * rate).round() as i64;
    let frames = (sound.samples.len() as f64 / rate * f64::from(fps)) as usize;
    let mut levels = Vec::with_capacity(frames);
    for frame in 0..frames {
        let end = (frame as f64 / f64::from(fps) * rate).round() as i64 + ahead;
        for (i, slot) in analyzer.signal_tail_mut(sound.rate).iter_mut().enumerate() {
            *slot = usize::try_from(end - len + i as i64)
                .ok()
                .and_then(|n| sound.samples.get(n))
                .copied()
                .unwrap_or(0.0);
        }
        analyzer.update(Some(sound.rate), ahead as usize, 1.0 / fps);
        levels.push(analyzer.levels().to_vec());
    }
    Played {
        fps: f64::from(fps),
        frequencies: analyzer.frequencies().to_vec(),
        levels,
    }
}

/// Plays `sound` through a `Beat` with a frame at each of the times in `frames`, in seconds,
/// and shows it to `seen` after every one. `ahead` is as for `play`.
pub fn feel(sound: &Sound, frames: &[f64], ahead: f64, mut seen: impl FnMut(f64, &Beat)) {
    let mut beat = Beat::default();
    let rate = f64::from(sound.rate);
    let mut window = vec![0.0; window_len(sound.rate)];
    let mut last = 0.0;
    for &now in frames {
        let heard = (now * rate).round() as usize;
        let end = (heard + (ahead * rate).round() as usize).min(sound.samples.len());
        for (back, slot) in window.iter_mut().rev().enumerate() {
            *slot = end.checked_sub(back + 1).map_or(0.0, |n| sound.samples[n]);
        }
        let heard = Heard {
            samples: &window,
            rate: sound.rate,
            ahead: end.saturating_sub(heard),
            end: end as u64,
            from: 0,
        };
        beat.update(Some(heard), (now - last) as f32);
        last = now;
        seen(now, &beat);
    }
}

/// Frame times for the length of `sound`.
pub fn frames(sound: &Sound, fps: f64) -> Vec<f64> {
    let seconds = sound.samples.len() as f64 / f64::from(sound.rate);
    (0..(seconds * fps) as usize)
        .map(|frame| frame as f64 / fps)
        .collect()
}

pub struct Played {
    fps: f64,
    frequencies: Vec<f32>,
    levels: Vec<Vec<f32>>,
}

/// How a run of hits looked at one frequency, averaged over the hits.
#[derive(Debug, Clone, Copy)]
pub struct Hits {
    /// From the hit to the highest level, in ms; negative is before the hit.
    pub peak_ms: f64,
    /// From the hit to 6 dB below that level; `None` when some hit never drops that far.
    pub rise_ms: Option<f64>,
    /// How far the level falls before the next hit, in dB.
    pub gap_db: f64,
}

impl Played {
    fn index(&self, hz: f32) -> usize {
        self.frequencies
            .partition_point(|&f| f < hz)
            .min(self.frequencies.len() - 1)
    }

    /// Levels at `hz`, one per frame.
    pub fn at(&self, hz: f32) -> Vec<f32> {
        let i = self.index(hz);
        self.levels.iter().map(|levels| levels[i]).collect()
    }

    /// The first and last hits are left out: they have no neighbour on one side.
    pub fn hits(&self, hits: &[f64], hz: f32) -> Hits {
        let line = self.at(hz);
        let frame = |seconds: f64| ((seconds * self.fps).round() as usize).min(line.len() - 1);
        let (mut peak_ms, mut rise_ms, mut gap_db) = (0.0, Some(0.0), 0.0);
        let mut count = 0.0;
        for near in hits.windows(3) {
            let hit = near[1];
            let half = (near[2] - hit) / 2.0;
            let from = frame(hit - half);
            let to = frame(near[2]);
            let peak = (from..to).fold(from, |best, i| if line[i] > line[best] { i } else { best });
            let start = (from..peak)
                .rev()
                .find(|&i| line[i] < line[peak] - 6.0)
                .map(|i| ((i + 1) as f64 / self.fps - hit) * 1e3);
            let next = frame(near[2] + half).max(peak + 1);
            let lowest = line[peak..next].iter().copied().fold(f32::MAX, f32::min);
            peak_ms += (peak as f64 / self.fps - hit) * 1e3;
            rise_ms = rise_ms.zip(start).map(|(sum, ms)| sum + ms);
            gap_db += f64::from(line[peak] - lowest);
            count += 1.0;
        }
        Hits {
            peak_ms: peak_ms / count,
            rise_ms: rise_ms.map(|sum| sum / count),
            gap_db: gap_db / count,
        }
    }

    /// From `hit` to the first frame within `below` dB of the final level, in ms.
    pub fn reach_ms(&self, hit: f64, hz: f32, below: f32) -> f64 {
        let line = self.at(hz);
        let last = line.last().copied().unwrap_or(SILENCE_DB);
        let i = line.iter().position(|&l| l >= last - below).unwrap_or(0);
        (i as f64 / self.fps - hit) * 1e3
    }

    /// How deep the curve dips between two held notes, in dB: 0 means they look like one.
    pub fn dip_db(&self, low: f32, high: f32) -> f32 {
        let Some(line) = self.levels.last() else {
            return 0.0;
        };
        let (a, b) = (self.index(low), self.index(high));
        let valley = line[a..=b].iter().copied().fold(f32::MAX, f32::min);
        line[a].min(line[b]) - valley
    }
}
