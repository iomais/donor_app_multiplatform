//! مقارنة محلّل سطر المتبرع بمخرجات البرنامج الأصلي.

use donor_core::parse::donor::parse_donor_text;

/// ذاكرة الأسماء من الملف المولّد (نفس اللي بيتشحن جنب الـexe).
fn generated_memory() -> donor_core::parse::record::Memory {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/generated_gender_by_name.json");
    let raw = std::fs::read_to_string(path).expect("generated_gender_by_name.json");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
    donor_core::memory_from_json(&value)
}


#[test]
fn donor_text_matches_python() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/donor_text.json"
    ))
    .expect("fixtures/donor_text.json");
    let data: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let mut fails = Vec::new();
    let mut checked = 0;
    for case in data["cases"].as_array().expect("cases") {
        if case.get("error").is_some() {
            continue;
        }
        let input = case["input"].as_str().unwrap();
        let want = &case["out"];
        let got = parse_donor_text(input, &generated_memory());
        checked += 1;
        let pairs = [
            ("t1", got.t1.clone(), want["t1"].as_str().unwrap_or("")),
            ("t2", got.t2.clone(), want["t2"].as_str().unwrap_or("")),
            ("name", got.name.clone(), want["name"].as_str().unwrap_or("")),
            ("rahma", got.rahma.clone(), want["rahma"].as_str().unwrap_or("")),
            ("rahma_pron", got.rahma_pron.clone(), want["rahma_pron"].as_str().unwrap_or("")),
            ("marhoum", got.marhoum.clone(), want["marhoum"].as_str().unwrap_or("")),
        ];
        for (field, g, w) in pairs {
            if g != w {
                fails.push(format!("{input:?} {field}: {g:?} != {w:?}"));
            }
        }
        if got.from_tail != want["from_tail"].as_bool().unwrap_or(false) {
            fails.push(format!("{input:?} from_tail: {} != {}", got.from_tail, want["from_tail"]));
        }
    }
    let total = checked;
    let bad_inputs = fails.iter().filter(|f| f.contains(" t1:")).count();
    assert!(
        fails.is_empty(),
        "{} اختلافات في {} حالة ({} حالة فيها اختلاف في اللقب الأول):\n{}",
        fails.len(),
        total,
        bad_inputs,
        fails.join("\n")
    );
}
