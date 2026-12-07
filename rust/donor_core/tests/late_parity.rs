use donor_core::parse::late::pull_late_purpose_intention;
use serde::Deserialize;

#[derive(Deserialize)]
struct Expect {
    purpose: String,
    notes: Vec<String>,
    int_groups: Vec<String>,
}

#[derive(Deserialize)]
struct Case {
    notes_in: Vec<String>,
    int_in: Vec<String>,
    purpose_missing: bool,
    expect: Expect,
}

#[derive(Deserialize)]
struct Doc {
    cases: Vec<Case>,
}

#[test]
fn late_purpose_matches_python() {
    let doc: Doc = serde_json::from_str(include_str!("fixtures/late_purpose.json")).expect("fixture");
    let mut fails = Vec::new();
    for (i, c) in doc.cases.iter().enumerate() {
        let mut notes = c.notes_in.clone();
        let mut groups = c.int_in.clone();
        let purpose = pull_late_purpose_intention(&mut notes, &mut groups, c.purpose_missing);
        if purpose != c.expect.purpose || notes != c.expect.notes || groups != c.expect.int_groups {
            fails.push(format!(
                "case {i} {:?} missing={} -> got ({:?}, {:?}, {:?}) want ({:?}, {:?}, {:?})",
                c.notes_in, c.purpose_missing, purpose, notes, groups,
                c.expect.purpose, c.expect.notes, c.expect.int_groups
            ));
        }
    }
    assert!(fails.is_empty(), "{} mismatches:\n{}", fails.len(), fails.join("\n"));
}
