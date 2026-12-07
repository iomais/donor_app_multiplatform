use donor_core::parse::settings::{parse_record_header, phone_key, preamble_phone_keys, Agent, ParseSettings};
use serde::Deserialize;

#[derive(Deserialize)]
struct HeaderCase { lines: Vec<String>, cat: String, coop: String, notes: Vec<String> }
#[derive(Deserialize)]
struct StrCase { s: String, v: String }
#[derive(Deserialize)]
struct LinesCase { lines: Vec<String>, v: Vec<String> }
#[derive(Deserialize)]
struct Fixtures {
    header: Vec<HeaderCase>,
    phone_key: Vec<StrCase>,
    preamble: Vec<LinesCase>,
}

fn settings() -> ParseSettings {
    let mut s = ParseSettings::default();
    s.agents = vec![
        Agent { name: "ذبائح نور البخاري".into(), phones: vec!["01559881414".into()], coop: "".into() },
        Agent {
            name: "ذبائح ش/ايهاب".into(),
            phones: vec!["01096795555".into()],
            coop: "جروب \"قوافل الخير\"".into(),
        },
    ];
    s
}

#[test]
fn header_matches_python() {
    let f: Fixtures = serde_json::from_str(include_str!("fixtures/header.json")).unwrap();
    let s = settings();
    let mut bad = 0;
    for c in &f.header {
        let mut notes: Vec<String> = Vec::new();
        let (cat, coop) = parse_record_header(&c.lines, &s, &mut notes);
        if cat != c.cat || coop != c.coop || notes != c.notes {
            bad += 1;
            eprintln!(
                "header {:?} want ({:?},{:?},{:?}) got ({:?},{:?},{:?})",
                c.lines, c.cat, c.coop, c.notes, cat, coop, notes
            );
        }
    }
    for c in &f.phone_key {
        let got = phone_key(&c.s);
        if got != c.v {
            bad += 1;
            eprintln!("phone_key {:?} want {:?} got {:?}", c.s, c.v, got);
        }
    }
    for c in &f.preamble {
        let got = preamble_phone_keys(&c.lines);
        if got != c.v {
            bad += 1;
            eprintln!("preamble {:?} want {:?} got {:?}", c.lines, c.v, got);
        }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}
