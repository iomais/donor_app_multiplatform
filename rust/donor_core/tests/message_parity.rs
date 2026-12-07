//! مقارنة طبقة الرسائل (تنظيف، تقطيع، فلترة تعليقات) بمخرجات البرنامج الأصلي.

use donor_core::parse::message::{clean_text, drop_chatter, split_messages};

#[test]
fn message_layer_matches_python() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/message.json"
    ))
    .expect("fixtures/message.json");
    let data: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let mut fails = Vec::new();
    for case in data["cases"].as_array().expect("cases") {
        let input = case["input"].as_str().unwrap();
        let want_clean = case["clean"].as_str().unwrap();
        let got_clean = clean_text(input);
        if got_clean != want_clean {
            fails.push(format!("clean({input:?}):\n  got  {got_clean:?}\n  want {want_clean:?}"));
            continue;
        }
        let want_parts: Vec<String> = case["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        let got_parts = split_messages(&got_clean);
        if got_parts != want_parts {
            fails.push(format!("split({input:?}): {got_parts:?} != {want_parts:?}"));
            continue;
        }
        for (i, block) in case["blocks"].as_array().unwrap().iter().enumerate() {
            let want: Vec<String> = block["kept"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();
            let lines: Vec<String> = got_parts[i].split('\n').map(|s| s.to_string()).collect();
            let (got, _) = drop_chatter(&lines);
            if got != want {
                fails.push(format!("chatter({input:?} block {i}): {got:?} != {want:?}"));
            }
        }
    }
    assert!(fails.is_empty(), "{} اختلافات:\n{}", fails.len(), fails.join("\n"));
}
