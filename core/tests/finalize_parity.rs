use donor_core::parse::record::{finalize_record_donors, Corrections, Donor, Memory};
use donor_core::parse::start::StartLine;
use serde::Deserialize;

#[derive(Deserialize)]
struct DSnap {
    name: String,
    title1: String,
    title2: String,
    #[serde(default)]
    intention: String,
    #[serde(default)]
    rahma: String,
}
#[derive(Deserialize)]
struct St {
    #[serde(default)]
    purposes: Vec<String>,
    #[serde(default)]
    animal: String,
    #[serde(default)]
    animal_defaulted: bool,
}
#[derive(Deserialize)]
struct Case {
    donors: Vec<DSnap>,
    notes: Vec<String>,
    name_tails: Vec<String>,
    intention: String,
    st: St,
    out_donors: Vec<DSnap>,
    out_notes: Vec<String>,
    flags: Vec<String>,
}

fn conv(v: &[DSnap]) -> Vec<Donor> {
    v.iter()
        .map(|d| Donor {
            name: d.name.clone(),
            title1: d.title1.clone(),
            title2: d.title2.clone(),
            intention: d.intention.clone(),
            rahma_title: d.rahma.clone(),
            ..Default::default()
        })
        .collect()
}

fn snap(v: &[Donor]) -> Vec<(String, String, String, String, String)> {
    v.iter()
        .map(|d| {
            (
                d.name.clone(),
                d.title1.clone(),
                d.title2.clone(),
                d.intention.clone(),
                d.rahma_title.clone(),
            )
        })
        .collect()
}

#[test]
fn finalize_matches_python() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("fixtures/finalize.json")).unwrap();
    let mem = Memory { females: vec!["نورا".into()], males: vec!["مصطفى".into()], ..Default::default() };
    let mut bad = 0;
    for (i, c) in cases.iter().enumerate() {
        let mut donors = conv(&c.donors);
        let mut notes = c.notes.clone();
        let mut flags: Vec<String> = Vec::new();
        let mut corr = Corrections::default();
        let st = StartLine {
            purposes: c.st.purposes.clone(),
            animal: c.st.animal.clone(),
            animal_defaulted: c.st.animal_defaulted,
            ..Default::default()
        };
        let mut intention = c.intention.clone();
        finalize_record_donors(
            &mut donors,
            &mut notes,
            &mut flags,
            &c.name_tails,
            &mut intention,
            &st,
            &mem,
            &mut corr,
        );
        let want: Vec<(String, String, String, String, String)> = c
            .out_donors
            .iter()
            .map(|d| (d.name.clone(), d.title1.clone(), d.title2.clone(), d.intention.clone(), d.rahma.clone()))
            .collect();
        let flags = strip_new_flags(&flags);
        if snap(&donors) != want || notes != c.out_notes || flags != c.flags {
            bad += 1;
            eprintln!(
                "case {} want ({:?},{:?},{:?})\n        got ({:?},{:?},{:?})",
                i, want, c.out_notes, c.flags, snap(&donors), notes, flags
            );
        }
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
