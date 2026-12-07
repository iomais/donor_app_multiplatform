//! تقسيم سطر المتبرع: فصل الدعاء، الفصل على "،و" و"والمرحوم"، وأقواس الطفل.

use fancy_regex::Regex;

use super::regexes;
use super::text::norm;

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn starts_dua(s: &str) -> bool {
    if regexes::DUA_STEMS.iter().any(|st| s.starts_with(st)) {
        return true;
    }
    if s.starts_with('و') && s.chars().count() > 3 {
        let rest: String = s.chars().skip(1).collect();
        return regexes::DUA_STEMS.iter().any(|st| rest.starts_with(st));
    }
    false
}

/// "طفله (تيا عوض)" -> "الطفلة / تيا عوض"
pub fn child_paren_to_title(part: &str) -> String {
    let n = norm(part);
    let caps = match regexes::_child_paren_re().captures(&n) {
        Ok(Some(c)) => c,
        _ => return part.to_string(),
    };
    let w = caps.name("w").map(|m| m.as_str().to_string()).unwrap_or_default();
    let title = if w.ends_with('ه') { "الطفلة" } else { "الطفل" };
    let (s, e) = match caps.name("n") {
        Some(m) => (m.start(), m.end()),
        None => return part.to_string(),
    };
    // النص الأصلي ممكن يختلف عن الموحّد: بناخد نفس المدى لو أمكن
    let name = if e <= part.len() && part.is_char_boundary(s) && part.is_char_boundary(e) {
        part[s..e].to_string()
    } else {
        caps.name("n").map(|m| m.as_str().to_string()).unwrap_or_default()
    };
    format!("{} / {}", title, name)
}

/// "عاطف رمضان واسرهم ...ربنا يحفظهم" -> (الاسم, الدعاء)
pub fn split_dua_tail(text: &str) -> (String, String) {
    let toks: Vec<&str> = text.split_whitespace().collect();
    let strip = |t: &str| -> String {
        regexes::_strip_chars().replace_all(t, "").into_owned()
    };
    for i in 1..toks.len() {
        let n = norm(&strip(toks[i]))
            .trim_start_matches(|c| ".…،, ".contains(c))
            .to_string();
        let t: String = if n.starts_with('و') && n.chars().count() > 3 {
            n.chars().skip(1).collect()
        } else {
            n.clone()
        };
        let next_n = if i + 1 < toks.len() {
            norm(&strip(toks[i + 1]))
                .trim_start_matches(|c| ".…،, ".contains(c))
                .to_string()
        } else {
            String::new()
        };
        let next_t: String = if next_n.starts_with('و') && next_n.chars().count() > 3 {
            next_n.chars().skip(1).collect()
        } else {
            next_n.clone()
        };
        let starts_dua_after_in = (t == "ان" || t == "وان")
            && (starts_dua(&next_t)
                || regexes::DUA_FIRST_WORDS.contains(&next_t.as_str()));
        let dua_for = t == "الدعاء"
            && matches!(next_n.as_str(), "له" | "لها" | "لهم" | "لهما")
            && i + 2 >= toks.len();
        if dua_for || starts_dua_after_in || starts_dua(&n) || starts_dua(&t) {
            let head = toks[..i].join(" ").trim_end_matches(|c| " .…،,-".contains(c)).to_string();
            let tail = toks[i..].join(" ").trim_start_matches(|c| ".…،, ".contains(c)).to_string();
            let has_head = regexes::cached(r"[\u0621-\u064A]{3,}")
                .map(|rx| is_match(&rx, &head))
                .unwrap_or(false);
            if !has_head {
                return (text.to_string(), String::new());
            }
            return (head, tail);
        }
    }
    (text.to_string(), String::new())
}

/// "حسن ذهب ،و الحاجة راندا" -> متبرعين
pub fn split_comma_and(part: &str) -> Vec<String> {
    if let Some(rx) = regexes::cached(r"\s+(?=وعن\s)") {
        if let Ok(Some(m)) = rx.find(part) {
            let head = part[..m.start()].trim().to_string();
            let rest = &part[m.end()..];
            if !head.is_empty() {
                if let Some(dec) = regexes::cached(r"متوفي|اموات|امواتها|مرحوم|مغفور|الموتي") {
                    if is_match(&dec, &norm(rest)) {
                        let mut out = vec![head];
                        out.extend(split_comma_and(rest));
                        return out;
                    }
                }
            }
        }
    }
    let rx = match regexes::cached(r"\s*[،,]\s*و\s*(?=\S)") {
        Some(r) => r,
        None => return vec![part.to_string()],
    };
    let m = match rx.find(part) {
        Ok(Some(m)) => m,
        _ => return vec![part.to_string()],
    };
    let rest = &part[m.end()..];
    let first_tok = rest
        .split_whitespace()
        .next()
        .map(|t| norm(t).trim_matches(|c| "./".contains(c)).to_string())
        .unwrap_or_default();
    if !regexes::KNOWN_TITLE_TOKENS.contains(&first_tok.as_str()) {
        return vec![part.to_string()];
    }
    let mut out = vec![part[..m.start()].trim().to_string()];
    out.extend(split_comma_and(rest));
    out
}

/// "سليم العوضى والمرحوم فؤاد العوضى" -> ["سليم العوضى", "المرحوم فؤاد العوضى"]
pub fn split_marhoum_and(part: &str) -> Vec<String> {
    let n = norm(part);
    let m = match regexes::marhoum_and_re().find(&n) {
        Ok(Some(m)) => m,
        _ => return vec![part.to_string()],
    };
    let left = part[..m.start()].trim().to_string();
    let right = part[m.end()..].trim().to_string();
    let letters = regexes::cached(r"[\u0621-\u064A]{2,}")
        .map(|rx| rx.find_iter(&left).flatten().count())
        .unwrap_or(0);
    if letters < 1 || norm(&right).split_whitespace().count() < 2 {
        return vec![part.to_string()];
    }
    vec![left, right]
}

/// هل اللقب الأول لقب متوفي؟
pub fn is_deceased_t1(t1: &str) -> bool {
    is_match(regexes::deceased_t1_re(), norm(t1).trim())
}

/// نوع الطفل من كلمة العنوان.
pub fn child_hint(who: &str) -> String {
    if who.is_empty() {
        return String::new();
    }
    if who.ends_with('ه') || who == "البنت" {
        return "أنثى".to_string();
    }
    "ذكر".to_string()
}
