//! Retro game sound-effect synthesis in portable Rust.
//!
//! Ports of pfxr, bfxr, and Footsteppr with a `no_std` core, deterministic
//! output, and no required dependencies.
//!
//! # Generating a sound
//!
//! ```
//! use rfxr::pfxr::{render_template, Template};
//!
//! let buffer = render_template(Template::Laser, 42, 44100);
//! let wav = buffer.to_wav();
//!
//! assert!(!wav.is_empty());
//! assert_eq!(&wav[0..4], b"RIFF");
//! ```
//!
//! # Determinism
//!
//! Unlike the JavaScript originals, which call unseeded `Math.random` while
//! rendering, rfxr draws every random value from a seeded generator. The same
//! seed always produces the same bytes.
//!
//! ```
//! use rfxr::pfxr::{render_template, Template};
//!
//! let a = render_template(Template::Explosion, 7, 44100).to_wav();
//! let b = render_template(Template::Explosion, 7, 44100).to_wav();
//! assert_eq!(a, b);
//! ```
//!
//! # Tuning a sound by hand
//!
//! ```
//! use rfxr::core::Prng;
//! use rfxr::pfxr::{render, Sound};
//!
//! let mut sound = Sound::default();
//! sound.frequency = 440.0;
//! sound.decay_time = 0.5;
//!
//! let mut rng = Prng::new(1);
//! let buffer = render(&sound, 44100, &mut rng);
//! assert_eq!(buffer.sample_rate, 44100);
//! ```

// `no_std` for real builds, but unit tests need std for the test harness.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

pub mod core;

#[cfg(feature = "pfxr")]
pub mod pfxr;

#[cfg(feature = "bfxr")]
pub mod bfxr;

#[cfg(feature = "footstep")]
pub mod footstep;

pub use core::Buffer;
