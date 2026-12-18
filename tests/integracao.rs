use ara1447::{build_model, chart_svg, demo_model, json_number, model_json, page};

#[test]
fn earth_is_a_marble_next_to_a_metre_sun() {
    let m = demo_model();
    let earth = m.rows.iter().find(|r| r.name == "Earth").unwrap();
    assert!((earth.model_diameter_cm - 0.915).abs() < 0.01, "{}", earth.model_diameter_cm);
    assert!((earth.model_distance_m - 107.4).abs() < 0.5, "{}", earth.model_distance_m);
}

#[test]
fn neptune_walk_and_field_fit() {
    let m = demo_model();
    assert!((m.total_walk_m - 3230.0).abs() < 15.0, "{}", m.total_walk_m);
    assert_eq!(m.fits_field, Some(true));
    let small = build_model(100.0, Some(1000.0)).unwrap();
    assert_eq!(small.fits_field, Some(false));
}

#[test]
fn doubling_sun_doubles_everything() {
    let a = build_model(50.0, None).unwrap();
    let b = build_model(100.0, None).unwrap();
    assert!((b.total_walk_m - 2.0 * a.total_walk_m).abs() < 1e-6);
    assert!((b.rows[4].model_diameter_cm - 2.0 * a.rows[4].model_diameter_cm).abs() < 1e-9);
}

#[test]
fn walks_sum_to_total_and_order_holds() {
    let m = demo_model();
    let sum: f64 = m.rows.iter().map(|r| r.walk_from_previous_m).sum();
    assert!((sum - m.total_walk_m).abs() < 1e-6);
    for w in m.rows.windows(2) {
        assert!(w[1].model_distance_m > w[0].model_distance_m);
    }
}

#[test]
fn invalid_inputs_rejected() {
    assert!(build_model(0.0, None).is_err());
    assert!(build_model(-5.0, None).is_err());
    assert!(build_model(100.0, Some(0.0)).is_err());
}

#[test]
fn json_roundtrip_fields() {
    assert_eq!(json_number("{\"sun_diameter_cm\": 25, \"field_m\": 800}", "sun_diameter_cm"), Some(25.0));
    assert_eq!(json_number("{\"sun_diameter_cm\": 25}", "field_m"), None);
    let json = model_json(&demo_model());
    assert!(json.contains("\"name\":\"Neptune\""));
    assert!(json.contains("\"fits_field\":true"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Neptune"));
}

fn i18n_keys(lang: &str) -> Vec<String> {
    let html = page();
    let start = html.find(&format!("\"{lang}\":{{")).unwrap() + lang.len() + 4;
    let block = &html[start..html[start..].find('}').unwrap() + start];
    let mut keys: Vec<String> = block.split('"').skip(1).step_by(4).map(|s| s.to_string()).collect();
    keys.sort();
    keys
}

#[test]
fn trilingual_dictionaries_match() {
    let en = i18n_keys("en");
    assert!(en.len() > 12, "{en:?}");
    assert_eq!(en, i18n_keys("pt"));
    assert_eq!(en, i18n_keys("es"));
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1447-lang\")", "||\"en\""] {
        assert!(page().contains(marker), "{marker}");
    }
}

#[test]
fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{name}")).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{name} missing link to {other}");
        }
    }
}
