//! 16-bit PCM WAV encoding.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use alloc::vec::Vec;

use crate::core::Buffer;

impl Buffer {
    /// Encode as a mono 16-bit PCM WAV file.
    #[must_use]
    pub fn to_wav(&self) -> Vec<u8> {
        const HEADER_LEN: usize = 44;
        let data_len = self.samples.len() * 2;
        let mut out = Vec::with_capacity(HEADER_LEN + data_len);

        let byte_rate = self.sample_rate * 2; // mono, 2 bytes per sample

        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
        out.extend_from_slice(b"WAVE");

        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes()); // subchunk size
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&1u16.to_le_bytes()); // mono
        out.extend_from_slice(&self.sample_rate.to_le_bytes());
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes()); // block align
        out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample

        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data_len as u32).to_le_bytes());

        for &s in &self.samples {
            let v = if s >= 0.0 {
                (s.min(1.0) * f32::from(i16::MAX)) as i16
            } else {
                (s.max(-1.0) * 32768.0) as i16
            };
            out.extend_from_slice(&v.to_le_bytes());
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use crate::core::Buffer;

    #[test]
    fn emits_a_valid_riff_header() {
        let mut b = Buffer::new(44100, 2);
        b.samples = alloc::vec![0.0, 1.0];
        let wav = b.to_wav();

        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");

        // 44-byte header + 2 samples * 2 bytes
        assert_eq!(wav.len(), 48);

        // RIFF chunk size = total - 8
        let riff_size = u32::from_le_bytes([wav[4], wav[5], wav[6], wav[7]]);
        assert_eq!(riff_size as usize, wav.len() - 8);

        // Sample rate round-trips.
        let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        assert_eq!(rate, 44100);
    }

    #[test]
    fn full_scale_sample_does_not_wrap_to_negative() {
        let mut b = Buffer::new(44100, 1);
        b.samples = alloc::vec![1.0];
        let wav = b.to_wav();
        let s = i16::from_le_bytes([wav[44], wav[45]]);
        assert_eq!(s, i16::MAX, "1.0 must clamp to 32767, not wrap");
    }

    #[test]
    fn out_of_range_samples_clamp() {
        let mut b = Buffer::new(44100, 2);
        b.samples = alloc::vec![2.5, -2.5];
        let wav = b.to_wav();
        assert_eq!(i16::from_le_bytes([wav[44], wav[45]]), i16::MAX);
        assert_eq!(i16::from_le_bytes([wav[46], wav[47]]), i16::MIN);
    }
}
