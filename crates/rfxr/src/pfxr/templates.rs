//! pfxr's 11 seeded sound templates.
//!
//! Draw order is significant: each template must issue exactly the same PRNG
//! calls, in the same sequence, as pfxr's `TEMPLATES` at commit 7f7abbc.

use crate::core::Prng;
use crate::pfxr::sound::{FieldKind, Sound};

/// One of pfxr's named generators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Template {
    /// Unmodified defaults.
    Default,
    /// Coin / item pickup.
    Pickup,
    /// Descending zap.
    Laser,
    /// Rising blip.
    Jump,
    /// Falling wobble.
    Fall,
    /// Rising fanfare.
    Powerup,
    /// Noisy boom.
    Explosion,
    /// Short tick.
    Blip,
    /// Percussive impact.
    Hit,
    /// Low buzzing wobble.
    Fart,
    /// Every field randomised across its full range.
    Random,
}

impl Template {
    /// All templates in pfxr's declaration order.
    pub const ALL: [Template; 11] = [
        Template::Default,
        Template::Pickup,
        Template::Laser,
        Template::Jump,
        Template::Fall,
        Template::Powerup,
        Template::Explosion,
        Template::Blip,
        Template::Hit,
        Template::Fart,
        Template::Random,
    ];

    /// pfxr's uppercase key for this template.
    pub fn name(self) -> &'static str {
        match self {
            Template::Default => "DEFAULT",
            Template::Pickup => "PICKUP",
            Template::Laser => "LASER",
            Template::Jump => "JUMP",
            Template::Fall => "FALL",
            Template::Powerup => "POWERUP",
            Template::Explosion => "EXPLOSION",
            Template::Blip => "BLIP",
            Template::Hit => "HIT",
            Template::Fart => "FART",
            Template::Random => "RANDOM",
        }
    }

    /// Parse a template name, case-insensitively.
    pub fn from_name(name: &str) -> Option<Template> {
        Template::ALL
            .into_iter()
            .find(|t| t.name().eq_ignore_ascii_case(name))
    }
}

const WAVES_ALL: [f64; 4] = [0.0, 1.0, 2.0, 3.0];

/// Build a sound from a template and seed, matching pfxr's
/// `createSoundFromTemplate`.
#[must_use]
#[allow(
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn sound_from_template(template: Template, seed: u32) -> Sound {
    let mut g = Prng::new(seed);
    let mut s = Sound::default();

    match template {
        Template::Default => {}

        Template::Pickup => {
            // The conditional block draws first when taken.
            if g.boolean(0.5) {
                s.pitch_delta = g.number(100.0, 500.0);
                s.pitch_duration = 0.0;
                s.pitch_delay = g.number(0.0, 0.7);
            }
            s.wave_form = g.from_slice(&WAVES_ALL);
            s.sustain_punch = g.number(0.0, 0.8);
            s.sustain_time = g.number(0.05, 0.2);
            s.decay_time = g.number(0.1, 0.3);
            s.frequency = g.number(900.0, 1700.0);
        }

        Template::Laser => {
            let frequency = g.number(100.0, 1300.0);
            s.wave_form = g.from_slice(&WAVES_ALL);
            s.sustain_punch = g.number(0.0, 0.8);
            s.sustain_time = g.number(0.05, 0.1);
            s.decay_time = g.number(0.0, 0.2);
            s.frequency = frequency;
            s.pitch_delta = g.number(-frequency, -100.0);
            s.pitch_duration = 1.0;
            // The array literal is built before fromArray picks: inner draw first.
            let inner = g.number(0.0, 0.3);
            s.pitch_delay = g.from_slice(&[0.0, inner]);
        }

        Template::Jump => {
            s.wave_form = g.from_slice(&[1.0, 2.0]);
            s.sustain_punch = g.number(0.0, 0.8);
            s.sustain_time = g.number(0.2, 0.5);
            s.decay_time = g.number(0.1, 0.2);
            s.frequency = g.number(100.0, 500.0);
            s.pitch_delta = g.number(200.0, 500.0);
            s.pitch_duration = 1.0;
            let inner = g.number(0.0, 0.3);
            s.pitch_delay = g.from_slice(&[0.0, inner]);
        }

        Template::Fall => {
            let frequency = g.number(80.0, 500.0);
            s.wave_form = g.from_slice(&[1.0, 2.0, 3.0]);
            s.sustain_punch = 0.0;
            s.sustain_time = g.number(0.2, 0.5);
            s.decay_time = g.number(0.2, 0.5);
            s.frequency = frequency;
            s.pitch_delta = -frequency;
            s.pitch_duration = 1.0;
            s.pitch_delay = g.number(0.0, 0.2);
            s.vibrato_rate = g.number(8.0, 18.0);
            s.vibrato_depth = g.number(10.0, 30.0);
            s.tremolo_rate = g.number(5.0, 18.0);
            s.tremolo_depth = g.number(0.0, 1.0);
        }

        Template::Powerup => {
            s.wave_form = g.from_slice(&WAVES_ALL);
            s.sustain_punch = g.number(0.0, 1.0);
            s.sustain_time = g.number(0.2, 0.5);
            s.decay_time = g.number(0.1, 0.5);
            s.frequency = g.number(200.0, 1000.0);
            s.pitch_delta = g.number(100.0, 300.0);
            s.pitch_duration = 1.0;
            let inner = g.number(0.0, 0.3);
            s.pitch_delay = g.from_slice(&[0.0, inner]);
            s.vibrato_rate = g.number(10.0, 18.0);
            s.vibrato_depth = g.number(50.0, 100.0);
        }

        Template::Explosion => {
            // JS `rand.number(200)` means number(0, 200).
            let frequency = g.number(0.0, 200.0);
            s.wave_form = g.from_slice(&WAVES_ALL);
            s.volume = 0.3;
            s.sustain_punch = g.number(0.0, 0.3);
            s.sustain_time = g.number(0.4, 1.3);
            s.decay_time = g.number(0.1, 0.5);
            s.frequency = frequency;
            s.pitch_delta = -frequency;
            s.pitch_duration = 1.0;
            s.pitch_delay = g.number(0.0, 0.3);
            s.vibrato_rate = g.number(0.0, 70.0);
            s.vibrato_depth = g.number(0.0, 100.0);
            s.tremolo_rate = g.number(0.0, 70.0);
            s.tremolo_depth = g.number(0.0, 1.0);
            s.phaser_depth = g.number(300.0, 1000.0);
            s.noise_amount = g.number(300.0, 500.0);
        }

        Template::Blip => {
            s.wave_form = g.from_slice(&WAVES_ALL);
            s.sustain_time = g.number(0.02, 0.1);
            s.decay_time = g.number(0.0, 0.04);
            s.frequency = g.number(600.0, 3000.0);
        }

        Template::Hit => {
            let frequency = g.number(20.0, 500.0);
            s.wave_form = g.from_slice(&WAVES_ALL);
            s.sustain_time = g.number(0.01, 0.03);
            s.sustain_punch = g.number(0.0, 0.5);
            s.decay_time = g.number(0.0, 0.2);
            s.frequency = frequency;
            s.pitch_delta = g.number(-frequency, -frequency * 0.2);
            s.noise_amount = g.number(0.0, 100.0);
        }

        Template::Fart => {
            let frequency = g.number(30.0, 150.0);
            s.wave_form = 1.0;
            s.volume = 0.7;
            s.sustain_punch = g.number(0.0, 0.2);
            s.sustain_time = g.number(0.1, 0.5);
            s.decay_time = g.number(0.3, 0.5);
            s.frequency = frequency;
            s.pitch_delta = -frequency / 2.0;
            s.pitch_duration = 1.0;
            s.pitch_delay = 0.1;
            s.vibrato_rate = g.number(8.0, 18.0);
            s.vibrato_depth = g.number(10.0, 30.0);
            s.tremolo_rate = g.number(35.0, 70.0);
            s.tremolo_depth = g.number(0.6, 1.0);
            s.low_pass_cutoff = frequency * 10.0;
            s.low_pass_resonance = 10.0;
            s.noise_amount = g.number(0.0, 30.0);
        }

        Template::Random => {
            for (i, field) in Sound::FIELDS.iter().enumerate() {
                let value = match field.kind {
                    FieldKind::Range => g.number(field.min, field.max),
                    FieldKind::Radio => g.from_slice(&WAVES_ALL),
                };
                s.set(i, value);
            }
        }
    }

    s.round_all();
    s
}
