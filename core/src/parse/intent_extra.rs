//! اختيار النية النهائية من مجموعات النص (نقل `_resolve_intention`).

use fancy_regex::Regex;

use super::intent::{
    canon_intention_item, fix_intention, is_dua_text, is_intention_line, pick_dua_intentions,
    split_intentions, strip_recipient,
};
use super::text::norm;
use crate::parse::regexes;

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

/// نتيجة اختيار النية: النية، والملاحظات اللي مكانها عند خانة النية.
pub struct IntentionResult {
    pub intention: String,
    /// سطور "بنية ..." اللي بتتحط في مكان خانة النية.
    pub at_int: Vec<String>,
}

/// هل الملاحظة نيات وبس (زي «بنية الشفاء والعافية» أو «بنية ربنا يشفيه») من غير أي
/// دعاء أو كلام تاني؟ لو فيها أي نص زيادة، الملاحظات بتفضل كاملة زي ما جت.
fn note_is_only_intentions(note: &str) -> bool {
    const FILLER: &[&str] = &[
        "ربنا", "الله", "يارب", "اللهم", "نسال", "اسال", "الدعاء", "دعاء", "نيه",
        "بني", "بنيه", "لها", "له", "لهم", "لهما", "عن", "من", "في", "هذه", "هذا",
    ];
    let nn = norm(note);
    let body = match regexes::cached(r"^\s*بني[هت]\b") {
        Some(rx) => rx.replace(&nn, " ").into_owned(),
        None => nn.clone(),
    };
    // سطر عباراته كلها نيات (بما فيها العبارات المركبة زي «زيادة الرزق»)
    if is_intention_line(&body) {
        return true;
    }
    let keys = super::intent::dua_intent_keys();
    for raw in body.split_whitespace() {
        let tok = raw.trim_matches(|c: char| " .,،:;-–—…()".contains(c)).to_string();
        if tok.is_empty() {
            continue;
        }
        let bare = tok.strip_prefix('و').unwrap_or(&tok).to_string();
        let known = |t: &str| {
            !t.is_empty()
                && (FILLER.contains(&t)
                    || regexes::INTENT_LINE_PHRASES.contains(&t)
                    || keys.iter().any(|k| t.contains(k)))
        };
        if known(&tok) || known(&bare) {
            continue;
        }
        return false;
    }
    true
}

fn re_sub_first_an(s: &str) -> String {
    if let Some(rx) = regexes::cached(r"^\s*[اأإ]ن\s+") {
        return rx.replace(s, "").into_owned();
    }
    s.to_string()
}

/// يختار النية (أو نيتين بحد أقصى) من مجموعات النص، ويسجل المراجعات اللازمة.
const NOTE_INTENT_FILLER: &[&str] = &[
    "و", "بني", "بنيه", "نيه", "اللهم", "يارب", "الدعاء", "دعاء", "لها", "له", "لهم",
    "لهما", "عن", "من", "في", "هذه", "هذا",
];

/// نية مستخرجة من ملاحظة دعاء: بيرجّع (النية، هل الملاحظة نية وبس فتشال؟)
fn note_intention(note: &str) -> Option<(String, bool)> {
    let nn = norm(note);
    // «فك الكرب» / «تفريج الكرب» في سطر الدعاء = النية في العنوان «تفريج الكرب»
    // (حتى لو الدعاء لأهل البيت/الأسرة)، والملاحظة بتفضل زي ما هي بالكلام الأصلي.
    if let Some(rx) = regexes::cached(r"(?:تفريج|فك)\s+(?:ال)?كرب") {
        if is_match(rx, &nn) {
            return Some(("تفريج الكرب".to_string(), false));
        }
    }
    let rx = regexes::cached(r"(?<![ء-ي])(?:بال)?(شفاء|شفا|فداء|فدو|فديه|بركه|ستر|حفظ)(?![ء-ي])")?;
    let caps = rx.captures(&nn).ok()??;
    let word = caps.get(1)?.as_str().to_string();
    let canon = match word.as_str() {
        "شفاء" | "شفا" => "الشفاء",
        "فداء" | "فدو" | "فديه" => "فداء",
        "بركه" => "البركة",
        "ستر" => "الستر",
        "حفظ" => "الحفظ",
        _ => return None,
    };
    let mut rest = rx.replace(&nn, " ").into_owned();
    for w in NOTE_INTENT_FILLER {
        let pat = format!(r"(?<![ء-ي]){}(?![ء-ي])", fancy_regex::escape(w));
        if let Some(r) = regexes::cached(&pat) {
            rest = r.replace_all(&rest, " ").into_owned();
        }
    }
    if let Some(r) = regexes::cached(r"[^ء-يA-Za-z0-9]+") {
        rest = r.replace_all(&rest, " ").into_owned();
    }
    Some((canon.to_string(), rest.split_whitespace().count() == 0))
}

/// ملاحظة هي نية وبس («لتفريج الكرب» / «بنية الشفاء») → نص النية، وإلا فاضي.
/// لازم يكون فيها عبارة نية معروفة بالنص، عشان مانحوّلش كلام تاني لنية.
pub fn intention_only_note(note: &str) -> Option<String> {
    let nn = norm(note);
    let n = nn.trim();
    if n.is_empty() {
        return None;
    }
    if !regexes::INTENT_LINE_PHRASES.iter().any(|p| n.contains(p)) {
        return None;
    }
    // لام التعليل في أول السطر («لتفريج الكرب»)
    let body = n.strip_prefix('ل').unwrap_or(n).trim().to_string();
    if body.is_empty() || !note_is_only_intentions(&body) {
        return None;
    }
    if let Some((intent, _)) = note_intention(&body) {
        let t = intent.trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    None
}

/// نية مكتوبة بلام التعليل في سطر («لشفاء» / «للستر والتيسير والرزق الحلال» /
/// «لتفريج الكرب») → نص النية، وإلا فاضي. بتشيل اللام (مرة أو مرتين) وبتضيف «ال»
/// لأول كلمة لو محتاجة، عشان تطلع زي ما البرنامج القديم بيكتبها.
pub fn intention_after_lam(line: &str) -> Option<String> {
    let nn = norm(line);
    let t = nn.trim();
    if !t.starts_with('ل') {
        return None;
    }
    let mut body = t;
    let mut n = 0;
    while let Some(rest) = body.strip_prefix('ل') {
        body = rest.trim();
        n += 1;
        if n >= 2 {
            break;
        }
    }
    if body.is_empty() {
        return None;
    }
    let words: Vec<&str> = body.split_whitespace().collect();
    let first = words[0];
    let with_al = if first.starts_with("ال") {
        first.to_string()
    } else {
        format!("ال{}", first)
    };
    if regexes::INTENT_LINE_PHRASES.contains(&with_al.as_str()) {
        let mut out = with_al;
        if words.len() > 1 {
            out.push(' ');
            out.push_str(&words[1..].join(" "));
        }
        return Some(out);
    }
    // «لتفريج الكرب» وأمثالها: القاعدة العامة (عبارة نية كاملة)
    intention_only_note(t)
}

pub fn resolve_intention(
    groups: &[String],
    flags: &mut Vec<String>,
    notes: &mut Vec<String>,
    use_notes: bool,
) -> IntentionResult {
    let mut at_int: Vec<String> = Vec::new();
    fn note_add(notes: &mut Vec<String>, s: String) {
        if !s.is_empty() && !notes.contains(&s) {
            notes.push(s);
        }
    }

    let mut int_items: Vec<String> = Vec::new();
    for g in groups {
        let joined = g.split_whitespace().collect::<Vec<_>>().join(" ");
        for it in split_intentions(&joined) {
            int_items.push(it);
        }
    }
    let mut uniq: Vec<String> = Vec::new();
    for it in int_items {
        if !uniq.iter().any(|u| norm(u) == norm(&it)) {
            uniq.push(it);
        }
    }
    let mut int_items = uniq;

    // عبارات من كلمتين بتتقسم بالغلط
    let pairs: [(&str, &str, &str); 1] = [("الصحه", "العافيه", "الصحة والعافية")];
    for (a, b, canon) in pairs {
        let mut k = 0;
        while k + 1 < int_items.len() {
            if norm(&int_items[k]) == a && norm(&int_items[k + 1]) == b {
                int_items.splice(k..k + 2, [canon.to_string()]);
                break;
            }
            k += 1;
        }
    }

    let full_int = groups
        .iter()
        .map(|g| g.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(" ");
    let full_n = norm(&full_int);

    let mut chosen: Vec<String> = Vec::new();
    let mut dropped = false;
    let mut full_note_added = false;
    let mut original_from_notes: Option<String> = None;

    if !int_items.is_empty() {
        let first = int_items[0].clone();
        if norm(&first).starts_with("ان ") || is_dua_text(&first) {
            let picked = pick_dua_intentions(&full_n);
            if !picked.is_empty() {
                if picked.len() > 2 {
                    note_add(notes, re_sub_first_an(&full_int));
                }
                chosen = picked.iter().take(2).cloned().collect();
                dropped = picked.len() > 2;
            } else {
                chosen = vec![first];
            }
        } else {
            let mut cands: Vec<String> = Vec::new();
            for it in &int_items {
                if is_dua_text(it) {
                    break;
                }
                cands.push(it.clone());
            }
            if cands.is_empty() {
                cands = vec![first.clone()];
            }
            if cands.len() < int_items.len() {
                at_int.push(format!("بنية {}", full_int));
            }
            // أول نيتين بترتيب النص. أي دعاء ملزوق بعد كلمة النية، وأي نية زيادة، بيروح للملاحظات.
            let mut heads: Vec<String> = Vec::new();
            let mut tail: Vec<String> = Vec::new();
            let mut closed = false;
            for it in &cands {
                if closed {
                    tail.push(it.clone());
                    continue;
                }
                let words: Vec<&str> = it.split_whitespace().collect();
                let mut cut_at: Option<usize> = None;
                for wi in 1..words.len() {
                    // نقطة قطع بس لو اللي بعدها كلام دعاء مش نية لوحدها
                    if regexes::INTENT_START_WORDS.contains(&norm(words[wi]).as_str())
                        && words.len() - wi >= 2
                    {
                        cut_at = Some(wi);
                        break;
                    }
                }
                match cut_at {
                    Some(wi) => {
                        heads.push(words[..wi].join(" "));
                        tail.push(words[wi..].join(" "));
                        closed = true;
                    }
                    None => heads.push(it.clone()),
                }
            }
            if heads.len() > 2 {
                heads.truncate(2);
                dropped = true;
                // السطر الأصلي كامل بيفضل في الملاحظات (زي البايثون)، والنوايا
                // الزيادة مبتنزلش لوحدها عشان النص ما يتقطّعش.
                let line = format!("بنية {}", full_int);
                if !at_int.contains(&line) {
                    at_int.push(line);
                }
                full_note_added = true;
            }
            if let Some(first_head) = heads.first_mut() {
                if let Some(rx) = regexes::cached(r"^(?:ال)?شفاء\s+من\b") {
                    if is_match(&rx, &norm(first_head)) {
                        *first_head = "الشفاء".to_string();
                    }
                }
            }
            chosen = heads;
            if !tail.is_empty() && !full_note_added {
                // النص الباقي زي ما هو، والواو ملزوقة زي ما الناس بتكتبها
                let mut rest = String::new();
                for (i, t) in tail.iter().enumerate() {
                    if i == 0 {
                        rest.push_str(t);
                    } else {
                        rest.push_str(" و");
                        rest.push_str(t);
                    }
                }
                // الدعاء الباقي بيكمل مع أول ملاحظة في نفس السطر، زي ما اتكتب في الرسالة
                if notes.is_empty() {
                    notes.push(rest);
                } else if !notes[0].starts_with(&rest) {
                    notes[0] = format!("{}، {}", rest, notes[0]);
                }
            }
        }
    }

    if chosen.is_empty() && use_notes {
        let mut hit: Option<(usize, Vec<String>, bool)> = None;
        let bene = regexes::cached(r"^بني[هت]\b");
        for (ni, n) in notes.iter().enumerate() {
            let nn = norm(n).trim().to_string();
            let matches = bene.as_ref().map(|rx| is_match(rx, &nn)).unwrap_or(false);
            if matches {
                let picked = pick_dua_intentions(&nn);
                if !picked.is_empty() {
                    hit = Some((ni, picked.clone(), picked.len() > 2));
                }
                break;
            }
        }
        if let Some((ni, picked, more)) = hit {
            chosen = picked.iter().take(2).cloned().collect();
            dropped = more;
            flags.push("النية اتاخدت من ملاحظة \"بنية ...\" - راجعها".to_string());
            original_from_notes = Some(notes[ni].clone());
            // القاعدة: الملاحظات تتفضى بس لو كلها نيات وكلها اتاخدت في العنوان.
            // لو فيها دعاء أو أي نص تاني، تفضل كاملة زي ما جت.
            if picked.len() <= 2 && note_is_only_intentions(&notes[ni]) {
                notes.remove(ni);
            }
        }
    }

    // نية من ملاحظة دعاء: «والدعاء لها بالشفاء ...» -> الشفاء.
    // لو الملاحظة كلها نية بس بتتشال، ولو فيها أكتر من كده بتفضل كاملة.
    if chosen.is_empty() && use_notes {
        let mut hit: Option<(usize, String, bool)> = None;
        for (ni, n) in notes.iter().enumerate() {
            if let Some((canon, whole)) = note_intention(n) {
                hit = Some((ni, canon, whole));
                break;
            }
        }
        if let Some((ni, canon, whole)) = hit {
            chosen = vec![canon];
            original_from_notes = Some(notes[ni].clone());
            if whole {
                notes.remove(ni);
            }
        }
    }

    let mut fixed: Vec<String> = Vec::new();
    let mut seen_lab: Vec<String> = Vec::new();
    for (ci, c) in chosen.iter().enumerate() {
        let (c1, gone) = canon_intention_item(&strip_recipient(c), ci == 0);
        let c1 = fix_intention(&c1);
        let lab = pick_dua_intentions(&norm(&c1))
            .into_iter()
            .next()
            .unwrap_or_else(|| norm(&c1));
        // بند اتفرّغ بعد ما اتشال منه الحشو (زي «اطعام الطعام») مايتحسبش
        if c1.trim().is_empty() {
            continue;
        }
        if seen_lab.contains(&lab) {
            continue;
        }
        seen_lab.push(lab);
        if !gone.is_empty() {
            flags.push(format!("اتشال من النية \"{}\": {}", c1, gone));
        }
        fixed.push(c1);
    }
    let chosen = fixed;
    let mut intention = if chosen.is_empty() {
        String::new()
    } else {
        let mut s = chosen[0].clone();
        for c in &chosen[1..] {
            s.push_str(" و");
            s.push_str(c);
        }
        s
    };
    if let Some(rx) = regexes::cached(r"^(?:ال)?(?:فدو|فداء)\s+و(?:ال)?بركه$") {
        if is_match(&rx, norm(&intention).trim()) {
            intention = "الفداء والبركة".to_string();
        }
    }
    if dropped {
        let original = if !groups.is_empty() {
            groups
                .iter()
                .map(|g| g.split_whitespace().collect::<Vec<_>>().join(" "))
                .collect::<Vec<_>>()
                .join(" + ")
        } else {
            original_from_notes.unwrap_or_default()
        };
        flags.push(format!(
            "النوايا أكتر من اتنين - اتاخد \"{}\" (الأصل: «{}»)",
            intention, original
        ));
    }
    IntentionResult { intention, at_int }
}

#[cfg(test)]
mod note_keep_tests {
    use super::*;

    // ملاحظة فيها دعاء زيادة: النية تتاخد، والملاحظات تفضل كاملة زي ما جت.
    #[test]
    fn note_with_extra_dua_is_kept() {
        let mut flags: Vec<String> = Vec::new();
        let mut notes = vec!["بنية الشفاء والعافيه من كل مرض وسوء والدعاء له".to_string()];
        let r = resolve_intention(&[], &mut flags, &mut notes, true);
        assert_eq!(r.intention, "الشفاء");
        assert_eq!(notes, vec!["بنية الشفاء والعافيه من كل مرض وسوء والدعاء له".to_string()]);
        assert!(flags.iter().any(|f| f.contains("راجعها")));
    }

    // ملاحظة نيات وبس وكلها اتاخدت: تتفضى.
    #[test]
    fn note_only_intentions_is_removed() {
        let mut flags: Vec<String> = Vec::new();
        let mut notes = vec!["بنية الشفاء والعافيه".to_string()];
        let r = resolve_intention(&[], &mut flags, &mut notes, true);
        assert_eq!(r.intention, "الشفاء");
        assert!(notes.is_empty());
    }
}
