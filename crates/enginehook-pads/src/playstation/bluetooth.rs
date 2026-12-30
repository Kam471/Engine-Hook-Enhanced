//! What a DualSense on Bluetooth is sent to move its actuators and to play
//! through its speaker. Windows shows no audio device for a pad on this link:
//! the samples go in HID output reports of their own, beside the ones that set
//! triggers and light.
//!
//! The layouts are Sdore's SAxense research, as Tequila v1.0.0 has them
//! (`tequila-input/src/playstation.rs`, GPL-3.0-or-later).

use super::out::crc32;

/// Signed actuator samples in one report: 32 stereo frames at 3 kHz, left first.
pub const SAMPLES: usize = 64;
/// The longest Opus frame that fits beside them.
pub const OPUS_MOST: usize = 251;

/// The part every report begins with: what is on, and the running `counter`.
fn head(r: &mut [u8], id: u8, counter: u8) {
    r[0] = id;
    r[1] = counter << 4;
    r[2..11].copy_from_slice(&[0x91, 7, 0xFE, 0, 0, 0, 0, 0xFF, counter]);
}

fn put(r: &mut [u8], samples: &[i8; SAMPLES]) {
    r[11] = 0x92;
    r[12] = SAMPLES as u8;
    for (to, &sample) in r[13..].iter_mut().zip(samples) {
        *to = sample as u8;
    }
}

/// The CRC at the end, then zeros to the `length` Windows takes.
fn close(mut r: Vec<u8>, length: usize) -> Vec<u8> {
    let end = r.len() - 4;
    let crc = crc32(&[&[0xA2], &r[..end]]);
    r[end..].copy_from_slice(&crc.to_le_bytes());
    let whole = r.len();
    r.resize(length.max(whole), 0);
    r
}

/// The actuators alone: report 0x32, 142 bytes.
pub fn haptics_report(counter: u8, samples: &[i8; SAMPLES], length: usize) -> Vec<u8> {
    let mut r = vec![0u8; 142];
    head(&mut r, 0x32, counter);
    put(&mut r, samples);
    close(r, length)
}

/// The actuators and one Opus frame for the speaker: report 0x35, 334 bytes.
/// `None` for a frame that does not fit.
pub fn speaker_report(counter: u8, samples: &[i8; SAMPLES], opus: &[u8], length: usize) -> Option<Vec<u8>> {
    if opus.is_empty() || opus.len() > OPUS_MOST {
        return None;
    }
    let mut r = vec![0u8; 334];
    head(&mut r, 0x35, counter);
    put(&mut r, samples);
    let at = 13 + SAMPLES;
    r[at] = 0x93;
    r[at + 1] = opus.len() as u8;
    r[at + 2..at + 2 + opus.len()].copy_from_slice(opus);
    Some(close(r, length))
}

/// Whether headphones are in the pad's jack, by its full Bluetooth report.
pub(super) fn headphones(report: &[u8]) -> bool {
    report.first() == Some(&0x31) && report.get(55).is_some_and(|status| status & 0x01 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples() -> [i8; SAMPLES] {
        std::array::from_fn(|n| n as i8 - 32)
    }

    fn sealed(r: &[u8], end: usize) -> bool {
        crc32(&[&[0xA2], &r[..end]]).to_le_bytes() == r[end..end + 4]
    }

    #[test]
    fn the_actuators_report_has_head_samples_and_crc() {
        let r = haptics_report(0x1F, &samples(), 547);
        assert_eq!((r.len(), r[0], r[1]), (547, 0x32, 0xF0));
        assert_eq!(&r[2..13], &[0x91, 7, 0xFE, 0, 0, 0, 0, 0xFF, 0x1F, 0x92, 64]);
        assert_eq!((r[13] as i8, r[13 + 63] as i8), (-32, 31));
        assert!(sealed(&r, 138) && r[142..].iter().all(|b| *b == 0));
        assert_eq!(haptics_report(0, &samples(), 78).len(), 142, "never cut");
    }

    #[test]
    fn the_speakers_frame_lies_behind_the_samples() {
        let r = speaker_report(3, &samples(), &[7; 200], 547).unwrap();
        assert_eq!((r[0], r[1], r[11], r[77], r[78]), (0x35, 0x30, 0x92, 0x93, 200));
        assert!(r[79..279].iter().all(|b| *b == 7) && r[279] == 0);
        assert!(sealed(&r, 330));
        assert!(speaker_report(3, &samples(), &[1; OPUS_MOST], 547).is_some());
        assert!(speaker_report(3, &samples(), &[1; OPUS_MOST + 1], 547).is_none());
        assert!(speaker_report(3, &samples(), &[], 547).is_none());
    }

    #[test]
    fn headphones_show_in_the_full_report_alone() {
        let mut r = [0u8; 78];
        (r[0], r[55]) = (0x31, 0x01);
        assert!(headphones(&r));
        r[0] = 0x01;
        assert!(!headphones(&r) && !headphones(&[0x31]));
    }
}
