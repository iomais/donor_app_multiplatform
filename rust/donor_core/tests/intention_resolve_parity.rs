use donor_core::parse::intent_extra::resolve_intention;
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    groups: Vec<String>,
    notes_in: Vec<String>,
    intention: String,
    flags: Vec<String>,
    notes: Vec<String>,
    at_int: Vec<String>,
}

#[test]
fn intention_resolve_matches_python() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("fixtures/intention_resolve.json")).unwrap();
    let mut bad = 0;
    for c in &cases {
        let mut flags: Vec<String> = Vec::new();
        let mut notes: Vec<String> = c.notes_in.clone();
        let r = resolve_intention(&c.groups, &mut flags, &mut notes, true);
        if r.intention != c.intention || flags != c.flags || notes != c.notes || r.at_int != c.at_int {
            bad += 1;
            eprintln!(
                "case {:?} + {:?}\n  want ({:?}, {:?}, {:?}, {:?})\n  got  ({:?}, {:?}, {:?}, {:?})",
                c.groups, c.notes_in, c.intention, c.flags, c.notes, c.at_int,
                r.intention, flags, notes, r.at_int
            );
        }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}
