//! مقارنة محلّل سطر البداية بمخرجات البرنامج الأصلي.

use donor_core::parse::start::parse_start;

#[test]
fn start_line_matches_python() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/start_line.json"
    ))
    .expect("fixtures/start_line.json");
    let data: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let mut fails = Vec::new();
    for case in data["cases"].as_array().expect("cases") {
        let input = case["input"].as_str().unwrap();
        let want = &case["out"];
        let got = parse_start(input);
        let want_purposes: Vec<String> = want["purposes"].as_array().unwrap().iter()
            .map(|v| v.as_str().unwrap().to_string()).collect();
        let checks = [
            ("count", got.count.to_string(), want["count"].to_string()),
            ("animal", got.animal.clone(), want["animal"].as_str().unwrap_or("").to_string()),
            ("purposes", got.purposes.join(","), want_purposes.join(",")),
            ("intention", got.intention.clone(), want["intention"].as_str().unwrap_or("").to_string()),
            ("rest", got.rest.clone(), want["rest"].as_str().unwrap_or("").to_string()),
            ("leftover", got.leftover.clone(), want["leftover"].as_str().unwrap_or("").to_string()),
            ("open", got.open.to_string(), want["open"].to_string()),
            ("fida", got.fida.to_string(), want["fida"].to_string()),
            ("eat_default", got.eat_default.to_string(), want["eat_default"].to_string()),
            ("animal_defaulted", got.animal_defaulted.to_string(), want["animal_defaulted"].to_string()),
        ];
        for (field, g, w) in checks {
            if g != w {
                fails.push(format!("{input:?} {field}: {g:?} != {w:?}"));
            }
        }
    }
    assert!(fails.is_empty(), "{} اختلافات:\n{}", fails.len(), fails.join("\n"));
}
