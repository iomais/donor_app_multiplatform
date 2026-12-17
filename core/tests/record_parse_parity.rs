use donor_core::parse::record::Memory;
use donor_core::parse::record_parse::parse_record;
use donor_core::parse::settings::ParseSettings;
use serde::Deserialize;

/// ذاكرة الأسماء من الملف المولّد (نفس اللي بيتشحن جنب الـexe).
fn generated_memory() -> donor_core::parse::record::Memory {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/generated_gender_by_name.json");
    let raw = std::fs::read_to_string(path).expect("generated_gender_by_name.json");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
    donor_core::memory_from_json(&value)
}


#[derive(Deserialize)]
struct DSnap {
    #[serde(default)]
    title1: String,
    #[serde(default)]
    title2: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    gender: String,
    #[serde(default)]
    hint: String,
    #[serde(default)]
    intention: String,
}

#[derive(Deserialize)]
struct Expect {
    category: String,
    coop: String,
    quantity: String,
    animal: String,
    purpose: String,
    intention: String,
    donors: Vec<DSnap>,
    notes: Vec<String>,
    flags: Vec<String>,
}

#[derive(Deserialize)]
struct Case {
    pre_lines: Vec<String>,
    start_line: String,
    post_lines: Vec<String>,
    expect: Expect,
}

#[derive(Deserialize)]
struct Doc {
    cases: Vec<Case>,
}

#[test]
fn record_parse_matches_python() {
    let doc: Doc = serde_json::from_str(include_str!("fixtures/record_parse.json")).expect("fixture");
    let settings = ParseSettings::default();
    let mem = generated_memory();
    let mut fails = Vec::new();
    for (i, c) in doc.cases.iter().enumerate() {
        let got = parse_record(&c.pre_lines, &c.start_line, &c.post_lines, &settings, &mem);
        let gd: Vec<serde_json::Value> = got
            .donors
            .iter()
            .map(|d| {
                serde_json::json!({
                    "title1": d.title1, "title2": d.title2, "name": d.name,
                    "gender": d.gender, "hint": d.hint, "intention": d.intention,
                })
            })
            .collect();
        let wd: Vec<serde_json::Value> = c
            .expect
            .donors
            .iter()
            .map(|d| {
                serde_json::json!({
                    "title1": d.title1, "title2": d.title2, "name": d.name,
                    "gender": d.gender, "hint": d.hint, "intention": d.intention,
                })
            })
            .collect();
        let got_j = serde_json::json!({
            "category": got.category, "coop": got.coop, "quantity": got.quantity,
            "animal": got.animal, "purpose": got.purpose, "intention": got.intention,
            "donors": gd, "notes": got.notes, "flags": strip_new_flags(&got.flags),
        });
        let want_j = serde_json::json!({
            "category": c.expect.category, "coop": c.expect.coop, "quantity": c.expect.quantity,
            "animal": c.expect.animal, "purpose": c.expect.purpose, "intention": c.expect.intention,
            "donors": wd, "notes": c.expect.notes, "flags": c.expect.flags,
        });
        if got_j != want_j {
            fails.push(format!(
                "case {i} start={:?}\n  got  {}\n  want {}",
                c.start_line, got_j, want_j
            ));
        }
    }
    assert!(fails.is_empty(), "{} mismatches:\n{}", fails.len(), fails.join("\n\n"));
}

/// تنبيهات المراجعة اللي اتضافت بعد النسخة الأصلية (مش في فيكستشر البايثون):
/// الوكيل من الباتش/الافتراضي، النوع من قايمة الأسماء، والعدد الافتراضي.
fn is_new_review_flag(f: &str) -> bool {
    (f.starts_with("النوع «") && f.contains("قايمة الأسماء"))
        || f.starts_with("مفيش ترويسة وكيل")
        || (f.starts_with("الوكيل «") && f.contains("اختيار الباتش"))
        || f.starts_with("العدد مش متقرأ")
}

fn strip_new_flags(flags: &[String]) -> Vec<String> {
    flags.iter().filter(|f| !is_new_review_flag(f)).cloned().collect()
}
