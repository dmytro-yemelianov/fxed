//! Parameter verification test for Footsteppr.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use rfxr::footstep::{FootstepSound, Terrain};

const SEEDS: [u32; 7] = [1, 42, 1337, 11111, 22222, 65535, 2147483647];

const TERRAINS: [(Terrain, u8); 5] = [
    (Terrain::Snow, 0),
    (Terrain::Grass, 1),
    (Terrain::Dirt, 2),
    (Terrain::Gravel, 3),
    (Terrain::Wood, 4),
];

#[test]
fn footstep_params_match_oracle() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let path = format!("{}/../../fixtures/footstep/params.json", manifest_dir);
    if !Path::new(&path).exists() {
        eprintln!("Fixture {} not found — skipping", path);
        return;
    }

    let json_text = fs::read_to_string(&path).expect("readable params.json");
    let oracle: HashMap<String, HashMap<String, HashMap<String, serde_json::Value>>> =
        serde_json::from_str(&json_text).expect("valid params json");

    for (terrain, tid) in TERRAINS {
        let tid_str = tid.to_string();
        let terrain_map = oracle.get(&tid_str).expect("terrain in fixture");
        for seed in SEEDS {
            let seed_str = seed.to_string();
            let params = terrain_map.get(&seed_str).expect("seed in fixture");
            let sound = FootstepSound {
                terrain,
                ..FootstepSound::default()
            };

            if let Some(v) = params.get("masterVolume").and_then(|v| v.as_f64()) {
                assert!((sound.master_volume - v).abs() < 1e-9);
            }
            if let Some(v) = params.get("heel").and_then(|v| v.as_f64()) {
                assert!((sound.heel - v).abs() < 1e-9);
            }
            if let Some(v) = params.get("roll").and_then(|v| v.as_f64()) {
                assert!((sound.roll - v).abs() < 1e-9);
            }
            if let Some(v) = params.get("ball").and_then(|v| v.as_f64()) {
                assert!((sound.ball - v).abs() < 1e-9);
            }
            if let Some(v) = params.get("swiftness").and_then(|v| v.as_f64()) {
                assert!((sound.swiftness - v).abs() < 1e-9);
            }
        }
    }
}
