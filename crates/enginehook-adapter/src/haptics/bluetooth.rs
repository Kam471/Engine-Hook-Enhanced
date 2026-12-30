//! The haptics player for a DualSense on Bluetooth: the title's `PadHaptics`
//! mix at 3 kHz in report 0x32, and with the pad speaker on, the title's `Pad`
//! group as Opus beside it in report 0x35 (`enginehook_pads::bluetooth`).
//!
//! Ported from Tequila v1.0.0 (`tequila-input/src/haptics.rs`, GPL-3.0-or-later;
//! the report research is Sdore's SAxense). Its encoder is libopus; ours is the
//! Opus code this program already decodes the title's sound with.

use super::{Band, Hum, RATE};

/// The pad takes every 16th sample of 48 kHz.
const STEP: usize = 16;
/// Frames of 48 kHz in one report: 10.67 ms.
pub(super) const BLOCK: usize = STEP * SAMPLES / 2;
const SAMPLES: usize = 64;
/// The pad plays each Opus frame of 480 samples over one report, so 512 are
/// squeezed into it.
const OPUS_FRAMES: usize = 480;
#[cfg(any(windows, test))]
const OPUS_BITRATE: i32 = 160_000;
/// Silent frames after the sound ends, so that the pad's decoder dies away
/// without a click before the reports go back to the actuators alone.
#[cfg(windows)]
const TAIL: u32 = 20;

fn catmull_rom([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
}

/// 512 samples to 480, across the reports' edges.
#[derive(Default)]
struct Squeeze {
    last: [f32; 3],
}

impl Squeeze {
    fn push(&mut self, input: &[f32; BLOCK], out: &mut [f32; OPUS_FRAMES]) {
        let mut all = [0.0f32; BLOCK + 3];
        all[..3].copy_from_slice(&self.last);
        all[3..].copy_from_slice(input);
        for (n, to) in out.iter_mut().enumerate() {
            let (at, part) = (n * 16 / 15, (n * 16 % 15) as f32 / 15.0);
            *to = catmull_rom([all[at + 1], all[at + 2], all[at + 3], all[at + 4]], part).clamp(-1.0, 1.0);
        }
        self.last.copy_from_slice(&input[BLOCK - 3..]);
    }
}

/// Clear up to three quarters, then ever closer to 1: loud haptics are bent and
/// not cut to a square wave, which buzzes.
fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.75;
    if !x.is_finite() {
        return 0.0;
    }
    if x.abs() <= KNEE {
        return x;
    }
    let room = 1.0 - KNEE;
    x.signum() * (KNEE + room * ((x.abs() - KNEE) / room).tanh())
}

fn samples(band: &mut Band, frames: &[[f32; 2]; BLOCK], gain: f32) -> [i8; SAMPLES] {
    let mut out = [0i8; SAMPLES];
    for (chunk, pair) in frames.chunks_exact(STEP).zip(out.chunks_exact_mut(2)) {
        let mut last = [0.0; 2];
        for frame in chunk {
            last = band.push(frame.map(|v| soft_limit(v * gain)));
        }
        for (to, value) in pair.iter_mut().zip(last) {
            *to = (value.clamp(-1.0, 1.0) * 127.0).round() as i8;
        }
    }
    out
}

/// The speaker's encoder: one channel, every packet the same size.
#[cfg(any(windows, test))]
fn encoder() -> opus_pure::Result<opus_pure::OpusEncoder> {
    let mut encoder = opus_pure::OpusEncoder::new(RATE as i32, 1, opus_pure::Application::RestrictedLowDelay)?;
    encoder.bitrate_bps = OPUS_BITRATE;
    encoder.rate_control = opus_pure::RateControl::Cbr;
    Ok(encoder)
}

#[cfg(windows)]
pub(super) use play::play;

#[cfg(windows)]
mod play {
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    use enginehook_pads::BluetoothStream;
    use enginehook_pads::bluetooth::{OPUS_MOST, haptics_report, speaker_report};
    use windows_sys::Win32::Media::{timeBeginPeriod, timeEndPeriod};

    use super::super::{BACKLOG, LOG, SPEAKER, SPEAKER_GAIN, gain, lock_ring, lock_speaker, set_playing, stopping};
    use super::*;

    const PERIOD: Duration = Duration::from_nanos(1_000_000_000 * BLOCK as u64 / RATE as u64);
    /// Reports in a row the pad did not take before the stream is let go.
    const FAILED_MOST: u32 = 20;
    /// A sleep ends some hundredths of a millisecond late: awake for the rest.
    const AWAKE: Duration = Duration::from_micros(300);

    /// Sleeps of a millisecond for as long as it lives, and the stream's marks
    /// for the readers; both end with it, whatever ends the loop.
    struct Running;

    impl Running {
        fn start() -> Running {
            // SAFETY: undone in `drop`.
            unsafe { timeBeginPeriod(1) };
            enginehook_pads::haptics::set_bluetooth(true);
            Running
        }
    }

    impl Drop for Running {
        fn drop(&mut self) {
            set_playing(false);
            enginehook_pads::haptics::set_bluetooth(false);
            // SAFETY: as in `start`.
            unsafe { timeEndPeriod(1) };
        }
    }

    fn rest_until(next: Instant) {
        let left = next.saturating_duration_since(Instant::now());
        if left > AWAKE {
            std::thread::sleep(left - AWAKE);
        }
        while Instant::now() < next {
            std::hint::spin_loop();
        }
    }

    /// Plays until the pad is gone, stops taking reports or the game ends.
    /// `speaker`: the player's setting for this link.
    pub(in super::super) fn play(link: &BluetoothStream, speaker: bool) {
        let speaker = speaker && SPEAKER.load(Ordering::Relaxed);
        let mut opus = speaker
            .then(encoder)
            .and_then(|made| made.inspect_err(|error| tracing::warn!(?error, "haptics: no encoder for the Bluetooth pad's speaker; the actuators alone")).ok());
        let _running = Running::start();
        // The pad's reader sends the report that ends rumble emulation first.
        std::thread::sleep(Duration::from_millis(20));
        tracing::info!(speaker = opus.is_some(), "haptics: playing on the Bluetooth DualSense");

        let (mut band, mut hum, mut squeeze) = (Band::new(), Hum::default(), Squeeze::default());
        let mut frames = [[0f32; 2]; BLOCK];
        let mut heard = [[0f32; 2]; BLOCK];
        let mut packet = [0u8; 256];
        let (mut counter, mut failed, mut ticks, mut tail) = (0u8, 0u32, 0u32, 0u32);
        let (mut flowing, mut sounding) = (false, false);
        let (mut logged, mut sent, mut sounds, mut lost) = (Instant::now(), 0u32, 0u32, 0u32);
        let mut next = Instant::now();
        while failed < FAILED_MOST && !stopping() {
            let now = Instant::now();
            if next > now {
                rest_until(next);
            } else if now - next > PERIOD * 4 {
                next = now;
            }
            next += PERIOD;
            ticks = ticks.wrapping_add(1);
            if ticks % 10 == 0 && !link.connected() {
                break;
            }

            let got = {
                let mut guard = lock_ring();
                let Some(ring) = guard.as_mut() else { break };
                ring.trim(BACKLOG);
                // Half a report ahead before it starts, so that it does not
                // run dry at once.
                flowing = ring.len >= if flowing { 1 } else { BLOCK * 3 / 2 };
                if flowing { ring.pop_into(&mut frames) } else { 0 }
            };
            frames[got..].fill([0.0; 2]);
            let gain = gain();
            hum.add(&mut frames, enginehook_pads::haptics::motors(), 1.0 / gain);
            let moves = samples(&mut band, &frames, gain);

            let to_speaker = opus.is_some() && !link.headphones();
            enginehook_pads::haptics::set_bluetooth_speaker(to_speaker);
            set_playing(to_speaker);
            let mut report = None;
            if to_speaker {
                let got = {
                    let mut guard = lock_speaker();
                    let Some(ring) = guard.as_mut() else { break };
                    ring.trim(BACKLOG);
                    sounding = ring.len >= if sounding { 1 } else { BLOCK * 3 / 2 };
                    if sounding { ring.pop_into(&mut heard) } else { 0 }
                };
                if got > 0 {
                    tail = TAIL;
                } else {
                    tail = tail.saturating_sub(1);
                }
                if (got > 0 || tail > 0)
                    && let Some(encoder) = &mut opus
                {
                    let loud = f32::from_bits(SPEAKER_GAIN.load(Ordering::Relaxed));
                    let mut one = [0f32; BLOCK];
                    for (to, from) in one.iter_mut().zip(&heard[..got]) {
                        *to = (from[0] * loud).clamp(-1.0, 1.0);
                    }
                    let mut squeezed = [0f32; OPUS_FRAMES];
                    squeeze.push(&one, &mut squeezed);
                    match encoder.encode(&squeezed, OPUS_FRAMES, &mut packet[..OPUS_MOST]) {
                        Ok(length) => report = speaker_report(counter, &moves, &packet[..length], link.length()),
                        Err(error) => {
                            tracing::warn!(?error, "haptics: the Bluetooth speaker's encoder failed; the actuators alone from here");
                            opus = None;
                        }
                    }
                } else if tail == 0 {
                    squeeze = Squeeze::default();
                }
            } else if let Some(ring) = lock_speaker().as_mut() {
                ring.clear();
            }
            sounds += u32::from(report.is_some());
            let report = report.unwrap_or_else(|| haptics_report(counter, &moves, link.length()));
            if link.send(&report) {
                (failed, sent) = (0, sent + 1);
            } else {
                (failed, lost) = (failed + 1, lost + 1);
            }
            counter = counter.wrapping_add(1);
            if LOG.load(Ordering::Relaxed) && logged.elapsed() >= Duration::from_secs(5) {
                let seconds = logged.elapsed().as_secs_f32();
                tracing::info!(reports_per_s = sent as f32 / seconds, with_sound_per_s = sounds as f32 / seconds, lost, "haptics: Bluetooth levels");
                (logged, sent, sounds, lost) = (Instant::now(), 0, 0, 0);
            }
        }
        if failed >= FAILED_MOST {
            tracing::warn!("haptics: the Bluetooth DualSense stopped taking haptics reports; ordinary rumble until it does again");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, from: usize) -> [f32; BLOCK] {
        std::array::from_fn(|n| 0.5 * (std::f32::consts::TAU * hz * (from + n) as f32 / RATE as f32).sin())
    }

    #[test]
    fn a_report_holds_a_hundredth_of_a_second() {
        assert_eq!(BLOCK, 512);
        assert_eq!(1_000_000 * BLOCK / RATE as usize, 10_666);
    }

    #[test]
    fn the_squeezed_sound_goes_on_across_reports_without_a_jump() {
        let (mut squeeze, mut all) = (Squeeze::default(), Vec::new());
        for block in 0..8 {
            let mut out = [0.0; OPUS_FRAMES];
            squeeze.push(&tone(200.0, block * BLOCK), &mut out);
            all.extend(out);
        }
        // 200 Hz at 45 kHz: no step is larger than the sine's own steepest.
        let steepest = 0.5 * std::f32::consts::TAU * 200.0 / 45_000.0;
        for (at, pair) in all.windows(2).enumerate().skip(4) {
            assert!((pair[1] - pair[0]).abs() < steepest * 1.05, "{at}: {pair:?}");
        }
        assert!(all.iter().fold(0f32, |m, v| m.max(v.abs())) > 0.49);
    }

    #[test]
    fn loud_haptics_are_bent_and_quiet_ones_are_not_touched() {
        assert_eq!(soft_limit(0.5), 0.5);
        assert!((0.99..=1.0).contains(&soft_limit(4.0)) && soft_limit(-4.0) >= -1.0);
        assert_eq!(soft_limit(f32::NAN), 0.0);
        assert!(soft_limit(0.9) < soft_limit(1.2));
    }

    #[test]
    fn a_slow_tone_reaches_the_actuators_at_its_strength() {
        let mut band = Band::new();
        let mut most = [0i8; 2];
        for block in 0..8 {
            let left = tone(100.0, block * BLOCK);
            let frames: [[f32; 2]; BLOCK] = std::array::from_fn(|n| [left[n], 0.0]);
            let out = samples(&mut band, &frames, 1.0);
            if block > 2 {
                for pair in out.chunks_exact(2) {
                    most = [most[0].max(pair[0]), most[1].max(pair[1].abs())];
                }
            }
        }
        assert!((58..=66).contains(&most[0]), "{most:?}");
        assert_eq!(most[1], 0);
    }

    #[test]
    fn a_packet_fits_its_report_and_is_the_sound_again() {
        let mut encoder = encoder().expect("an encoder");
        let mut decoder = opus_pure::OpusDecoder::new(48_000, 1).expect("a decoder");
        let mut heard = Vec::new();
        for block in 0..40 {
            let input: [f32; OPUS_FRAMES] =
                std::array::from_fn(|n| 0.5 * (std::f32::consts::TAU * 440.0 * (block * OPUS_FRAMES + n) as f32 / 48_000.0).sin());
            let mut packet = [0u8; 251];
            let length = encoder.encode(&input, OPUS_FRAMES, &mut packet).expect("encoded");
            assert_eq!(length, 200, "160 kbit/s for ten milliseconds");
            let mut out = [0f32; OPUS_FRAMES];
            assert_eq!(decoder.decode(&packet[..length], OPUS_FRAMES, &mut out).expect("decoded"), OPUS_FRAMES);
            heard.extend(out);
        }
        let level = (heard[4800..].iter().map(|v| v * v).sum::<f32>() / (heard.len() - 4800) as f32).sqrt();
        assert!((0.33..0.38).contains(&level), "{level}: 0.354 is a sine of one half");
    }
}
