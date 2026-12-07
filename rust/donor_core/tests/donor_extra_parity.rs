use donor_core::parse::donor_extra::{gender_hint, is_multi_person, is_plural_title, rahim_suffix};
use serde::Deserialize;

#[derive(Deserialize)]
struct BoolCase { s: String, v: bool }
#[derive(Deserialize)]
struct GCase { a: String, b: String, v: String }
#[derive(Deserialize)]
struct RCase { kind: String, s: String, v: String }
#[derive(Deserialize)]
struct Fixtures {
    multi: Vec<BoolCase>,
    multi_no_rel: Vec<BoolCase>,
    plural: Vec<BoolCase>,
    gender: Vec<GCase>,
    rahim: Vec<RCase>,
}

#[test]
fn donor_extra_matches_python() {
    let f: Fixtures = serde_json::from_str(include_str!("fixtures/donor_extra.json")).unwrap();
    let mut bad = 0;
    for c in &f.multi {
        let got = is_multi_person(&c.s, true);
        if got != c.v { bad += 1; eprintln!("multi {:?} want {} got {}", c.s, c.v, got); }
    }
    for c in &f.multi_no_rel {
        let got = is_multi_person(&c.s, false);
        if got != c.v { bad += 1; eprintln!("multi_nr {:?} want {} got {}", c.s, c.v, got); }
    }
    for c in &f.plural {
        let got = is_plural_title(&c.s);
        if got != c.v { bad += 1; eprintln!("plural {:?} want {} got {}", c.s, c.v, got); }
    }
    for c in &f.gender {
        let got = gender_hint(&c.a, &c.b);
        if got != c.v { bad += 1; eprintln!("gender {:?} {:?} want {:?} got {:?}", c.a, c.b, c.v, got); }
    }
    for c in &f.rahim {
        let got = rahim_suffix(&c.kind, &c.s);
        if got != c.v { bad += 1; eprintln!("rahim {:?} {:?} want {:?} got {:?}", c.kind, c.s, c.v, got); }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}
