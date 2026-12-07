//! توزيع النوايا المستخرجة من الدعاء على المتبرعين (نقل `assign_dua_intentions`).

use std::collections::HashMap;

use super::intent::pick_dua_intentions;
use super::intent_extra::resolve_intention;
use super::record::Donor;
use super::text::cmp_text;

/// النية جاية من الملاحظات وعايزة تطلع خانة النية (مش جنب الاسم).
fn dua_to_field(
    picked: &[String],
    used_tails: &[String],
    notes: &mut Vec<String>,
    flags: &mut Vec<String>,
    field_out: &mut Vec<String>,
) -> bool {
    let mut first = picked.first().cloned().unwrap_or_default();
    if let Some(second) = picked.get(1) {
        first.push_str(" و");
        first.push_str(second);
    }
    field_out.push(first.clone());
    if picked.len() <= 2 {
        notes.retain(|n| !used_tails.contains(&n.trim().to_string()));
    } else {
        flags.push(format!(
            "النوايا أكتر من اتنين - اتاخد \"{}\" والنص الكامل فضل في الملاحظات",
            field_out[0]
        ));
    }
    flags.push("النية اتاخدت من الدعاء اللي في الملاحظات - راجعها".to_string());
    true
}

/// يوزّع نوايا الدعاء على المتبرعين. بيرجع true لو وزّع.
pub fn assign_dua_intentions(
    donors: &mut Vec<Donor>,
    int_groups: &[String],
    notes: &mut Vec<String>,
    heads: &[(String, String)],
    flags: &mut Vec<String>,
    owned: &HashMap<usize, usize>,
    mut field_out: Option<&mut Vec<String>>,
) -> bool {
    if heads.is_empty() {
        return false;
    }
    let owned_ids: Vec<usize> = owned.values().copied().collect();
    let mut own: HashMap<usize, String> = HashMap::new();
    let mut own_all: HashMap<usize, Vec<String>> = HashMap::new();
    let mut used_tails: Vec<String> = Vec::new();

    for (tail, head) in heads {
        let hc = cmp_text(head);
        for (idx, d) in donors.iter().enumerate() {
            if owned_ids.contains(&idx) {
                continue;
            }
            let dc = cmp_text(&d.name);
            if !hc.is_empty() && (hc == dc || dc.contains(&hc) || hc.contains(&dc)) {
                let picked = pick_dua_intentions(&cmp_text(tail));
                if !picked.is_empty() {
                    let mut v = picked[0].clone();
                    if let Some(second) = picked.get(1) {
                        v.push_str(" و");
                        v.push_str(second);
                    }
                    own.insert(idx, v);
                    own_all.insert(idx, picked);
                    used_tails.push(tail.clone());
                }
                break;
            }
        }
    }
    if own.is_empty() {
        return false;
    }
    let rest: Vec<usize> = (0..donors.len())
        .filter(|i| !own.contains_key(i) && !owned_ids.contains(i))
        .collect();
    if donors.len() == 1 && owned_ids.is_empty() {
        if !int_groups.is_empty() {
            return false;
        }
        let picked = own_all.get(&0).cloned().unwrap_or_default();
        let fo = match field_out.as_deref_mut() {
            Some(f) => f,
            None => return false,
        };
        return dua_to_field(&picked, &used_tails, notes, flags, fo);
    }
    if donors.len() < 2 {
        return false;
    }
    let all_same = {
        let mut seen: Vec<Vec<String>> = Vec::new();
        for v in own_all.values() {
            if !seen.contains(v) {
                seen.push(v.clone());
            }
        }
        seen.len() == 1
    };
    if rest.is_empty()
        && owned_ids.is_empty()
        && field_out.is_some()
        && own_all.len() == donors.len()
        && all_same
    {
        let picked = own_all.values().next().cloned().unwrap_or_default();
        let fo = match field_out.as_deref_mut() {
            Some(f) => f,
            None => return false,
        };
        return dua_to_field(&picked, &used_tails, notes, flags, fo);
    }
    if !rest.is_empty() {
        let free_groups: Vec<String> = int_groups
            .iter()
            .enumerate()
            .filter(|(gi, _)| !owned.contains_key(gi))
            .map(|(_, g)| g.clone())
            .collect();
        let res = resolve_intention(&free_groups, flags, notes, false);
        if res.intention.is_empty() {
            return false;
        }
        for i in &rest {
            donors[*i].intention = res.intention.clone();
        }
    } else if owned_ids.is_empty() {
        return false;
    }
    for (idx, val) in own.iter() {
        donors[*idx].intention = val.clone();
    }
    notes.retain(|n| !used_tails.contains(&n.trim().to_string()));
    flags.push("النية اتوزعت على المتبرعين (الدعاء جنب الاسم = نية صاحبه) - راجعها".to_string());
    true
}
