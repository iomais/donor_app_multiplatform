use donor_core::parse::intent as it;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Deserialize)]
struct StrCase { s: String, v: String }
#[derive(Deserialize)]
struct BoolCase { s: String, v: bool }
#[derive(Deserialize)]
struct VecCase { s: String, v: Vec<String> }
#[derive(Deserialize)]
struct CanonCase { s: String, first: bool, v: String, gone: String }
#[derive(Deserialize)]
struct PreCase { lines: Vec<String>, cat: String, coop: String, used: Vec<usize> }

#[derive(Deserialize)]
struct Fixtures {
    fix: Vec<StrCase>,
    canon: Vec<CanonCase>,
    dua: Vec<VecCase>,
    dua_text: Vec<BoolCase>,
    recip: Vec<StrCase>,
    intline: Vec<BoolCase>,
    split: Vec<VecCase>,
    clean: Vec<StrCase>,
    thanks: Vec<StrCase>,
    loc: Vec<BoolCase>,
    pre: Vec<PreCase>,
}

fn norm_s(s: &str) -> String {
    donor_core::parse::text::norm(s)
}

#[test]
fn intent_matches_python() {
    let f: Fixtures = serde_json::from_str(include_str!("fixtures/intent.json")).unwrap();
    let mut bad = 0;
    for c in &f.fix {
        let got = it::fix_intention(&c.s);
        if got != c.v { bad += 1; eprintln!("fix {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.canon {
        let (a, b) = it::canon_intention_item(&c.s, c.first);
        if a != c.v || b != c.gone { bad += 1; eprintln!("canon {:?} first={} want ({:?},{:?}) got ({:?},{:?})", c.s, c.first, c.v, c.gone, a, b); }
    }
    for c in &f.dua {
        let got = it::pick_dua_intentions(&norm_s(&c.s));
        if got != c.v { bad += 1; eprintln!("dua {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.dua_text {
        let got = it::is_dua_text(&c.s);
        if got != c.v { bad += 1; eprintln!("dua_text {:?} want {} got {}", c.s, c.v, got); }
    }
    for c in &f.recip {
        let got = it::strip_recipient(&c.s);
        if got != c.v { bad += 1; eprintln!("recip {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.intline {
        let got = it::is_intention_line(&c.s);
        if got != c.v { bad += 1; eprintln!("intline {:?} want {} got {}", c.s, c.v, got); }
    }
    for c in &f.split {
        let got = it::split_intentions(&c.s);
        if got != c.v { bad += 1; eprintln!("split {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.clean {
        let got = it::clean_intention_clause(&c.s);
        if got != c.v { bad += 1; eprintln!("clean {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.thanks {
        let got = it::thanks_intention(&c.s);
        if got != c.v { bad += 1; eprintln!("thanks {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.loc {
        let got = it::is_location_line(&c.s);
        if got != c.v { bad += 1; eprintln!("loc {:?} want {} got {}", c.s, c.v, got); }
    }
    for c in &f.pre {
        let (cat, coop, used) = it::resolve_pre(&c.lines);
        let got: HashSet<usize> = used.into_iter().collect();
        let want: HashSet<usize> = c.used.iter().copied().collect();
        if cat != c.cat || coop != c.coop || got != want {
            bad += 1;
            eprintln!("pre {:?} want ({:?},{:?},{:?}) got ({:?},{:?},{:?})", c.lines, c.cat, c.coop, c.used, cat, coop, got);
        }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}
