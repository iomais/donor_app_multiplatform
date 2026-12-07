use std::collections::{HashMap, HashSet};

use donor_core::parse::ctx::RecordCtx;
use serde::Deserialize;

#[derive(Deserialize)]
struct DSnap {
    title1: String,
    title2: String,
    name: String,
    hint: String,
    rahma_title: String,
    st: String,
}

#[derive(Deserialize)]
struct Snap {
    donors: Vec<DSnap>,
    notes: Vec<String>,
    flags: Vec<String>,
    thanks_int: Vec<String>,
    name_tails: Vec<String>,
    name_tails_heads: HashMap<String, String>,
    int_groups: Vec<String>,
    sticky: Vec<String>,
    pending: Vec<String>,
    child: Vec<serde_json::Value>,
    from_pending: bool,
    int_seen: bool,
    await_date: bool,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    lines: Vec<String>,
    steps: Vec<Snap>,
}

#[derive(Deserialize)]
struct Doc {
    cases: Vec<Case>,
}

fn snap(ctx: &RecordCtx) -> String {
    let donors: Vec<[&str; 6]> = ctx
        .donors
        .iter()
        .map(|d| {
            [
                d.title1.as_str(),
                d.title2.as_str(),
                d.name.as_str(),
                d.hint.as_str(),
                d.rahma_title.as_str(),
                d.st.as_str(),
            ]
        })
        .collect();
    let pending = vec![
        ctx.pending_t1.clone(),
        ctx.pending_rel.clone(),
        ctx.pending_rahim.clone(),
    ];
    let sticky = vec![ctx.sticky_t1.clone(), ctx.sticky_t2.clone()];
    let child = vec![
        serde_json::json!(ctx.child_state),
        serde_json::json!(ctx.child_hint),
        serde_json::json!(ctx.child_t2),
    ];
    serde_json::to_string(&serde_json::json!({
        "donors": donors,
        "notes": ctx.notes,
        "flags": ctx.flags,
        "thanks_int": ctx.thanks_int,
        "name_tails": ctx.name_tails,
        "name_tails_heads": ctx.name_tails_heads,
        "int_groups": ctx.int_groups,
        "sticky": sticky,
        "pending": pending,
        "child": child,
        "from_pending": ctx.state.from_pending,
        "int_seen": ctx.state.int_seen,
        "await_date": ctx.state.await_date,
    }))
    .unwrap()
}

fn want(s: &Snap) -> String {
    serde_json::to_string(&serde_json::json!({
        "donors": s.donors.iter().map(|d| [d.title1.as_str(), d.title2.as_str(), d.name.as_str(), d.hint.as_str(), d.rahma_title.as_str(), d.st.as_str()]).collect::<Vec<_>>(),
        "notes": s.notes,
        "flags": s.flags,
        "thanks_int": s.thanks_int,
        "name_tails": s.name_tails,
        "name_tails_heads": s.name_tails_heads,
        "int_groups": s.int_groups,
        "sticky": s.sticky,
        "pending": s.pending,
        "child": s.child,
        "from_pending": s.from_pending,
        "int_seen": s.int_seen,
        "await_date": s.await_date,
    }))
    .unwrap()
}

#[test]
fn donor_parser_matches_python() {
    let raw = include_str!("fixtures/donor_parser.json");
    let doc: Doc = serde_json::from_str(raw).expect("fixture");
    let mut fails = Vec::new();

    for c in doc.cases.iter() {
        let mut ctx = RecordCtx {
            mem_notes: HashSet::new(),
            mem_ignored: HashSet::new(),
            ..Default::default()
        };
        for (i, line) in c.lines.iter().enumerate() {
            ctx.add_donor_text(line, false);
            let got = snap(&ctx);
            let exp = want(&c.steps[i]);
            if got != exp {
                fails.push(format!(
                    "case {} step {} line {:?}\n  got  {}\n  want {}",
                    c.name, i, line, got, exp
                ));
                break;
            }
        }
    }

    assert!(fails.is_empty(), "{} mismatches:\n{}", fails.len(), fails.join("\n\n"));
}
