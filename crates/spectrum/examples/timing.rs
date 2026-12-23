//! Prints how fast and how sharply the analyzer follows generated sounds, and with a path
//! writes the same sounds to a WAV file for a check by eye and ear:
//! `cargo run --release -p spectrum --example timing -- target/spectrum-timing.wav`

#[path = "../src/timing.rs"]
mod timing;

use std::io::Write;

use spectrum::{Analyzer, Beat, Heard, SILENCE_DB, Settings, window_len};
use timing::{
    Sound, bass_pair, feel, frames, hats, held_bass, kick, kicks, metronome, play, tone_start,
};

const RATE: u32 = 44_100;
const FPS: f32 = 240.0;
const POINTS: usize = 400;
const NOTES: [(&str, f64, f64); 3] = [
    ("A1 + C2", 55.0, 65.41),
    ("A1 + E2", 55.0, 82.41),
    ("A1 + A2", 55.0, 110.0),
];

fn main() -> std::io::Result<()> {
    let centered = window_len(RATE) as f64 / 2.0 / f64::from(RATE);
    let styles = [
        ("Analyzer, 1/12 oct", 1.0 / 12.0, 0.16),
        ("Silhouette, 1/3 oct", 1.0 / 3.0, 0.3),
    ];
    for (style, smoothing_octaves, release_seconds) in styles {
        let settings = Settings {
            smoothing_octaves,
            release_seconds,
            ..Settings::default()
        };
        for (reading, ahead) in [("nothing queued ahead", 0.0), ("as in the app", centered)] {
            println!("\n{style}, {reading}");
            let tone = tone_start(RATE);
            let played = play(&tone, settings, POINTS, FPS, ahead);
            println!(
                "  {:<11} within 6 dB after {:>4.0} ms",
                tone.name,
                played.reach_ms(tone.hits[0], 1_000.0, 6.0)
            );
            for (sound, hz) in [
                (metronome(RATE), 2_000.0),
                (hats(RATE), 10_000.0),
                (kick(RATE), 55.0),
            ] {
                let hits = play(&sound, settings, POINTS, FPS, ahead).hits(&sound.hits, hz);
                let rise = hits
                    .rise_ms
                    .map_or("   — ms".to_string(), |ms| format!("{ms:>4.0} ms"));
                println!(
                    "  {:<11} rises {rise}, peaks {:>4.0} ms, gap {:>5.1} dB",
                    sound.name, hits.peak_ms, hits.gap_db
                );
            }
        }
        println!();
        for (name, low, high) in NOTES {
            let dip = play(&bass_pair(RATE, low, high), settings, POINTS, 60.0, 0.0)
                .dip_db(low as f32, high as f32);
            println!("  {name:<11} dip between the notes {dip:>5.1} dB");
        }
    }
    println!("\nBeat response, {FPS} fps");
    for (reading, ahead) in [("nothing queued ahead", 0.0), ("as in the app", centered)] {
        println!("  {reading}");
        for sound in [kick(RATE), kicks(RATE, 0.2), held_bass(RATE), hats(RATE)] {
            let starts = starts(&sound, ahead);
            let first = starts.first().map_or("no pulse".to_string(), |at| {
                format!("the first {:>3.0} ms after it", (at - sound.hits[0]) * 1e3)
            });
            println!(
                "    {:<11} {:>2} hits, {:>2} pulses, {first}",
                sound.name,
                sound.hits.len(),
                starts.len()
            );
        }
    }
    if let Some(path) = std::env::args().nth(1) {
        let [_, (_, low, high), _] = NOTES;
        let sounds = [
            metronome(RATE),
            hats(RATE),
            kick(RATE),
            tone_start(RATE),
            bass_pair(RATE, low, high),
        ];
        write_wav(&path, &sounds)?;
        println!("\nwrote {path}");
    }
    Ok(())
}

/// The frames in which a pulse becomes visible.
fn starts(sound: &Sound, ahead: f64) -> Vec<f64> {
    let (mut starts, mut last, mut rising) = (Vec::new(), 0.0, false);
    feel(sound, &frames(sound, f64::from(FPS)), ahead, |now, beat| {
        let pulse = beat.pulse();
        if pulse > last && !rising {
            starts.push(now);
        }
        rising = pulse > last;
        last = pulse;
    });
    starts
}

fn write_wav(path: &str, sounds: &[Sound]) -> std::io::Result<()> {
    let mut samples: Vec<f32> = Vec::new();
    let fade = RATE as usize / 20;
    for sound in sounds {
        println!(
            "{:>5.1} s  {}",
            samples.len() as f64 / f64::from(RATE),
            sound.name
        );
        let len = sound.samples.len();
        samples.extend(
            sound
                .samples
                .iter()
                .enumerate()
                .map(|(i, s)| s * ((len - i) as f32 / fade as f32).min(1.0)),
        );
        samples.extend(std::iter::repeat_n(0.0, RATE as usize));
    }
    let bytes = samples.len() as u32 * 4;
    let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&RATE.to_le_bytes())?;
    out.write_all(&(RATE * 4).to_le_bytes())?;
    out.write_all(&4u16.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    for sample in samples {
        let value = ((sample.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes();
        out.write_all(&value)?;
        out.write_all(&value)?;
    }
    out.flush()
}
