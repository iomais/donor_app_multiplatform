//! مقارنة دوال تجهيز الأسطر بمخرجات البرنامج الأصلي.

use donor_core::parse::block::{find_cut, join_late_purpose, join_split_start};

#[test]
fn block_helpers_match_python() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/block.json"
    ))
    .expect("fixtures/block.json");
    let data: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let mut fails = Vec::new();
    for case in data["cases"].as_array().expect("cases") {
        let lines: Vec<String> = case["lines"].as_array().unwrap().iter()
            .map(|v| v.as_str().unwrap().to_string()).collect();
        let want_split: Vec<String> = case["join_split_start"].as_array().unwrap().iter()
            .map(|v| v.as_str().unwrap().to_string()).collect();
        let got_split = join_split_start(&lines);
        if got_split != want_split {
            fails.push(format!("join_split_start({lines:?}): {got_split:?} != {want_split:?}"));
        }
        let want_late: Vec<String> = case["join_late_purpose"].as_array().unwrap().iter()
            .map(|v| v.as_str().unwrap().to_string()).collect();
        let got_late = join_late_purpose(&lines);
        if got_late != want_late {
            fails.push(format!("join_late_purpose({lines:?}): {got_late:?} != {want_late:?}"));
        }
    }
    for case in data["cut"].as_array().expect("cut") {
        let seg: Vec<String> = case["seg"].as_array().unwrap().iter()
            .map(|v| v.as_str().unwrap().to_string()).collect();
        let want = case["cut"].as_u64().unwrap() as usize;
        let got = find_cut(&seg);
        if got != want {
            fails.push(format!("find_cut({seg:?}): {got} != {want}"));
        }
    }
    assert!(fails.is_empty(), "{} اختلافات:\n{}", fails.len(), fails.join("\n"));
}
