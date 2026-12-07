use std::collections::HashMap;

use donor_core::parse::duo::assign_dua_intentions;
use donor_core::parse::record::Donor;
use serde::Deserialize;

#[derive(Deserialize)]
struct Expect {
    res: bool,
    intentions: Vec<String>,
    notes: Vec<String>,
    flags: Vec<String>,
    field: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct Case {
    names: Vec<String>,
    heads: Vec<(String, String)>,
    int_groups: Vec<String>,
    notes_in: Vec<String>,
    owned: Vec<(usize, usize)>,
    field_out: bool,
    expect: Expect,
}

#[derive(Deserialize)]
struct Doc {
    cases: Vec<Case>,
}

#[test]
fn duo_matches_python() {
    let doc: Doc = serde_json::from_str(include_str!("fixtures/duo.json")).expect("fixture");
    let mut fails = Vec::new();
    for (i, c) in doc.cases.iter().enumerate() {
        let mut donors: Vec<Donor> = c
            .names
            .iter()
            .map(|n| Donor {
                name: n.clone(),
                ..Default::default()
            })
            .collect();
        let mut notes = c.notes_in.clone();
        let mut flags: Vec<String> = Vec::new();
        let owned: HashMap<usize, usize> = c.owned.iter().cloned().collect();
        let mut field: Vec<String> = Vec::new();
        let fo = if c.field_out { Some(&mut field) } else { None };
        let res = assign_dua_intentions(
            &mut donors,
            &c.int_groups,
            &mut notes,
            &c.heads,
            &mut flags,
            &owned,
            fo,
        );
        let intentions: Vec<String> = donors.iter().map(|d| d.intention.clone()).collect();
        let field_out = if c.field_out { Some(field.clone()) } else { None };
        if res != c.expect.res
            || intentions != c.expect.intentions
            || notes != c.expect.notes
            || flags != c.expect.flags
            || field_out != c.expect.field
        {
            fails.push(format!(
                "case {i} {:?}\n  got  ({}, {:?}, {:?}, {:?}, {:?})\n  want ({}, {:?}, {:?}, {:?}, {:?})",
                c.names, res, intentions, notes, flags, field_out,
                c.expect.res, c.expect.intentions, c.expect.notes, c.expect.flags, c.expect.field
            ));
        }
    }
    assert!(fails.is_empty(), "{} mismatches:\n{}", fails.len(), fails.join("\n"));
}
