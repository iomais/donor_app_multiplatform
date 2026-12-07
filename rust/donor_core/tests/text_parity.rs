//! مقارنة طبقة النص بمخرجات البرنامج الأصلي (بايثون) حالة بحالة.

use donor_core::parse::text::{cmp_text, norm, norm_ar};

#[test]
fn text_layer_matches_python() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/text.json"
    ))
    .expect("fixtures/text.json");
    let data: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let cases = data["cases"].as_array().expect("cases");
    let mut fails = Vec::new();
    for case in cases {
        let input = case["input"].as_str().unwrap();
        let want_norm = case["norm"].as_str().unwrap();
        let want_ar = case["norm_ar"].as_str().unwrap();
        let want_cmp = case["cmp"].as_str().unwrap();
        if norm(input) != want_norm {
            fails.push(format!("norm({input:?}): {:?} != {want_norm:?}", norm(input)));
        }
        if norm_ar(input) != want_ar {
            fails.push(format!("norm_ar({input:?}): {:?} != {want_ar:?}", norm_ar(input)));
        }
        if cmp_text(input) != want_cmp {
            fails.push(format!("cmp({input:?}): {:?} != {want_cmp:?}", cmp_text(input)));
        }
    }
    assert!(fails.is_empty(), "{} حالات مختلفة:\n{}", fails.len(), fails.join("\n"));
}
