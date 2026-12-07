//! مساعدات أوصاف المتبرعين: جمع/مفرد، أكتر من شخص، تلميح النوع.

use super::regexes;
use super::text::norm;

fn has(set: &[&str], w: &str) -> bool {
    set.contains(&w)
}

/// الاسم فيه أكتر من شخص؟ (خالد وسارة / محمد وأسرته / فلان وزوجته)
pub fn is_multi_person(name: &str, relations: bool) -> bool {
    let toks: Vec<String> = norm(name).split_whitespace().map(|t| t.to_string()).collect();
    for (i, t) in toks.iter().enumerate() {
        let base: String = if t.starts_with('و') && t.chars().count() > 3 {
            t.chars().skip(1).collect()
        } else {
            t.clone()
        };
        if has(regexes::_MULTI_WORDS, t)
            || has(regexes::_MULTI_WORDS, &base)
            || (base != *t && has(regexes::_SINGLE_REL, &base))
        {
            if relations {
                return true;
            }
            continue;
        }
        if t == "و" {
            return true;
        }
        if i > 0
            && t.starts_with('و')
            && t.chars().count() >= 3
            && !has(regexes::NOT_CONJ_WORDS, t)
            && !has(regexes::_NAMES_WAW, t)
        {
            return true;
        }
    }
    false
}

/// اللقب الأول جمع / جماعي ولا مفرد؟
pub fn is_plural_title(t1: &str) -> bool {
    let toks: Vec<String> = norm(t1).split_whitespace().map(|t| t.to_string()).collect();
    if toks.iter().any(|t| matches!(t.as_str(), "بن" | "ابن" | "بنت" | "ابنه")) {
        return false;
    }
    toks.iter().any(|t| {
        has(regexes::_PLURAL_T1_WORDS, t)
            || t.ends_with("ين")
            || t.ends_with("هم")
            || t.ends_with("هما")
            || t.ends_with("ات")
    })
}

/// تلميح النوع من اللقبين.
pub fn gender_hint(t1: &str, t2: &str) -> String {
    let toks: Vec<String> = norm(&format!("{} {}", t1, t2))
        .split_whitespace()
        .map(|t| t.to_string())
        .collect();
    let f = toks.iter().any(|t| has(regexes::FEM_TOKENS, t));
    let m = toks.iter().any(|t| has(regexes::MALE_TOKENS, t));
    if f && !m {
        return "أنثى".to_string();
    }
    if m && !f {
        return "ذكر".to_string();
    }
    String::new()
}

/// عبارة الترحم بعد الاسم: مفرد / مؤنث / جمع.
pub fn rahim_suffix(kind: &str, name: &str) -> String {
    if kind == "pl" || is_multi_person(name, true) {
        return "رحمهم الله".to_string();
    }
    if kind == "f" {
        return "رحمها الله".to_string();
    }
    "رحمه الله".to_string()
}
