use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

const CAPACITY: usize = 1 << 18;
const MASK: u64 = CAPACITY as u64 - 1;
const STALE_AFTER: Duration = Duration::from_millis(60);

pub struct SignalTap {
    ring: Box<[AtomicU32]>,
    written: AtomicU64,
    played: AtomicU64,
    recorded_from: AtomicU64,
    flushed: AtomicU64,
    dropped_at: AtomicU64,
    block_start: AtomicU64,
    block_heard_ns: AtomicU64,
    rate: AtomicU32,
    channels: AtomicU32,
    latency_ns: AtomicU64,
    active: AtomicBool,
    epoch: Instant,
}

/// What [`SignalTap::read`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heard {
    pub rate: u32,
    /// How many frames of the window lie past the one being heard.
    pub ahead: usize,
    /// Where the window ends, in frames since the tap was made: how far two windows overlap.
    pub end: u64,
    /// Where the signal the window ends in began: at the last seek, new stream or activation.
    /// A new value means that frames read before it, look-ahead included, are not followed by
    /// the ones after it.
    pub from: u64,
}

impl Default for SignalTap {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalTap {
    pub fn new() -> Self {
        Self {
            ring: (0..CAPACITY).map(|_| AtomicU32::new(0)).collect(),
            written: AtomicU64::new(0),
            played: AtomicU64::new(0),
            recorded_from: AtomicU64::new(0),
            flushed: AtomicU64::new(0),
            dropped_at: AtomicU64::new(0),
            block_start: AtomicU64::new(0),
            block_heard_ns: AtomicU64::new(0),
            rate: AtomicU32::new(0),
            channels: AtomicU32::new(2),
            latency_ns: AtomicU64::new(0),
            active: AtomicBool::new(false),
            epoch: Instant::now(),
        }
    }

    pub fn capacity() -> usize {
        CAPACITY
    }

    pub fn set_active(&self, active: bool) {
        if active && !self.is_active() {
            self.recorded_from
                .store(self.written.load(Ordering::Acquire), Ordering::Relaxed);
        }
        self.active.store(active, Ordering::Relaxed);
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    pub fn set_format(&self, sample_rate: u32, channels: u16) {
        self.rate.store(sample_rate, Ordering::Relaxed);
        self.channels
            .store(u32::from(channels.max(1)), Ordering::Relaxed);
    }

    pub fn set_latency(&self, latency: Duration) {
        self.latency_ns.store(
            u64::try_from(latency.as_nanos()).unwrap_or(u64::MAX),
            Ordering::Relaxed,
        );
    }

    pub fn sample_rate(&self) -> u32 {
        self.rate.load(Ordering::Relaxed)
    }

    pub fn flush(&self) {
        self.flushed
            .store(self.written.load(Ordering::Acquire), Ordering::Release);
    }

    pub fn latency(&self) -> Duration {
        Duration::from_nanos(self.latency_ns.load(Ordering::Relaxed))
    }

    fn now_ns(&self) -> u64 {
        u64::try_from(self.epoch.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }

    /// Records whole frames that will be played later, in order. Called by the thread that
    /// fills the ring buffer, never while `drop_queued` runs. It follows the write into the
    /// ring, so a callback can `play` those frames first; a `read` in between shows old
    /// samples in their place for one picture.
    pub fn queue(&self, interleaved: &[f32]) {
        let channels = self.frame_size();
        let frames = interleaved.len() / channels;
        let start = self.written.load(Ordering::Relaxed);
        if self.active.load(Ordering::Relaxed) {
            let scale = 1.0 / channels as f32;
            for (i, frame) in interleaved.chunks_exact(channels).enumerate() {
                let mono = frame.iter().sum::<f32>() * scale;
                self.ring[((start + i as u64) & MASK) as usize]
                    .store(mono.to_bits(), Ordering::Relaxed);
            }
        }
        self.written.store(start + frames as u64, Ordering::Release);
    }

    /// Call before filling the ring buffer: a callback that was taking samples while
    /// `drop_queued` ran leaves `played` in front, and the two must agree again.
    pub fn realign(&self) {
        let played = self.played.load(Ordering::Acquire);
        if played > self.written.load(Ordering::Relaxed) {
            self.written.store(played, Ordering::Release);
        }
    }

    /// Marks the next `samples` queued ones as handed to the device now. Called by the audio
    /// callback.
    pub fn play(&self, samples: usize) {
        let frames = samples / self.frame_size();
        if frames == 0 {
            return;
        }
        let heard = self
            .now_ns()
            .saturating_add(self.latency_ns.load(Ordering::Relaxed));
        let start = self.played.load(Ordering::Relaxed);
        self.block_start.store(start, Ordering::Relaxed);
        self.block_heard_ns.store(heard, Ordering::Relaxed);
        self.played.store(start + frames as u64, Ordering::Release);
    }

    /// Forgets samples that were queued and will not be played.
    pub fn drop_queued(&self) {
        let played = self.played.load(Ordering::Acquire);
        self.dropped_at.store(played, Ordering::Relaxed);
        self.written.store(played, Ordering::Release);
    }

    /// `queue` and `play` in one, for an output that sees samples only as it sends them.
    pub fn push(&self, interleaved: &[f32]) {
        self.queue(interleaved);
        self.play(interleaved.len());
    }

    fn frame_size(&self) -> usize {
        self.channels.load(Ordering::Relaxed).max(1) as usize
    }

    /// Fills `out` with the signal up to `ahead` frames past the one being heard now, or as
    /// far as samples are queued.
    pub fn read(&self, out: &mut [f32], ahead: usize) -> Option<Heard> {
        let played = self.played.load(Ordering::Acquire);
        let written = self.written.load(Ordering::Acquire).max(played);
        let start = self.block_start.load(Ordering::Relaxed);
        let heard_ns = self.block_heard_ns.load(Ordering::Relaxed);
        let rate = self.rate.load(Ordering::Relaxed);
        if played == 0 || rate == 0 {
            return None;
        }
        let per_sec = i128::from(rate);
        let since = i128::from(self.now_ns()) - i128::from(heard_ns);
        let heard = i128::from(start) + since * per_sec / 1_000_000_000;
        let stale = per_sec * STALE_AFTER.as_nanos() as i128 / 1_000_000_000;
        if heard > i128::from(played) + stale {
            return None;
        }
        let heard = heard.clamp(0, i128::from(played));
        let flushed = self.flushed.load(Ordering::Acquire);
        if heard <= i128::from(flushed) {
            return None;
        }
        let recorded_from = self.recorded_from.load(Ordering::Relaxed);
        let end = (heard + ahead as i128).min(i128::from(written));
        let oldest = (i128::from(written) - (CAPACITY as i128 - out.len() as i128).max(0))
            .max(i128::from(recorded_from));
        let first = end - out.len() as i128;
        for (i, slot) in out.iter_mut().enumerate() {
            let ix = first + i as i128;
            *slot = if ix < 0 || ix < oldest {
                0.0
            } else {
                f32::from_bits(self.ring[(ix as u64 & MASK) as usize].load(Ordering::Relaxed))
            };
        }
        Some(Heard {
            rate,
            ahead: (end - heard) as usize,
            end: end as u64,
            from: self
                .dropped_at
                .load(Ordering::Relaxed)
                .max(recorded_from)
                .max(flushed),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active_tap(rate: u32, channels: u16) -> SignalTap {
        let tap = SignalTap::new();
        tap.set_format(rate, channels);
        tap.set_active(true);
        tap
    }

    /// The rate and the look-ahead.
    fn timing(heard: Option<Heard>) -> Option<(u32, usize)> {
        heard.map(|heard| (heard.rate, heard.ahead))
    }

    #[test]
    fn inactive_tap_records_nothing() {
        let tap = SignalTap::new();
        tap.set_format(48_000, 2);
        tap.push(&[0.5; 64]);
        tap.set_active(true);
        tap.push(&[0.0; 2]);
        let mut out = [1.0f32; 8];
        tap.read(&mut out, 0);
        assert_eq!(out, [0.0; 8]);
    }

    #[test]
    fn a_tap_activated_mid_track_stays_in_step_with_the_queue() {
        let tap = SignalTap::new();
        tap.set_format(1_000, 1);
        tap.queue(&[1.0; 100]);
        tap.set_active(true);
        tap.queue(&[2.0; 100]);
        tap.play(100);
        tap.play(1);
        let mut out = [9.0f32; 8];
        let heard = tap.read(&mut out, 4).unwrap();
        assert_eq!(heard.ahead, 4);
        assert_eq!(out, [0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0]);
    }

    #[test]
    fn reads_ahead_only_as_far_as_samples_are_queued() {
        let tap = active_tap(1_000, 1);
        tap.queue(&[1.0; 50]);
        tap.queue(&[2.0; 6]);
        tap.play(49);
        tap.play(1);
        let mut out = [0.0f32; 8];
        let heard = tap.read(&mut out, 4).unwrap();
        assert_eq!(heard.ahead, 4);
        assert!(out[4..].contains(&2.0), "{out:?}");
        let heard = tap.read(&mut out, 100).unwrap();
        assert!((6..=7).contains(&heard.ahead), "{heard:?}");
        assert_eq!(out[2..], [2.0; 6]);
    }

    #[test]
    fn dropped_samples_are_never_shown() {
        let tap = active_tap(1_000, 1);
        tap.queue(&[1.0; 50]);
        tap.queue(&[2.0; 50]);
        tap.play(50);
        tap.drop_queued();
        tap.queue(&[3.0; 50]);
        tap.play(1);
        let mut out = [0.0f32; 100];
        tap.read(&mut out, 50).unwrap();
        assert!(!out.contains(&2.0));
        assert_eq!(out[60..], [3.0; 40]);
    }

    #[test]
    fn windows_say_where_they_end_and_where_their_signal_began() {
        let tap = active_tap(1_000, 1);
        let mut out = [0.0f32; 4];
        tap.queue(&[1.0; 100]);
        tap.play(49);
        tap.play(1);
        let heard = tap.read(&mut out, 1_000).unwrap();
        assert_eq!((heard.end, heard.from), (100, 0));
        tap.queue(&[2.0; 30]);
        let heard = tap.read(&mut out, 1_000).unwrap();
        assert_eq!((heard.end, heard.from), (130, 0));
        tap.drop_queued();
        tap.queue(&[3.0; 20]);
        tap.play(10);
        let heard = tap.read(&mut out, 1_000).unwrap();
        assert_eq!((heard.end, heard.from), (70, 50));
        tap.set_active(false);
        tap.set_active(true);
        assert_eq!(tap.read(&mut out, 0).unwrap().from, 70);
    }

    #[test]
    fn a_callback_racing_a_clear_leaves_no_offset() {
        let tap = active_tap(1_000, 1);
        tap.queue(&[1.0; 50]);
        tap.drop_queued();
        tap.play(20);
        tap.realign();
        tap.queue(&[2.0; 50]);
        tap.play(1);
        let mut out = [0.0f32; 40];
        tap.read(&mut out, 40).unwrap();
        assert_eq!(out, [2.0; 40]);
    }

    #[test]
    fn queued_samples_alone_do_not_count_as_playing() {
        let tap = active_tap(1_000, 1);
        tap.queue(&[1.0; 100]);
        let mut out = [0.0f32; 4];
        assert_eq!(tap.read(&mut out, 50), None);
        tap.play(10);
        std::thread::sleep(STALE_AFTER + Duration::from_millis(40));
        assert_eq!(tap.read(&mut out, 50), None);
    }

    #[test]
    fn mixes_channels_to_mono_and_ends_where_the_newest_block_starts() {
        let tap = active_tap(48_000, 2);
        let samples: Vec<f32> = (0..16).map(|i| i as f32).collect();
        tap.push(&samples);
        tap.push(&[0.0; 2]);
        let mut out = [0.0f32; 4];
        assert_eq!(timing(tap.read(&mut out, 0)), Some((48_000, 0)));
        assert_eq!(out, [8.5, 10.5, 12.5, 14.5]);
    }

    #[test]
    fn a_short_history_is_padded_with_silence_in_front() {
        let tap = active_tap(48_000, 1);
        tap.push(&[1.0, 2.0]);
        tap.push(&[3.0]);
        let mut out = [9.0f32; 4];
        tap.read(&mut out, 0);
        assert_eq!(out, [0.0, 0.0, 1.0, 2.0]);
    }

    #[test]
    fn latency_moves_the_window_back_to_what_is_heard() {
        let tap = active_tap(1_000, 1);
        let earlier: Vec<f32> = vec![1.0; 500];
        tap.push(&earlier);
        tap.set_latency(Duration::from_millis(200));
        tap.push(&[2.0; 100]);
        let mut out = [0.0f32; 10];
        tap.read(&mut out, 0);
        assert!(out.iter().all(|&s| s == 1.0), "{out:?}");
    }

    #[test]
    fn goes_silent_once_nothing_new_is_pushed() {
        let tap = active_tap(1_000, 1);
        tap.push(&[1.0; 10]);
        std::thread::sleep(STALE_AFTER + Duration::from_millis(40));
        let mut out = [0.0f32; 4];
        assert_eq!(tap.read(&mut out, 0), None);
    }

    #[test]
    fn flushed_frames_are_never_heard() {
        let tap = active_tap(1_000, 1);
        tap.set_latency(Duration::from_secs(2));
        tap.push(&[1.0; 100]);
        tap.flush();
        let mut out = [0.0f32; 4];
        assert_eq!(tap.read(&mut out, 0), None);
        tap.set_latency(Duration::ZERO);
        tap.push(&[2.0; 10]);
        tap.push(&[3.0; 1]);
        assert_eq!(timing(tap.read(&mut out, 0)), Some((1_000, 0)));
        assert_eq!(out, [2.0; 4]);
    }

    #[test]
    fn wraps_around_the_ring() {
        let tap = active_tap(48_000, 1);
        let block: Vec<f32> = vec![0.25; 4096];
        for _ in 0..(CAPACITY / 4096 + 3) {
            tap.push(&block);
        }
        tap.push(&[0.75; 4]);
        tap.push(&[0.0]);
        let mut out = [0.0f32; 6];
        tap.read(&mut out, 0);
        assert_eq!(out, [0.25, 0.25, 0.75, 0.75, 0.75, 0.75]);
    }
}
