//! Verifies every template reproduces pfxr's exact parameter draws.

use rfxr::pfxr::{sound_from_template, Sound, Template};

use std::collections::BTreeMap;

/// template name -> seed -> field name -> value
type Fixture = BTreeMap<String, BTreeMap<u32, BTreeMap<String, f64>>>;

fn load_fixture() -> Fixture {
    let raw = include_str!("../../../fixtures/pfxr/params.json");
    serde_json::from_str(raw).expect("fixture is valid JSON")
}

#[test]
fn every_template_matches_the_pfxr_oracle() {
    let fixture = load_fixture();
    let mut checked = 0;

    for template in Template::ALL {
        let by_seed = fixture
            .get(template.name())
            .unwrap_or_else(|| panic!("fixture missing template {}", template.name()));

        for (&seed, expected) in by_seed {
            let got = sound_from_template(template, seed);
            for (i, field) in Sound::FIELDS.iter().enumerate() {
                let want = expected
                    .get(field.name)
                    .unwrap_or_else(|| panic!("fixture missing field {}", field.name));
                let have = got.get(i);
                assert!(
                    (have - want).abs() < 1e-9,
                    "{} seed {} field {}: rust {} != js {}",
                    template.name(),
                    seed,
                    field.name,
                    have,
                    want
                );
                checked += 1;
            }
        }
    }

    assert_eq!(checked, 11 * 7 * 22, "unexpected fixture coverage");
}
