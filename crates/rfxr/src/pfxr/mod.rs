//! The pfxr engine — a port of <https://github.com/achtaitaipai/pfxr>

mod drift;
mod genome;
mod noise;
mod oscillator;
mod render;
mod sound;
mod tables_gen;
mod templates;
mod url;

pub use drift::{displace, distance, drift, DriftConfig};
pub use genome::{mutate, Gene, Locus, MutationConfig, GENES};
pub use noise::NoiseShaper;
#[cfg(feature = "embedded")]
pub use oscillator::{build_tables_for_test, static_tables_for_test};
pub use oscillator::{Oscillator, WaveForm};
pub use render::{render, render_into, render_template};
pub use sound::{Field, FieldKind, Sound};
pub use templates::{sound_from_template, Template};
pub use url::{query_from_sound, sound_from_query};
