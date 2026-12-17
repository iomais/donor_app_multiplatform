use donor_core::parse::all::parse_all;
use donor_core::parse::record::Memory;
use donor_core::parse::settings::ParseSettings;
use serde::Deserialize;

// ملاحظة: الـfixture ده اتولد من البايثون من غير أسماء في الذاكرة، فبنشتغل
// بذاكرة فاضية زي ما كان.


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
}

#[derive(Deserialize)]
struct Rec {
    #[serde(default)]
    no: i64,
    #[serde(default)]
    animal: String,
    #[serde(default)]
    purpose: String,
    #[serde(default)]
    quantity: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    coop: String,
    #[serde(default)]
    intention: String,
    #[serde(default)]
    notes: Vec<String>,
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    donors: Vec<DSnap>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    input: String,
    ignored: usize,
    records: Vec<Rec>,
    excluded: Vec<Rec>,
}

#[derive(Deserialize)]
struct Doc {
    cases: Vec<Case>,
}

fn jrec(r: &donor_core::parse::all::Record) -> serde_json::Value {
    serde_json::json!({
        "no": r.no, "animal": r.animal, "purpose": r.purpose, "quantity": r.quantity,
        "category": r.category, "coop": r.coop, "intention": r.intention,
        "notes": r.notes, "flags": strip_new_flags(&r.flags),
        "donors": r.donors.iter().map(|d| serde_json::json!({
            "title1": d.title1, "title2": d.title2, "name": d.name,
            "gender": d.gender, "hint": d.hint,
        })).collect::<Vec<_>>(),
    })
}

fn wrec(r: &Rec) -> serde_json::Value {
    serde_json::json!({
        "no": r.no, "animal": r.animal, "purpose": r.purpose, "quantity": r.quantity,
        "category": r.category, "coop": r.coop, "intention": r.intention,
        "notes": r.notes, "flags": r.flags,
        "donors": r.donors.iter().map(|d| serde_json::json!({
            "title1": d.title1, "title2": d.title2, "name": d.name,
            "gender": d.gender, "hint": d.hint,
        })).collect::<Vec<_>>(),
    })
}

#[test]
fn parse_all_matches_python() {
    let doc: Doc = serde_json::from_str(include_str!("fixtures/parse_all.json")).expect("fixture");
    let settings = ParseSettings::default();
    let mem = Memory::default();
    let mut fails = Vec::new();
    for c in doc.cases.iter() {
        let got = parse_all(&c.input, 1, &settings, &mem);
        let g: Vec<serde_json::Value> = got.records.iter().map(jrec).collect();
        let w: Vec<serde_json::Value> = c.records.iter().map(wrec).collect();
        let gx: Vec<serde_json::Value> = got
            .excluded
            .iter()
            .map(|r| serde_json::json!({"animal": r.animal, "purpose": r.purpose, "flags": strip_new_flags(&r.flags)}))
            .collect();
        let wx: Vec<serde_json::Value> = c
            .excluded
            .iter()
            .map(|r| serde_json::json!({"animal": r.animal, "purpose": r.purpose, "flags": r.flags}))
            .collect();
        if g != w || gx != wx || got.ignored != c.ignored {
            fails.push(format!(
                "case {}\n  records got {} want {}\n  excluded got {} want {}\n  ignored got {} want {}\n  got_rec {}\n  want_rec {}\n  got_exc {}\n  want_exc {}",
                c.name, g.len(), w.len(), gx.len(), wx.len(), got.ignored, c.ignored,
                serde_json::to_string(&g).unwrap(), serde_json::to_string(&w).unwrap(),
                serde_json::to_string(&gx).unwrap(), serde_json::to_string(&wx).unwrap()
            ));
        }
    }
    assert!(fails.is_empty(), "{} mismatches:\n{}", fails.len(), fails.join("\n"));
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
