use donor_core::parse::donor_lines::{
    child_hint, child_paren_to_title, is_deceased_t1, split_comma_and, split_dua_tail,
    split_marhoum_and,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct DuaCase { s: String, head: String, tail: String }
#[derive(Deserialize)]
struct VecCase { s: String, v: Vec<String> }
#[derive(Deserialize)]
struct StrCase { s: String, v: String }
#[derive(Deserialize)]
struct BoolCase { s: String, v: bool }
#[derive(Deserialize)]
struct Fixtures {
    dua: Vec<DuaCase>,
    comma: Vec<VecCase>,
    marh: Vec<VecCase>,
    paren: Vec<StrCase>,
    t1: Vec<BoolCase>,
    hint: Vec<StrCase>,
}

#[test]
fn lines_match_python() {
    let f: Fixtures = serde_json::from_str(include_str!("fixtures/lines.json")).unwrap();
    let mut bad = 0;
    for c in &f.dua {
        let (h, t) = split_dua_tail(&c.s);
        if h != c.head || t != c.tail { bad += 1; eprintln!("dua {:?} want ({:?},{:?}) got ({:?},{:?})", c.s, c.head, c.tail, h, t); }
    }
    for c in &f.comma {
        let got = split_comma_and(&c.s);
        if got != c.v { bad += 1; eprintln!("comma {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.marh {
        let got = split_marhoum_and(&c.s);
        if got != c.v { bad += 1; eprintln!("marh {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.paren {
        let got = child_paren_to_title(&c.s);
        if got != c.v { bad += 1; eprintln!("paren {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    for c in &f.t1 {
        let got = is_deceased_t1(&c.s);
        if got != c.v { bad += 1; eprintln!("t1 {:?} want {} got {}", c.s, c.v, got); }
    }
    for c in &f.hint {
        let got = child_hint(&c.s);
        if got != c.v { bad += 1; eprintln!("hint {:?} want {:?} got {:?}", c.s, c.v, got); }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}
