//! لقب المتوفي: «بإذن الله» بتتحط بعد «المغفور له/لها/لهما/لهم» مرة واحدة بالظبط.
//!
//! كل اللي بيطبع أو بيرفع للموقع بيستخدم الدالة دي، فمفيش مكان بيزوّد العبارة
//! تاني لو اللقب فيه أصلاً.

use fancy_regex::Regex;

use crate::parse::text::norm_ar;

fn bidn_insert_re() -> &'static Regex {
    static CELL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        Regex::new(r"^(?P<d>(?:ال)?(?:مغفور)[ةه]?(?:\s+(?:لهم|لهما|لها|له))?)(?P<rest>\s.*)?$")
            .unwrap()
    })
}

/// «المغفور لها الأخت» -> «المغفور لها بإذن الله الأخت»
/// ولو اللقب فيه «بإذن الله» بأي رسم، بيرجع زي ما هو (مفيش تكرار).
pub fn with_bidn(t1: &str) -> String {
    let t = t1.trim();
    if t.is_empty() {
        return String::new();
    }
    let n = norm_ar(t);
    if !n.contains("مغفور") || n.contains("باذن") {
        return t.to_string();
    }
    match bidn_insert_re().captures(t).ok().flatten() {
        Some(c) => {
            let head = c.name("d").map(|m| m.as_str().to_string()).unwrap_or_default();
            let rest = c
                .name("rest")
                .map(|m| m.as_str().trim().to_string())
                .unwrap_or_default();
            if rest.is_empty() {
                format!("{head} بإذن الله")
            } else {
                format!("{head} بإذن الله {rest}")
            }
        }
        None => format!("{t} بإذن الله"),
    }
}
