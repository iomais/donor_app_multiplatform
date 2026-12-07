use std::collections::HashMap;

use donor_core::parse::ctx::RecordCtx;
use donor_core::parse::post_lines::parse_record_post_lines;
use donor_core::parse::record::Donor;
use serde::Deserialize;

#[derive(Deserialize)]
struct State {
    in_int: bool,
    in_notes: bool,
    in_notes_flag: bool,
    blank_seen: bool,
    await_date: bool,
    #[serde(default)]
    int_seen: bool,
    int_pos: Option<usize>,
}

#[derive(Deserialize)]
struct Expect {
    donors: Vec<String>,
    notes: Vec<String>,
    int_groups: Vec<String>,
    int_owner: HashMap<usize, usize>,
    flags: Vec<String>,
    name_tails: Vec<String>,
    name_tails_heads: HashMap<String, String>,
    thanks_int: Vec<String>,
    state: State,
}

#[derive(Deserialize)]
struct Case {
    post_lines: Vec<String>,
    donors_in: Vec<String>,
    notes_in: Vec<String>,
    int_groups_in: Vec<String>,
    expect: Expect,
}

#[derive(Deserialize)]
struct Doc {
    cases: Vec<Case>,
}

#[test]
fn post_lines_matches_python() {
    let raw = include_str!("fixtures/post_lines.json");
    let doc: Doc = serde_json::from_str(raw).expect("fixture");
    let mut fails = Vec::new();

    for (i, c) in doc.cases.iter().enumerate() {
        let mut ctx = RecordCtx::default();
        for n in &c.donors_in {
            ctx.donors.push(Donor {
                name: n.clone(),
                ..Default::default()
            });
        }
        ctx.notes = c.notes_in.clone();
        ctx.int_groups = c.int_groups_in.clone();

        let mut add = |ctx: &mut RecordCtx, text: &str| {
            let name = text.split_whitespace().collect::<Vec<_>>().join(" ");
            ctx.donors.push(Donor {
                name,
                ..Default::default()
            });
        };
        parse_record_post_lines(&c.post_lines, &mut ctx, &mut add);

        let got_donors: Vec<String> = ctx.donors.iter().map(|d| d.name.clone()).collect();
        let mut checks: Vec<(&str, String, String)> = Vec::new();
        fn j<T: serde::Serialize>(v: &T) -> String {
            serde_json::to_string(v).unwrap()
        }
        checks.push(("donors", j(&got_donors), j(&c.expect.donors)));
        checks.push(("notes", j(&ctx.notes), j(&c.expect.notes)));
        checks.push(("int_groups", j(&ctx.int_groups), j(&c.expect.int_groups)));
        checks.push(("int_owner", j(&ctx.int_owner), j(&c.expect.int_owner)));
        checks.push(("flags", j(&ctx.flags), j(&c.expect.flags)));
        checks.push(("name_tails", j(&ctx.name_tails), j(&c.expect.name_tails)));
        checks.push((
            "name_tails_heads",
            j(&ctx.name_tails_heads),
            j(&c.expect.name_tails_heads),
        ));
        checks.push(("thanks_int", j(&ctx.thanks_int), j(&c.expect.thanks_int)));
        let st = (
            ctx.state.in_int,
            ctx.state.in_notes,
            ctx.state.in_notes_flag,
            ctx.state.blank_seen,
            ctx.state.await_date,
            ctx.state.int_seen,
            ctx.state.int_pos,
        );
        checks.push((
            "state",
            j(&st),
            j(&(
                c.expect.state.in_int,
                c.expect.state.in_notes,
                c.expect.state.in_notes_flag,
                c.expect.state.blank_seen,
                c.expect.state.await_date,
                c.expect.state.int_seen,
                c.expect.state.int_pos,
            )),
        ));
        for (field, got, want) in checks {
            if got != want {
                fails.push(format!(
                    "case {i} {:?} field {field}\n  got  {got}\n  want {want}",
                    c.post_lines
                ));
            }
        }
    }

    assert!(fails.is_empty(), "{} mismatches:\n{}", fails.len(), fails.join("\n"));
}
