//! Oracle parameter comparison test for bfxr.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use rfxr::bfxr::{sound_from_generator, Generator};

const SEEDS: [u32; 7] = [1, 42, 1337, 11111, 22222, 65535, 2147483647];

const GENERATOR_NAMES: [(&str, Generator); 7] = [
    ("generate_pickup_coin", Generator::PickupCoin),
    ("generate_laser_shoot", Generator::Laser),
    ("generate_explosion", Generator::Explosion),
    ("generate_powerup", Generator::Powerup),
    ("generate_hit_hurt", Generator::Hit),
    ("generate_jump", Generator::Jump),
    ("generate_blip_select", Generator::Blip),
];

#[test]
fn bfxr_generators_match_js_oracle_params() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let path = format!("{}/../../fixtures/bfxr/params.json", manifest_dir);
    if !Path::new(&path).exists() {
        eprintln!("no bfxr params fixture found — skipping");
        return;
    }

    let json_text = fs::read_to_string(&path).expect("readable params.json");
    let oracle: HashMap<String, HashMap<String, HashMap<String, serde_json::Value>>> =
        serde_json::from_str(&json_text).expect("valid params json");

    for (js_gen_name, rust_gen) in GENERATOR_NAMES {
        let gen_map = oracle.get(js_gen_name).expect("generator in fixture");
        for seed in SEEDS {
            let seed_str = seed.to_string();
            let params = gen_map.get(&seed_str).expect("seed in fixture");
            let sound = sound_from_generator(rust_gen, seed);

            // Compare key parameters
            if let Some(v) = params.get("frequency_start").and_then(|v| v.as_f64()) {
                assert!(
                    (sound.frequency_start - v).abs() < 1e-9,
                    "{} seed {}: frequency_start diff",
                    rust_gen.name(),
                    seed
                );
            }
            if let Some(v) = params.get("sustain_time").and_then(|v| v.as_f64()) {
                assert!(
                    (sound.sustain_time - v).abs() < 1e-9,
                    "{} seed {}: sustain_time diff",
                    rust_gen.name(),
                    seed
                );
            }
            if let Some(v) = params.get("decay_time").and_then(|v| v.as_f64()) {
                assert!(
                    (sound.decay_time - v).abs() < 1e-9,
                    "{} seed {}: decay_time diff",
                    rust_gen.name(),
                    seed
                );
            }
        }
    }
}
