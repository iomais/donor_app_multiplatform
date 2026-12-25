//! «صك» في سطر المتبرع: العدد يتقرأ ويتشال من الاسم، ومفيش أي قيمة افتراضية.

use serde_json::Value;

fn parse(text: &str) -> Vec<Value> {
    donor_core::parse_whatsapp_with_options_mem(text, &serde_json::json!({}), &serde_json::json!({}))
}

fn donors(rec: &Value) -> Vec<(String, String, String, String)> {
    rec["donors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["title1"].as_str().unwrap_or("").to_string(),
                d["profession"].as_str().unwrap_or("").to_string(),
                d["name"].as_str().unwrap_or("").to_string(),
                d["sook"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect()
}

const START: &str = "1️⃣ خروف صدقة بالإطعام عن:\n";

#[test]
fn sok_number_after_name_with_dash() {
    let out = parse(&format!("{START}الحاج/ محمد - ٢ صك\n"));
    assert_eq!(out.len(), 1, "{out:?}");
    let d = donors(&out[0]);
    assert_eq!(d[0].3, "2");
    assert_eq!(d[0].2, "محمد");
    assert_eq!(d[0].1, "الحاج");
}

#[test]
fn sok_word_before_name() {
    let out = parse(&format!("{START}صك واحد / الحاج محمد\n"));
    let d = donors(&out[0]);
    assert_eq!(d[0].3, "1");
    assert_eq!(d[0].2, "محمد");
    assert_eq!(d[0].1, "الحاج");
}

#[test]
fn sok_dual_after_name() {
    let out = parse(&format!("{START}الحاج محمد صكين\n"));
    let d = donors(&out[0]);
    assert_eq!(d[0].3, "2");
    assert_eq!(d[0].2, "محمد");
}

#[test]
fn sok_plural_with_digit_before() {
    let out = parse(&format!("{START}٣ صكوك / أحمد علي\n"));
    let d = donors(&out[0]);
    assert_eq!(d[0].3, "3");
    assert_eq!(d[0].2, "أحمد علي");
}

#[test]
fn each_donor_keeps_his_own_count() {
    let text =
        format!("{START}الحاج/ محمد - ٢ صك\n2️⃣ خروف صدقة بالإطعام عن:\nعلي حسن صك واحد\n");
    let out = parse(&text);
    assert_eq!(out.len(), 2, "{out:?}");
    assert_eq!(donors(&out[0])[0].3, "2");
    assert_eq!(donors(&out[1])[0].3, "1");
    assert_eq!(donors(&out[1])[0].2, "علي حسن");
}

#[test]
fn no_mention_stays_empty() {
    let out = parse(&format!("{START}الحاج/ محمد\n"));
    let d = donors(&out[0]);
    assert_eq!(d[0].3, "");
    assert_eq!(d[0].2, "محمد");
}

#[test]
fn sok_is_not_part_of_the_name() {
    for line in ["الحاج محمد صك", "صك / الحاج محمد", "الحاج محمد - ٤ صك"] {
        let out = parse(&format!("{START}{line}\n"));
        let d = donors(&out[0]);
        assert!(!d[0].2.contains("صك"), "{line} -> {d:?}");
        assert!(!d[0].1.contains("صك"), "{line} -> {d:?}");
    }
}
