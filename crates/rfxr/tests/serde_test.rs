//! Verification tests for serde serialization and deserialization across all engines.

#![cfg(feature = "serde")]

use rfxr::bfxr::{BfxrSound, BfxrWave, Generator};
use rfxr::footstep::{FootstepSound, Terrain};
use rfxr::pfxr::{Sound, Template};

#[test]
fn pfxr_serde_roundtrips() {
    let sound = Sound::default();
    let json = serde_json::to_string(&sound).unwrap();
    let deserialized: Sound = serde_json::from_str(&json).unwrap();
    assert_eq!(sound, deserialized);

    let template = Template::Laser;
    let t_json = serde_json::to_string(&template).unwrap();
    let t_deserialized: Template = serde_json::from_str(&t_json).unwrap();
    assert_eq!(template, t_deserialized);
}

#[test]
fn bfxr_serde_roundtrips() {
    let sound = BfxrSound::default();
    let json = serde_json::to_string(&sound).unwrap();
    let deserialized: BfxrSound = serde_json::from_str(&json).unwrap();
    assert_eq!(sound, deserialized);

    let wave = BfxrWave::Breaker;
    let w_json = serde_json::to_string(&wave).unwrap();
    let w_deserialized: BfxrWave = serde_json::from_str(&w_json).unwrap();
    assert_eq!(wave, w_deserialized);

    let gen = Generator::PickupCoin;
    let g_json = serde_json::to_string(&gen).unwrap();
    let g_deserialized: Generator = serde_json::from_str(&g_json).unwrap();
    assert_eq!(gen, g_deserialized);
}

#[test]
fn footstep_serde_roundtrips() {
    let sound = FootstepSound::default();
    let json = serde_json::to_string(&sound).unwrap();
    let deserialized: FootstepSound = serde_json::from_str(&json).unwrap();
    assert_eq!(sound, deserialized);

    let terrain = Terrain::Gravel;
    let t_json = serde_json::to_string(&terrain).unwrap();
    let t_deserialized: Terrain = serde_json::from_str(&t_json).unwrap();
    assert_eq!(terrain, t_deserialized);
}
