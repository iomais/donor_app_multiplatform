//! محلّل سطر المتبرع: نقل حرفي لـ parse_donor_text من البرنامج الأصلي.

use fancy_regex::Regex;
use std::sync::OnceLock;

use super::regexes;
use super::text::{cmp_text, norm, norm_ar, remove_norm};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DonorText {
    pub t1: String,
    pub t2: String,
    pub name: String,
    pub rahma: String,
    pub rahma_pron: String,
    pub marhoum: String,
    pub from_tail: bool,
    pub rt: String,
    pub dropped: Vec<String>,
    pub orig_line: String,
}

fn sub(rx: &Regex, s: &str, rep: &str) -> String {
    rx.replace_all(s, rep).into_owned()
}

fn first_match(rx: &Regex, s: &str) -> Option<(usize, usize)> {
    rx.find(s).ok().flatten().map(|m| (m.start(), m.end()))
}

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

/// كلمات الترحم: بيرجع "له/لها/لهم/لهما" لو الضمير صريح.
pub fn rahma_pronoun(text: &str) -> String {
    let nt = norm(text);
    let caps = match regexes::rahma_pron_re().captures(&nt) {
        Ok(Some(c)) => c,
        _ => return String::new(),
    };
    if let Some(p) = caps.name("p") {
        let key = p.as_str();
        return regexes::_RAHMA_PRON_MAP
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
            .unwrap_or_default();
    }
    if let Some(w) = caps.name("w") {
        let ws = w.as_str();
        if ws == "رحمه" {
            let orig = &text[w.start()..w.end()];
            return if orig.ends_with('ه') { "له".into() } else { String::new() };
        }
        return match ws {
            "رحمها" => "لها".to_string(),
            "رحمهم" => "لهم".to_string(),
            "رحمهما" => "لهما".to_string(),
            _ => String::new(),
        };
    }
    String::new()
}

/// الشرط الخاص في الأصل: ترحم بعد "و+والد/زوج/..." بيفضل في الاسم.
fn keep_rahma_after_kin(nt: &str) -> bool {
    static RX: OnceLock<Regex> = OnceLock::new();
    let rx = RX.get_or_init(|| {
        let pat = format!(
            r#"(?<![\u0621-\u064A])و(?:ال)?(?:والد|زوج|اخ|اخت|ام|اب|ابن|بنت|جد)[\u0621-\u064A]*\s+(?:{})"#,
            regexes::rahma_re().as_str()
        );
        regexes::cached(&pat).expect("keep_rahma regex").clone()
    });
    is_match(rx, nt)
}

fn is_multi_person(name: &str) -> bool {
    let toks: Vec<String> = norm(name).split_whitespace().map(|s| s.to_string()).collect();
    for (i, t) in toks.iter().enumerate() {
        if t == "و" {
            return true;
        }
        if i > 0 && t.starts_with('و') && t.chars().count() >= 3 {
            return true;
        }
    }
    false
}

fn kin_title(tokens: &[&str]) -> (String, usize) {
    if tokens.len() < 2 {
        return (String::new(), 0);
    }
    let k = norm(tokens[0]).trim_matches(|c| ".,،:;-()".contains(c)).to_string();
    let nxt = norm(tokens[1]).trim_matches(|c| ".,،:;-()".contains(c)).to_string();
    let is_title = regexes::_T2_FULL.iter().any(|(kk, _)| *kk == nxt)
        || regexes::_T2_BARE.iter().any(|(kk, _)| *kk == nxt);
    if let Some((_, full)) = regexes::KIN_PREFIX.iter().find(|(kk, _)| *kk == k) {
        if is_title {
            let word2 = regexes::_T2_FULL
                .iter()
                .find(|(kk, _)| *kk == nxt)
                .map(|(_, v)| *v)
                .or_else(|| regexes::_T2_BARE.iter().find(|(kk, _)| *kk == nxt).map(|(_, v)| *v))
                .unwrap_or("");
            return (format!("{full} {word2}"), 2);
        }
    }
    (String::new(), 0)
}

/// يشيل الألقاب المعروفة من أول الكلمات: (لقب1، لقب2، الباقي).
fn strip_titles(tokens: &[&str]) -> (Vec<String>, Vec<String>, Vec<String>) {
    let tn: Vec<String> = tokens
        .iter()
        .map(|t| norm(t).trim_matches(|c| ".,،:;-()".contains(c)).to_string())
        .collect();
    let mut t1: Vec<String> = Vec::new();
    let mut t2: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < tokens.len() {
        let mut hit = false;
        for pat in regexes::TITLE1_PATTERNS {
            let l = pat.len();
            if i + l <= tn.len() && (0..l).all(|k| tn[i + k] == pat[k]) {
                if l == 1 && pat[0] == "السيده" && !tokens[i].trim_matches(|c| ".,،:;-()".contains(c)).ends_with('ة') {
                    continue;
                }
                let joined = tokens[i..i + l].join(" ");
                let canon = regexes::TITLE1_CANON
                    .iter()
                    .find(|(k, _)| *k == norm(&joined))
                    .map(|(_, v)| v.to_string())
                    .unwrap_or_else(|| joined.clone());
                t1.push(canon);
                i += l;
                hit = true;
                break;
            }
        }
        if hit {
            continue;
        }
        if (tn[i] == "فقيد" || tn[i] == "فقيده")
            && i + 1 < tokens.len()
            && tn[i + 1].starts_with("ال")
            && tn[i + 1].chars().count() >= 4
        {
            t1.push(tokens[i..i + 2].join(" "));
            i += 2;
            continue;
        }
        let (kt, kn) = kin_title(&tokens[i..]);
        if kt.is_empty() {
            if let Some((_, canon)) = regexes::_T2_FULL.iter().find(|(k, _)| *k == tn[i]) {
                t2.push(canon.to_string());
                i += 1;
                continue;
            }
            if regexes::_T2_BARE.iter().any(|(k, _)| *k == tn[i]) && i + 1 < tokens.len() {
                if let Some((_, canon)) = regexes::_T2_BARE.iter().find(|(k, _)| *k == tn[i]) {
                    t2.push(canon.to_string());
                    i += 1;
                    continue;
                }
            }
            break;
        }
        t1.push(kt);
        i += kn;
    }
    let rest: Vec<String> = tokens[i.min(tokens.len())..].iter().map(|s| s.to_string()).collect();
    (t1, t2, rest)
}

fn canon_t1(t1: &str) -> String {
    if t1.is_empty() {
        return String::new();
    }
    if let Some((_, rep)) = regexes::T1_REPLACE.iter().find(|(k, _)| *k == norm(t1).trim()) {
        return rep.to_string();
    }
    t1.to_string()
}

fn fix_name_word(w: &str) -> String {
    // «إأحمد» / «أإحمد» = همزة مكررة في أول الاسم: بنشيل الحرف الأول بس
    // (زي `w[1:]` في البايثون)، فـ«إأحمد» تبقى «أحمد» مش «حمد».
    if w.starts_with("إأ") || w.starts_with("أإ") {
        return w.chars().skip(1).collect();
    }
    if is_match(regexes::abdullah_typo_re(), &norm(w)) {
        return "عبدالله".to_string();
    }
    regexes::NAME_TYPO_FIXES
        .iter()
        .find(|(k, _)| *k == w)
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| w.to_string())
}

fn fix_ibn_spelling(name: &str) -> String {
    let mut toks: Vec<String> = name.split_whitespace().map(|s| s.to_string()).collect();
    for i in 0..toks.len() {
        let bare = toks[i].trim_matches(|c| ".,،:;-()".contains(c)).to_string();
        if i == 0 && (norm(&bare) == "بن" || norm(&bare) == "ابن") && bare != "ابن" {
            toks[i] = toks[i].replace(&bare, "ابن");
        } else if i > 0 && (bare == "إبن" || bare == "أبن") {
            toks[i] = toks[i].replace(&bare, "ابن");
        }
    }
    toks.join(" ")
}

fn expand_abbr_titles(text: &str) -> String {
    let mut found: Vec<String> = Vec::new();
    let mut rest = text.to_string();
    loop {
        let caps = match regexes::abbr_title_re().captures(&rest) {
            Ok(Some(c)) => c,
            _ => break,
        };
        if caps.get(0).map(|m| m.start()) != Some(0) {
            break;
        }
        let key = caps
            .get(1)
            .or_else(|| caps.get(2))
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        let title = regexes::ABBR_TITLES
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
            .unwrap_or_default();
        found.push(title);
        let end = caps.get(0).unwrap().end();
        rest = rest[end..].to_string();
    }
    if found.is_empty() {
        text.to_string()
    } else {
        format!("{} / {}", found.join(" "), rest)
    }
}

fn fix_broken_titles(text: &str) -> String {
    let mut out = text.to_string();
    for pat in regexes::_BROKEN_TITLE_RE {
        let rx = match regexes::cached(pat) {
            Some(r) => r,
            None => continue,
        };
        let replaced = rx
            .replace_all(&out, |c: &fancy_regex::Captures| {
                c.get(0).map(|m| m.as_str().replace('/', "").replace(' ', "")).unwrap_or_default()
            })
            .into_owned();
        out = replaced;
    }
    out
}

/// محلّل سطر متبرع واحد (نفس ترتيب خطوات البرنامج الأصلي).
pub fn parse_donor_text(text: &str) -> DonorText {
    // 1) "بدن" وأشباهها
    let (text, _) = remove_norm(text, regexes::bidn_re());
    let orig_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    // 2) "(عليه رحمة الله)"
    let (text, _al) = remove_norm(&text, regexes::alayha_before_rahma_re());
    // 3) المرحوم
    let (text, gone) = remove_norm(&text, regexes::marhoum_re());
    let mut marhoum = String::new();
    for w in &gone {
        if marhoum.is_empty() {
            let wn = norm(w);
            marhoum = if wn.ends_with("ين") || wn.ends_with("ات") {
                "pl".into()
            } else if wn.ends_with('ه') {
                "f".into()
            } else {
                "m".into()
            };
        }
    }

    // 4) الترحم
    let nt = norm(&text);
    let keep_rahma = is_match(regexes::rahma_re(), &nt) && keep_rahma_after_kin(&nt);
    let rahma_pron = if keep_rahma { String::new() } else { rahma_pronoun(&text) };
    let bare_rahma = rahma_pron == "له" && !is_match(regexes::alayha_re(), &nt);
    let (text, rah) = if keep_rahma {
        (text.clone(), Vec::new())
    } else {
        remove_norm(&text, regexes::rahma_re())
    };
    let mut rahma = rah
        .first()
        .map(|r| r.trim_matches(|c| "() ".contains(c)).trim().to_string())
        .unwrap_or_default();
    let bare_ta = rahma.starts_with("رحمة");
    if !_al.is_empty() && !rahma.is_empty() {
        rahma = rahma.replace("رحمة", "رحمه").split_whitespace().collect::<Vec<_>>().join(" ");
    }
    let mut text = text;
    let mut rahma_pron = rahma_pron;
    if !rahma_pron.is_empty() {
        let (t, _) = remove_norm(&text, regexes::alayha_re());
        text = t;
    }
    // 5) إيموجي وشرطات
    text = sub(regexes::emoji_re(), &text, "");
    text = text.replace('\\', "/").replace('*', " ");
    text = text.trim().to_string();
    text = fix_broken_titles(&text);
    text = expand_abbr_titles(&text);

    // 6) "و عن الدكتور / نبيل" -> "عن الدكتور / نبيل"
    let toks: Vec<String> = text.split_whitespace().map(|s| s.to_string()).collect();
    let mut toks = toks;
    if let Some(first) = toks.first().cloned() {
        if first.starts_with('و') {
            let rest = norm(&first[first.chars().next().map(|c| c.len_utf8()).unwrap_or(0)..]);
            let head = rest.split('/').next().unwrap_or("").to_string();
            if regexes::KNOWN_TITLE_TOKENS.contains(&head.as_str()) {
                toks[0] = first.chars().skip(1).collect();
            }
        }
    }
    let text = toks.join(" ");

    // 7) تقسيم على "/"
    let mut t1: Vec<String> = Vec::new();
    let mut t2: Vec<String> = Vec::new();
    let mut name_part = text.clone();
    if let Some(idx) = text.find('/') {
        let left = &text[..idx];
        let right = &text[idx + 1..];
        let left_toks: Vec<&str> = left.split_whitespace().collect();
        if left_toks.is_empty() {
            name_part = right.replace('/', " ");
        } else {
            let (kt, kn) = kin_title(&left_toks);
            if !kt.is_empty() && left_toks.len() == kn {
                t1.push(kt);
                name_part = right.replace('/', " ");
            } else if left_toks.len() == 1
                && !right.trim().is_empty()
                && matches!(
                    norm(left_toks[0]).trim_matches(|c| ".,،:;-()".contains(c)),
                    "ابن" | "ابنه" | "بنت"
                )
            {
                name_part = format!("{} {}", left.trim(), right.replace('/', " ").trim());
            } else if left_toks.len() <= 4 {
                let mut words: Vec<String> = Vec::new();
                for tok in &left_toks {
                    let n = norm(tok).trim_matches(|c| ".,،:;-()".contains(c)).to_string();
                    if let Some((_, v)) = regexes::_T2_FULL.iter().find(|(k, _)| *k == n) {
                        t2.push(v.to_string());
                    } else if let Some((_, v)) = regexes::_T2_BARE.iter().find(|(k, _)| *k == n) {
                        t2.push(v.to_string());
                    } else {
                        words.push(tok.to_string());
                    }
                }
                if !words.is_empty() {
                    t1.push(words.join(" "));
                }
                name_part = right.replace('/', " ");
            } else {
                name_part = text.replace('/', " ");
            }
        }
    }

    // 8) الألقاب داخل الاسم
    let np_toks: Vec<&str> = name_part.split_whitespace().collect();
    let (a1, a2, rest) = strip_titles(&np_toks);
    t1.extend(a1);
    t2.extend(a2);

    // 9) تنظيف الاسم
    let mut name = rest.join(" ").trim_matches(|c| " .,،:;؛-_–—*".contains(c)).to_string();
    if name.starts_with('(') && name.ends_with(')') && name.matches('(').count() == 1 {
        name = name.trim_matches(|c| "()".contains(c)).trim().to_string();
    }
    name = name.trim_matches(|c| "(\"“”«»'".contains(c)).trim().to_string();
    name = name.split_whitespace().map(fix_name_word).collect::<Vec<_>>().join(" ");
    name = fix_ibn_spelling(&name);
    // "من فاعل خير" -> "فاعل خير"
    if norm(&name).starts_with("من فاعل") {
        if let Some((_, rest)) = name.split_once(' ') {
            name = rest.to_string();
        }
    }
    // كلمة الغرض في آخر الاسم
    let mut parts: Vec<String> = name.split_whitespace().map(|s| s.to_string()).collect();
    if parts.len() >= 3 {
        let last = norm(parts.last().unwrap());
        if last == "عقيقه" || last == "صدقه" {
            parts.pop();
            name = parts.join(" ");
        }
    }
    // "من" في آخر الاسم -> مكان
    let mut from_tail = false;
    let mut parts: Vec<String> = name.split_whitespace().map(|s| s.to_string()).collect();
    if parts.len() >= 2 && norm(parts.last().unwrap()) == "من" {
        parts.pop();
        name = parts.join(" ");
        from_tail = true;
    }

    // 10) "لسهير" = "ل" + "سهير"
    let parts: Vec<String> = name.split_whitespace().map(|s| s.to_string()).collect();
    if parts.len() >= 2 {
        let first = &parts[0];
        if first.starts_with('ل') && first.chars().count() >= 4 {
            let stem = &first[first.chars().next().map(|c| c.len_utf8()).unwrap_or(0)..];
            let fem = is_female_name(stem);
            let mal = is_male_name(stem);
            let first_known = is_female_name(first) || is_male_name(first);
            if !first_known && (fem || mal) {
                let mut new_parts = parts.clone();
                new_parts[0] = stem.to_string();
                name = new_parts.join(" ");
            }
        }
    }

    if rahma_pron == "له" && bare_rahma && is_multi_person(&name) {
        rahma_pron = String::new();
    }
    if rahma_pron.is_empty() && !rahma.is_empty() && bare_ta && !name.is_empty() && !is_multi_person(&name) {
        let g = name_gender(&name);
        if !g.is_empty() {
            rahma_pron = if g == "أنثى" { "لها".into() } else { "له".into() };
        }
    }

    DonorText {
        rt: String::new(),
        dropped: gone.clone(),
        orig_line,
        t1: canon_t1(t1.join(" ").trim()),
        t2: t2.join(" ").trim().to_string(),
        name,
        rahma,
        rahma_pron,
        marhoum,
        from_tail,
    }
}

fn is_female_name(w: &str) -> bool {
    let k = cmp_text(w);
    regexes::_FEMALE_SEED.iter().any(|s| cmp_text(s) == k)
}

fn is_male_name(w: &str) -> bool {
    let k = cmp_text(w);
    regexes::_MALE_SEED.iter().any(|s| !s.contains('(') && cmp_text(s) == k)
}

fn name_gender(name: &str) -> String {
    let toks: Vec<String> = cmp_text(name).split_whitespace().map(|s| s.to_string()).collect();
    let key = match toks.first() {
        Some(t) if !t.is_empty() => t.clone(),
        _ => return String::new(),
    };
    if is_female_name(&key) {
        return "أنثى".into();
    }
    if is_male_name(&key) {
        return "ذكر".into();
    }
    if key.starts_with("عبد") {
        return "ذكر".into();
    }
    String::new()
}

#[cfg(test)]
mod debug_tests {
    use super::*;

    #[test]
    fn abbr_expands() {
        assert_eq!(expand_abbr_titles("د/محمد خشبة"), "الدكتور / محمد خشبة");
        assert_eq!(expand_abbr_titles("م. أحمد سلطان"), "المهندس / أحمد سلطان");
    }
}
