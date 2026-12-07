use donor_core::parse::record::{
    apply_deceased_policy, deceased_kind, drop_redundant_rahma, split_desc_titles, Donor,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct KindCase { s: String, v: String }
#[derive(Deserialize)]
struct Snap { name: String, title1: String, title2: String, st: String }
#[derive(Deserialize)]
struct Case { r#in: Vec<Snap>, out: Vec<Snap>, #[serde(default)] flags: Vec<String> }
#[derive(Deserialize)]
struct Fixtures {
    kind: Vec<KindCase>,
    split: Vec<Case>,
    policy: Vec<Case>,
    rahma: Vec<Case>,
}

fn to_donors(v: &[Snap]) -> Vec<Donor> {
    v.iter()
        .map(|s| Donor {
            name: s.name.clone(),
            title1: s.title1.clone(),
            title2: s.title2.clone(),
            st: s.st.clone(),
            ..Default::default()
        })
        .collect()
}

fn snap(v: &[Donor]) -> Vec<(String, String, String, String)> {
    v.iter()
        .map(|d| (d.name.clone(), d.title1.clone(), d.title2.clone(), d.st.clone()))
        .collect()
}

fn want(v: &[Snap]) -> Vec<(String, String, String, String)> {
    v.iter()
        .map(|s| (s.name.clone(), s.title1.clone(), s.title2.clone(), s.st.clone()))
        .collect()
}

#[test]
fn record_helpers_match_python() {
    let f: Fixtures = serde_json::from_str(include_str!("fixtures/record.json")).unwrap();
    let mut bad = 0;
    for c in &f.kind {
        let got = deceased_kind(&c.s);
        if got != c.v { bad += 1; eprintln!("kind {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.split {
        let mut ds = to_donors(&c.r#in);
        split_desc_titles(&mut ds);
        if snap(&ds) != want(&c.out) { bad += 1; eprintln!("split {:?}\n want {:?}\n got  {:?}", c.r#in.len(), want(&c.out), snap(&ds)); }
    }
    for c in &f.policy {
        let mut ds = to_donors(&c.r#in);
        let mut flags: Vec<String> = Vec::new();
        apply_deceased_policy(&mut ds, &mut flags);
        if snap(&ds) != want(&c.out) || flags != c.flags {
            bad += 1;
            eprintln!("policy want ({:?},{:?}) got ({:?},{:?})", want(&c.out), c.flags, snap(&ds), flags);
        }
    }
    for c in &f.rahma {
        let mut ds = to_donors(&c.r#in);
        drop_redundant_rahma(&mut ds);
        if snap(&ds) != want(&c.out) { bad += 1; eprintln!("rahma want {:?} got {:?}", want(&c.out), snap(&ds)); }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}
