use donor_core::parse::record::{apply_title_agreement, first_name_key, name_gender, Donor, Memory};
use serde::Deserialize;

#[derive(Deserialize)]
struct StrCase { s: String, v: String }
#[derive(Deserialize)]
struct DIn { name: String, title1: String, title2: String }
#[derive(Deserialize)]
struct ACase { r#in: Vec<DIn>, out: Vec<DIn>, flags: Vec<String> }
#[derive(Deserialize)]
struct Fixtures { first: Vec<StrCase>, gender: Vec<StrCase>, agree: Vec<ACase> }

/// الملف المولّد (نفس اللي بيتشحن جنب الـexe) + الأسماء الخاصة بالاختبار.
fn mem() -> Memory {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/generated_gender_by_name.json");
    let raw = std::fs::read_to_string(path).expect("generated_gender_by_name.json");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let mut m = donor_core::memory_from_json(&value);
    m.females.push("نورا".into());
    m.females.push("سلمى".into());
    m.males.push("عبد الله".into());
    m.males.push("مصطفى".into());
    m
}

#[test]
fn gender_matches_python() {
    let f: Fixtures = serde_json::from_str(include_str!("fixtures/gender.json")).unwrap();
    let m = mem();
    let mut bad = 0;
    for c in &f.first {
        let got = first_name_key(&c.s);
        if got != c.v { bad += 1; eprintln!("first {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.gender {
        let got = name_gender(&m, &c.s);
        if got != c.v { bad += 1; eprintln!("gender {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.agree {
        let mut ds: Vec<Donor> = c.r#in.iter().map(|d| Donor {
            name: d.name.clone(), title1: d.title1.clone(), title2: d.title2.clone(), ..Default::default()
        }).collect();
        let mut flags: Vec<String> = Vec::new();
        apply_title_agreement(&mut ds, &mut flags, &m);
        let flags = strip_new_flags(&flags);
        let got: Vec<(String, String, String)> = ds.iter().map(|d| (d.name.clone(), d.title1.clone(), d.title2.clone())).collect();
        let want: Vec<(String, String, String)> = c.out.iter().map(|d| (d.name.clone(), d.title1.clone(), d.title2.clone())).collect();
        if got != want || flags != c.flags { bad += 1; eprintln!("agree want ({:?},{:?}) got ({:?},{:?})", want, c.flags, got, flags); }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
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
