use donor_core::parse::notes;
use serde::Deserialize;

#[derive(Deserialize)]
struct DetailCase { s: String, have: bool, v: bool }
#[derive(Deserialize)]
struct BoolCase { s: String, v: bool }
#[derive(Deserialize)]
struct LeftCase { s: String, note: String, intent: String }
#[derive(Deserialize)]
struct Fixtures {
    detail: Vec<DetailCase>,
    paren: Vec<BoolCase>,
    sentence: Vec<BoolCase>,
    leftover: Vec<LeftCase>,
}

#[test]
fn notes_match_python() {
    let raw = include_str!("fixtures/notes.json");
    let f: Fixtures = serde_json::from_str(raw).unwrap();
    let mut bad = 0;
    for c in &f.detail {
        let got = notes::is_detail_line(&c.s, c.have);
        if got != c.v {
            bad += 1;
            eprintln!("detail {:?} have={} want {} got {}", c.s, c.have, c.v, got);
        }
    }
    for c in &f.paren {
        let got = notes::is_paren_note(&c.s);
        if got != c.v {
            bad += 1;
            eprintln!("paren {:?} want {} got {}", c.s, c.v, got);
        }
    }
    for c in &f.sentence {
        let got = notes::looks_like_sentence(&c.s);
        if got != c.v {
            bad += 1;
            eprintln!("sent {:?} want {} got {}", c.s, c.v, got);
        }
    }
    for c in &f.leftover {
        let (n, i) = notes::process_start_leftover(&c.s);
        if n != c.note || i != c.intent {
            bad += 1;
            eprintln!("left {:?} want ({:?},{:?}) got ({:?},{:?})", c.s, c.note, c.intent, n, i);
        }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}
