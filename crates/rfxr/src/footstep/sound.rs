//! Footsteppr sound parameters and terrain definitions.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions
)]

/// The 5 terrain physical simulation types for footsteps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum Terrain {
    /// Snow terrain.
    Snow = 0,
    /// Grass terrain.
    Grass = 1,
    /// Dirt terrain.
    Dirt = 2,
    /// Gravel terrain.
    Gravel = 3,
    /// Wood terrain.
    Wood = 4,
}

impl Terrain {
    /// All 5 terrain variants.
    pub const ALL: [Self; 5] = [
        Self::Snow,
        Self::Grass,
        Self::Dirt,
        Self::Gravel,
        Self::Wood,
    ];

    /// Human-readable lowercase name for this terrain.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Snow => "snow",
            Self::Grass => "grass",
            Self::Dirt => "dirt",
            Self::Gravel => "gravel",
            Self::Wood => "wood",
        }
    }

    /// Convert integer ID (0..=4) to Terrain. Defaults to Snow for out-of-range values.
    #[must_use]
    pub const fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Grass,
            2 => Self::Dirt,
            3 => Self::Gravel,
            4 => Self::Wood,
            _ => Self::Snow,
        }
    }
}

/// Parameters controlling the Footsteppr physical simulation engine.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FootstepSound {
    /// Overall master volume [0.0, 1.0]. Default: 0.5.
    pub master_volume: f64,
    /// Terrain physical simulation model. Default: Snow.
    pub terrain: Terrain,
    /// Heel strike impact [0.0, 1.0]. Default: 0.5.
    pub heel: f64,
    /// Foot roll amount [0.0, 1.0]. Default: 0.5.
    pub roll: f64,
    /// Ball of foot dig impact [0.0, 1.0]. Default: 0.5.
    pub ball: f64,
    /// Step swiftness [0.0, 1.0] (0 = slow 0.8s step, 1 = swift 0.1s step). Default: 0.5.
    pub swiftness: f64,
}

impl Default for FootstepSound {
    fn default() -> Self {
        Self {
            master_volume: 0.5,
            terrain: Terrain::Snow,
            heel: 0.5,
            roll: 0.5,
            ball: 0.5,
            swiftness: 0.5,
        }
    }
}

impl FootstepSound {
    /// Calculate step length in seconds based on swiftness.
    ///
    /// Swiftness = 0 yields 0.8s step, swiftness = 1 yields 0.1s step.
    #[must_use]
    pub fn step_length_seconds(&self) -> f64 {
        0.1 + 0.7 * (1.0 - self.swiftness.clamp(0.0, 1.0))
    }
}
