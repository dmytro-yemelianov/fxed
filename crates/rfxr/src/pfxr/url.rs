//! Interop with pfxr's `?fx=` query-string format.
//!
//! Values are comma-separated in [`Sound::FIELDS`] order. A missing or
//! unparseable entry leaves that field at its default, matching pfxr.

#![allow(
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::pfxr::Sound;

/// Decode a sound from the raw value of pfxr's `fx` query parameter.
#[must_use]
pub fn sound_from_query(query: &str) -> Sound {
    let mut sound = Sound::default();
    if query.is_empty() {
        return sound;
    }
    for (i, raw) in query.split(',').enumerate() {
        if i >= Sound::FIELDS.len() {
            break;
        }
        if raw.is_empty() {
            continue;
        }
        if let Ok(value) = raw.parse::<f64>() {
            if value.is_finite() {
                sound.set(i, value);
            }
        }
    }
    sound
}

/// Encode a sound as the value of pfxr's `fx` query parameter.
#[must_use]
pub fn query_from_sound(sound: &Sound) -> String {
    let parts: Vec<String> = (0..Sound::FIELDS.len())
        .map(|i| format_number(sound.get(i)))
        .collect();
    parts.join(",")
}

/// Format a float the way JavaScript's `Number.prototype.toString` does for
/// these values: no trailing zeros, no exponent within this range.
fn format_number(value: f64) -> String {
    if value == libm::trunc(value) && libm::fabs(value) < 1e15 {
        format!("{}", value as i64)
    } else {
        let mut s = format!("{value}");
        if s.contains('.') {
            while s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::{query_from_sound, sound_from_query};
    use crate::pfxr::Sound;

    #[test]
    fn round_trips_a_default_sound() {
        let original = Sound::default();
        let encoded = query_from_sound(&original);
        let decoded = sound_from_query(&encoded);
        assert_eq!(original, decoded);
    }

    #[test]
    fn encodes_in_field_order() {
        let s = Sound::default();
        let q = query_from_sound(&s);
        // waveForm, volume, attackTime, sustainTime, ...
        assert!(q.starts_with("0,0.5,0,0.07,"), "got {q}");
    }

    #[test]
    fn missing_trailing_values_keep_their_defaults() {
        let decoded = sound_from_query("2,0.9");
        assert!((decoded.wave_form - 2.0).abs() < f64::EPSILON);
        assert!((decoded.volume - 0.9).abs() < f64::EPSILON);
        // Untouched fields fall back to the default.
        assert!((decoded.low_pass_cutoff - 4000.0).abs() < f64::EPSILON);
    }

    #[test]
    fn non_numeric_entries_are_skipped_not_zeroed() {
        let decoded = sound_from_query("2,abc,0.5");
        assert!((decoded.wave_form - 2.0).abs() < f64::EPSILON);
        // pfxr leaves the field alone when the value does not parse.
        assert!((decoded.volume - 0.5).abs() < f64::EPSILON);
        assert!((decoded.attack_time - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn empty_query_yields_defaults() {
        assert_eq!(sound_from_query(""), Sound::default());
    }
}
