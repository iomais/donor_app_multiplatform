//! تمييز سطور الملاحظات والتفاصيل، واسترجاع النص الأصلي للملاحظات.

use std::cell::RefCell;
use std::collections::HashMap;

use fancy_regex::Regex;

use super::regexes;
use super::text::{fix_chars, norm};

thread_local! {
    /// نص السطر الأصلي (بالتشكيل) مقابل النسخة المنظفة.
    static ORIG_NOTE_TEXT: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    /// كلمات الأسماء الأصلية اللي فيها تشكيل.
    static ORIG_NAME_WORDS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

/// كلمات السطر بعد شيل الرموز والتوحيد.
pub fn line_tokens(s: &str) -> Vec<String> {
    let stripped = regexes::_strip_chars().replace_all(s, "").into_owned();
    let no_emoji = regexes::emoji_re().replace_all(&stripped, " ").into_owned();
    norm(&no_emoji).split_whitespace().map(|t| t.to_string()).collect()
}

fn strip_edges(t: &str) -> String {
    t.trim_matches(|c| ".,،:;()-–—…".contains(c)).to_string()
}

/// سطر تاريخ/ميلاد/ميعاد، أو مكان = ملاحظة.
pub fn is_detail_line(s: &str, have_donors: bool) -> bool {
    let toks = line_tokens(s);
    if toks.is_empty() {
        return false;
    }
    let t0 = strip_edges(&toks[0]);
    let b0 = if t0.starts_with('و') && t0.chars().count() > 3 {
        t0.chars().skip(1).collect::<String>()
    } else {
        t0.clone()
    };
    if regexes::DETAIL_FIRST_WORDS.iter().any(|w| *w == t0 || *w == b0) {
        return true;
    }
    // «يوم الميلاد» / «يوم الذكرى»: «يوم» لوحدها مش كلمة تفصيل، بس مع اللي بعدها بتبقى ملاحظة.
    if (t0 == "يوم" || b0 == "يوم") && toks.len() >= 2 {
        let t1 = strip_edges(&toks[1]);
        let bare = t1.strip_prefix("ال").unwrap_or(&t1).to_string();
        if regexes::DETAIL_FIRST_WORDS.iter().any(|w| *w == t1 || *w == bare) {
            return true;
        }
    }
    if !have_donors {
        return false;
    }
    if regexes::PLACE_FIRST_WORDS.iter().any(|w| *w == t0 || *w == b0) {
        return true;
    }
    let last = toks.last().cloned().unwrap_or_default();
    toks.len() <= 3
        && regexes::GOVERNORATES.iter().any(|g| *g == last)
        && !toks.iter().any(|t| t == "من")
        && !toks.iter().any(|t| t == "عن" || t == "و")
}

/// سطر كله بين أقواس، أو قفلته قوس من غير فتحة = ملاحظة.
pub fn is_paren_note(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() {
        return false;
    }
    if t.starts_with('(') && t.ends_with(')') {
        return true;
    }
    t.ends_with(')') && t.matches(')').count() > t.matches('(').count()
}

/// سطر جملة (مش اسم متبرع).
pub fn looks_like_sentence(s: &str) -> bool {
    let toks = line_tokens(s);
    if toks.len() < 2 {
        return false;
    }
    if ["من", "في", "على", "الى", "مع"].contains(&toks[0].as_str())
        || (toks[0].starts_with("لل") && toks[0].chars().count() > 3)
    {
        return true;
    }
    if looks_like_prose_line(s) {
        return true;
    }
    toks.len() >= 3 && toks.iter().any(|t| regexes::SENT_WORDS.iter().any(|w| w == t))
}

/// كلمات وظيفية بتتكرر في الدعاء والجمل، ومش بتيجي جوه اسم شخص.
const PROSE_WORDS: &[&str] = &[
    "من", "في", "الى", "عن", "ان", "لا", "ما", "كل", "هو", "هي", "انت", "الذي", "التي",
    "اللي", "ولا", "لن", "لم", "قد", "حتى", "ايضا", "مع", "بعد", "قبل", "عند", "بين", "غير",
];

/// سطر طويل شكله نثر (دعاء أو جملة) مش اسم شخص. الحكم على الشكل بس.
pub fn looks_like_prose_line(s: &str) -> bool {
    let toks = line_tokens(s);
    if toks.len() < 5 {
        return false;
    }
    let t = s.trim();
    if t.ends_with("..")
        || t.ends_with('\u{2026}')
        || t.ends_with('.')
        || t.ends_with('!')
        || t.ends_with('\u{61f}')
    {
        return true;
    }
    let mut hits = 0;
    for w in &toks {
        let base = if w.starts_with('و') && w.chars().count() > 3 {
            w.chars().skip(1).collect::<String>()
        } else {
            w.clone()
        };
        if PROSE_WORDS.contains(&w.as_str()) || PROSE_WORDS.contains(&base.as_str()) {
            hits += 1;
        }
    }
    if hits >= 2 {
        return true;
    }
    toks.len() >= 7 && hits >= 1
}

/// بيحفظ السطور الأصلية (بالتشكيل) قبل التنظيف.
pub fn remember_original_lines(raw: &str) {
    ORIG_NOTE_TEXT.with(|m| m.borrow_mut().clear());
    ORIG_NAME_WORDS.with(|m| m.borrow_mut().clear());
    if let Some(rx) = regexes::cached(r"[\u{0621}-\u{064A}\u{064B}-\u{065F}\u{0670}\u{0640}\u{06BE}\u{06C1}\u{06C3}\u{06A9}\u{06CC}\u{06D0}]+") {
        for m in rx.find_iter(raw).flatten() {
            let w = m.as_str();
            if is_match(regexes::_harakat_re(), w) {
                let key = fix_chars(&regexes::_strip_chars().replace_all(w, "").into_owned());
                let val = fix_chars(w).replace('\u{0640}', "");
                ORIG_NAME_WORDS.with(|m2| {
                    m2.borrow_mut().entry(key).or_insert(val);
                });
            }
        }
    }
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    for line in normalized.split('\n') {
        let l2 = regexes::_bidi_only().replace_all(line, "").into_owned().replace('\u{a0}', " ");
        let l2 = fix_chars(&l2);
        let stripped = regexes::_strip_chars().replace_all(&l2, "").into_owned();
        let key = regexes::from_re().replace_all(&stripped, "عن").into_owned();
        let key = key.split_whitespace().collect::<Vec<_>>().join(" ");
        let val = l2.split_whitespace().collect::<Vec<_>>().join(" ");
        if !key.is_empty() && key != val {
            ORIG_NOTE_TEXT.with(|m| {
                m.borrow_mut().entry(key).or_insert(val);
            });
        }
    }
}

/// يرجّع الملاحظات بنصها الأصلي زي ما اتكتبت.
pub fn restore_notes(notes: &[String]) -> Vec<String> {
    notes
        .iter()
        .map(|n| {
            let key = n.split_whitespace().collect::<Vec<_>>().join(" ");
            ORIG_NOTE_TEXT.with(|m| m.borrow().get(&key).cloned()).unwrap_or_else(|| n.clone())
        })
        .collect()
}

/// يرجّع التشكيل لكلمات أسماء المتبرعين.
pub fn restore_name_harakat(name: &str) -> String {
    name.split(' ')
        .map(|w| {
            ORIG_NAME_WORDS
                .with(|m| m.borrow().get(w).cloned())
                .unwrap_or_else(|| w.to_string())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// الكلام الزيادة في سطر البداية -> (ملاحظة، نية).
pub fn process_start_leftover(left: &str) -> (String, String) {
    let mut toks: Vec<String> = left.split_whitespace().map(|s| s.to_string()).collect();
    // "و" لوحدها قبل الكلمة = ملزوقة بيها
    let mut merged: Vec<String> = Vec::new();
    for t in toks {
        let mut did = false;
        if let Some(last) = merged.last() {
            if norm(last).trim_matches(|c| ".,،:;()-*".contains(c)) == "و" {
                let joined = format!("{}{}", merged.pop().unwrap().trim_end(), t);
                merged.push(joined);
                did = true;
            }
        }
        if !did {
            merged.push(t);
        }
    }
    toks = merged;
    let nt: Vec<String> = toks
        .iter()
        .map(|t| norm(t).trim_matches(|c| ".,،:;()-*".contains(c)).to_string())
        .collect();
    let mut keep = vec![true; nt.len()];
    for ph in regexes::START_DROP_PHRASES {
        let l = ph.len();
        if l == 0 || nt.len() < l {
            continue;
        }
        for i in 0..=(nt.len() - l) {
            if (0..l).all(|k| nt[i + k] == ph[k]) {
                for k in i..i + l {
                    keep[k] = false;
                }
            }
        }
    }
    let rest_n = |keep: &Vec<bool>| -> String {
        nt.iter()
            .zip(keep.iter())
            .filter(|(_, k)| **k)
            .map(|(n, _)| n.clone())
            .collect::<Vec<_>>()
            .join(" ")
    };
    // «للستر والتيسير والرزق الحلال» / «لشفاء» = النية مش ملاحظة
    if let Some(it) = super::intent_extra::intention_after_lam(&rest_n(&keep)) {
        return (String::new(), it);
    }
    if is_match(regexes::_start_thanks_re(), &rest_n(&keep)) {
        return (String::new(), "الشكر".to_string());
    }
    if is_match(regexes::_start_kaffara_re(), &rest_n(&keep)) {
        return (String::new(), "الكفارة".to_string());
    }
    for (i, n) in nt.iter().enumerate() {
        if regexes::START_OTHER_WORDS.iter().any(|w| w == n) {
            keep[i] = false;
        } else if regexes::START_DROP_WORDS.iter().any(|w| w == n) {
            keep[i] = false;
        }
    }
    if is_match(regexes::_start_thanks_re(), &rest_n(&keep)) {
        return (String::new(), "الشكر".to_string());
    }
    let note = toks
        .iter()
        .zip(keep.iter())
        .filter(|(_, k)| **k)
        .map(|(t, _)| t.clone())
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c| " .,،:;-".contains(c))
        .to_string();
    let has_letters = regexes::cached(r"[\u{0621}-\u{064A}]{2,}")
        .map(|rx| is_match(&rx, &note))
        .unwrap_or(false);
    let note = if has_letters { note } else { String::new() };
    (note, String::new())
}
