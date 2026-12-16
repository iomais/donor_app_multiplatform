//! طبقة النية: توحيد الصيغة، استخراج النوايا من الدعاء، تقسيم النص، ومقدمة السجل.

use std::collections::{BTreeMap, HashSet};

use fancy_regex::Regex;

use super::block::{is_coop_text, is_phone_line};
use super::message::is_cat_text;
use super::notes::line_tokens;
use super::regexes;
use super::text::{cmp_text, norm};

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

/// تقسيم نص بنمط (بديل re.split).
fn split_re(rx: &Regex, s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut last = 0usize;
    for m in rx.find_iter(s).flatten() {
        out.push(s[last..m.start()].to_string());
        last = m.end();
    }
    out.push(s[last..].to_string());
    out
}

/// تهريب محارف النمط في عبارة حرفية.
fn esc(pat: &str) -> String {
    let mut out = String::new();
    for c in pat.chars() {
        if "\\.+*?()|[]{}^$#&-~".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn map_get<'a>(m: &'a [(&'a str, &'a str)], k: &str) -> Option<&'a str> {
    m.iter().find(|(a, _)| *a == k).map(|(_, b)| *b)
}

fn has_stem(s: &str, stems: &[&str]) -> bool {
    stems.iter().any(|st| s.starts_with(st))
}

/// كلمة لوحدها أو مسبوقة بـ "و" معناها دعاء.
pub fn starts_dua(s: &str) -> bool {
    if has_stem(s, regexes::DUA_STEMS) {
        return true;
    }
    if s.starts_with('و') && s.chars().count() > 3 {
        return has_stem(&s['و'.len_utf8()..], regexes::DUA_STEMS);
    }
    false
}

// "شفاء" -> "الشفاء" وهكذا، والكلام اللي بيتشال بيرجع كتاني.
pub fn canon_intention_item(item: &str, first: bool) -> (String, String) {
    let t: String = item
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c| " .,،:;-".contains(c))
        .to_string();
    let mut toks: Vec<String> = t.split_whitespace().map(|s| s.to_string()).collect();
    if let Some(t0) = toks.first() {
        let n0 = norm(t0);
        if n0 == "بنيه" || n0 == "بنيت" {
            toks.remove(0);
        }
    }
    let mut t = toks.join(" ");
    if let Some(rx) = regexes::cached(r"\s+لكل\s+من$") {
        t = rx.replace(&t, "").into_owned();
    }
    let n = t.split_whitespace().map(norm).collect::<Vec<_>>().join(" ");
    if n.is_empty() {
        return (t, String::new());
    }
    let phrase_fix: [(&str, &str); 5] = [
        ("مباركه فيه", "المباركة فيه"),
        ("فك ضيقه", "فك الضيق"),
        ("فك ضيق", "فك الضيق"),
        ("سعه في الرزق", "سعة الرزق"),
        ("سعه فى الرزق", "سعة الرزق"),
    ];
    if let Some(v) = map_get(&phrase_fix, &n) {
        return (v.to_string(), String::new());
    }
    if let Some(rx) = regexes::cached(r"^(?:فدو|فداء)\s+للشفاء$") {
        if is_match(&rx, &n) {
            return ("الفداء والشفاء".to_string(), String::new());
        }
    }
    if first {
        if let Some(rx) = regexes::cached(r"^(?:ال)?شكرا?\s+لله\s+(?:علي|على)\s+\S") {
            if is_match(&rx, &n) {
                return ("الشكر".to_string(), t);
            }
        }
    }
    if is_match(regexes::_int_tayseer_re(), &n) {
        return ("تيسير الأمور".to_string(), String::new());
    }
    let nt: Vec<String> = n.split_whitespace().map(|s| s.to_string()).collect();
    let nt0_after_al: String = nt[0].chars().skip(2).collect();
    let head: String = if nt[0].starts_with("ال")
        && map_get(regexes::_INT_MASDAR, &nt0_after_al).is_some()
    {
        nt0_after_al
    } else {
        nt[0].clone()
    };
    if let Some(masdar_val) = map_get(regexes::_INT_MASDAR, &head) {
        let rest: Vec<String> = nt[1..].to_vec();
        if rest.is_empty() {
            if nt[0].starts_with("ال") || !regexes::_INT_MASDAR_BARE_OK.contains(&head.as_str()) {
                return (t, String::new());
            }
            return (masdar_val.to_string(), String::new());
        }
        if is_match(regexes::_int_dative_tail(), &rest[0]) {
            let first_word = if nt[0].starts_with("ال") {
                t.split_whitespace().next().unwrap_or("").to_string()
            } else {
                masdar_val.to_string()
            };
            let gone = t.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
            return (first_word, gone);
        }
        if regexes::REASON_FIRST_WORDS.contains(&rest[0].as_str()) {
            let gone = t.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
            return (masdar_val.to_string(), gone);
        }
    }
    (t, String::new())
}

/// توحيد كلمة النية ("صحتهم" -> "الصحة" ...).
pub fn fix_intention(t: &str) -> String {
    let mut s = t.to_string();
    if let Some(rx) = regexes::cached(
        r"(?<![ء-ي])(?:(?P<a>صحت)|(?P<b>رزق)|(?P<c>عمر)|(?P<d>حياة|حيات))(?:هم|ها|ه|هما|نا|ي|ك)(?![ء-ي])",
    ) {
        let mut out = String::new();
        let mut last = 0usize;
        for caps in rx.captures_iter(&s).flatten() {
            let m = caps.get(0).unwrap();
            out.push_str(&s[last..m.start()]);
            let key = if caps.name("a").is_some() {
                "a"
            } else if caps.name("b").is_some() {
                "b"
            } else if caps.name("c").is_some() {
                "c"
            } else {
                "d"
            };
            out.push_str(map_get(regexes::_PRON_NOUN, key).unwrap_or(""));
            last = m.end();
        }
        out.push_str(&s[last..]);
        s = out;
    }
    s = s
        .split(' ')
        .map(|w| map_get(regexes::INT_WORD_FIX, w).unwrap_or(w).to_string())
        .collect::<Vec<_>>()
        .join(" ");
    if s == "رجوع بالسلامة" {
        return "الرجوع بالسلامة".to_string();
    }
    // «فك الكرب» مش لغة القاعدة: بتتكتب «تفريج الكرب»
    if let Some(rx) = regexes::cached(r"فك\s+(?:ال)?كرب") {
        if rx.is_match(&s).unwrap_or(false) {
            s = rx.replace_all(&s, "تفريج الكرب").into_owned();
        }
    }
    s
}

/// مفاتيح النوايا اللي بتتقرا من الدعاء (نفس اللي `pick_dua_intentions` بيدور عليها).
pub const DUA_INTENT_MAP: [(&[&str], &str, u8); 12] = [
        (&["شفاء", "يشفي", "شفا", "يشاف"], "الشفاء", 0),
        (&["يحفظ", "حفظ"], "الحفظ", 1),
        (&["ينجي", "نجاه"], "النجاة", 2),
        (&["ينجح", "نجاح"], "النجاح", 2),
        (
            &["يفك كرب", "فك الكرب", "يفرج عنها كرب", "يفرج عنه كرب", "يفرج كرب"],
            "تفريج الكرب",
            2,
        ),
        (&["يفرج هم", "تفريج الهم"], "تفريج الهم", 2),
        (
            &["ييسر امر", "ييسر امور", "يسر امر", "تيسير امور"],
            "تيسير الأمور",
            2,
        ),
        (&["يهدي", "هدايه"], "الهداية", 2),
        // «يوسع الله في رزقهم» سعة مش زيادة — ولازم تتقرا قبل «يرزق»
        (
            &["يوسع الله في رزق", "يوسع في رزق", "يوسع لنا في رزق", "يوسع علينا في رزق", "يوسع الرزق"],
            "سعة الرزق",
            1,
        ),
        (&["يرزق", "رزق"], "زيادة الرزق", 3),
        (&["يبارك", "بركه", "بارك"], "البركة", 3),
        // دعاء بالذرية: الرسمين (ذ/ز) لأن الناس بتكتب الاتنين
        (
            &["الذريه الصالحه", "الزريه الصالحه", "ذريه صالحه", "زريه صالحه", "الذريه الطيبه"],
            "الذرية الصالحة",
            0,
        ),
];

/// النوايا المستخرجة من دعاء: الشفاء دايمًا الأول، وبعدها الترتيب بمكان النية في النص
/// زي ما الرسالة وصلت (مش بأولوية الحفظ).
pub fn pick_dua_intentions(text_n: &str) -> Vec<String> {
    let map = &DUA_INTENT_MAP;
    let mut found: Vec<(u8, usize, usize, String)> = Vec::new();
    for (idx, (keys, lab, tier)) in map.iter().enumerate() {
        let pos: Vec<usize> = keys.iter().filter_map(|k| text_n.find(k)).collect();
        if let Some(min) = pos.iter().copied().min() {
            // الأولوية بقت للشفاء بس (0)، والباقي كله بمكانه في النص (1).
            // «ينجيه ويشفيه ويحفظه» = الشفاء والنجاة، مش الشفاء والحفظ.
            let rank = if *tier == 0 { 0 } else { 1 };
            found.push((rank, min, idx, lab.to_string()));
        }
    }
    found.sort();
    let mut labels: Vec<String> = found.into_iter().map(|(_, _, _, lab)| lab).collect();
    // «الذرية الصالحة» و«سعة الرزق» بيغلبوا «زيادة الرزق» في نفس الدعاء
    if labels.iter().any(|l| l == "الذرية الصالحة" || l == "سعة الرزق") {
        labels.retain(|l| l != "زيادة الرزق");
    }
    labels
}

/// كل مفاتيح النوايا مسطحة — بتستخدم في تمييز «الملاحظة كلها نيات» من اللي فيها دعاء.
pub fn dua_intent_keys() -> Vec<&'static str> {
    DUA_INTENT_MAP
        .iter()
        .flat_map(|(keys, _, _)| keys.iter().copied())
        .collect()
}

/// هل السطر دعاء؟
pub fn is_dua_text(s: &str) -> bool {
    let n = norm(&regexes::_strip_chars().replace_all(s, "").into_owned())
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if regexes::DUA_PHRASES.iter().any(|p| n.contains(p)) {
        return true;
    }
    const RAHMA_STARTS: [&str; 5] = [
        "رحمه الله",
        "رحمها الله",
        "رحمهم الله",
        "رحمهما الله",
        "رحم الله",
    ];
    if RAHMA_STARTS.iter().any(|p| n.starts_with(p)) {
        return true;
    }
    n.split_whitespace().any(starts_dua)
}

/// "إصلاح الحال لامنية" -> "إصلاح الحال".
pub fn strip_recipient(item: &str) -> String {
    let toks: Vec<&str> = item.split_whitespace().collect();
    if toks.len() >= 3 {
        let last = norm(toks[toks.len() - 1]);
        if last.starts_with('ل') && last.chars().count() >= 4
            && !regexes::DATIVE_PRON.contains(&last.as_str())
        {
            let rest = toks[..toks.len() - 1].join(" ");
            if regexes::INTENT_LINE_PHRASES.contains(&norm(&rest).as_str()) {
                return rest;
            }
        }
    }
    item.to_string()
}

/// سطر كله عبارات نية = سطر نية.
pub fn is_intention_line(s: &str) -> bool {
    let line_punct = regexes::cached(r"[.,،؛:\-–—…]+").unwrap();
    let joined = line_tokens(s).join(" ");
    let n = line_punct
        .replace_all(&joined, " ")
        .into_owned()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if n.is_empty() || n.split_whitespace().count() > 10 {
        return false;
    }
    let mut phrases: Vec<&str> = regexes::INTENT_LINE_PHRASES.to_vec();
    phrases.sort_by_key(|p| std::cmp::Reverse(p.chars().count()));
    let mut rest = n.clone();
    let mut hits = 0usize;
    for ph in phrases {
        let pat = format!(r"(?<![ء-ي])و?{}(?![ء-ي])", esc(ph));
        if let Some(rx) = regexes::cached(&pat) {
            let before = rest.clone();
            let mut count = 0usize;
            let mut out = String::new();
            let mut last = 0usize;
            for m in rx.find_iter(&before).flatten() {
                out.push_str(&before[last..m.start()]);
                out.push(' ');
                last = m.end();
                count += 1;
            }
            out.push_str(&before[last..]);
            rest = out;
            hits += count;
        }
    }
    if let Some(rx) = regexes::cached(r"(?<![ء-ي])و(?![ء-ي])") {
        rest = rx.replace_all(&rest, " ").into_owned();
    }
    hits > 0 && rest.trim().is_empty()
}

/// "لدفع البلاء" -> "دفع البلاء" ، "للشفاء" -> "الشفاء".
pub fn clean_intention_clause(s: &str) -> String {
    let mut toks: Vec<String> = s.split_whitespace().map(|t| t.to_string()).collect();
    if let Some(t0) = toks.first() {
        let n0 = norm(t0);
        if n0 == "بنيه" || n0 == "بنيت" {
            toks.remove(0);
        }
    }
    if let Some(t0) = toks.first_mut() {
        let n0 = norm(t0);
        if n0.starts_with("لل") && n0.chars().count() > 3 {
            *t0 = format!("ال{}", t0.chars().skip(2).collect::<String>());
        } else if n0.starts_with('ل') && n0.chars().count() > 3 {
            *t0 = t0.chars().skip(1).collect();
        }
    }
    toks.join(" ")
        .trim_matches(|c| " .,،:;-".contains(c))
        .to_string()
}

/// "شكر لله على ..." -> "الشكر لله" ، "" لو مش شكر.
pub fn thanks_intention(s: &str) -> String {
    let joined = line_tokens(s).join(" ");
    let rx = regexes::cached(
        r"^و?(?P<w1>(?:ال)?(?:حمد|شكر)ا?)(?![ء-ي])\s+(?:(?P<w2>و?(?:ال)?(?:حمد|شكر)ا?)(?![ء-ي])|لله|ع|علي|على|ل)(?![ء-ي])",
    );
    let rx = match rx {
        Some(r) => r,
        None => return String::new(),
    };
    let caps = match rx.captures(&joined) {
        Ok(Some(c)) => c,
        _ => return String::new(),
    };
    let w1 = caps.name("w1").map(|m| m.as_str().to_string()).unwrap_or_default();
    let w2 = caps.name("w2").map(|m| m.as_str().to_string()).unwrap_or_default();
    let mut kinds: HashSet<&str> = HashSet::new();
    for w in [w1, w2] {
        if w.is_empty() {
            continue;
        }
        kinds.insert(if w.contains("حمد") { "حمد" } else { "شكر" });
    }
    if kinds.contains("حمد") && kinds.contains("شكر") {
        return "الحمد والشكر".to_string();
    }
    if kinds.contains("حمد") {
        return "الحمد لله".to_string();
    }
    "الشكر لله".to_string()
}

/// سطر مكان (محافظة/مدينة/قرية...).
pub fn is_location_line(s: &str) -> bool {
    let split = regexes::cached(r"[\s_.,،\-:/]+").unwrap();
    let toks: Vec<String> = split_re(&split, &norm(s))
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect();
    if toks.is_empty() || toks.len() > 5 {
        return false;
    }
    toks.iter().any(|t| regexes::LOCATION_TOKENS.contains(&t.as_str()))
}

/// تنضيف جنب "بالتعاون مع".
pub fn tidy_side(s: &str) -> String {
    let urgent = regexes::cached(r"ضرور[يى](?:\s+(?:غدا|اليوم|جدا|بكره|بكرة))?").unwrap();
    let a = urgent.replace_all(s, " ").into_owned();
    let b = regexes::emoji_re().replace_all(&a, " ").into_owned();
    b.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c| " \t-:.،_".contains(c))
        .to_string()
}

/// هل المتعاون جه الأول؟
pub fn decide_coop_first(left: &str, right: &str) -> bool {
    let lc = is_cat_text(left);
    let rc = is_cat_text(right);
    if rc && !lc {
        return true;
    }
    if lc && !rc {
        return false;
    }
    is_coop_text(left) && !is_coop_text(right)
}

fn text_line(order: &[usize], allowed: &BTreeMap<usize, String>) -> Option<usize> {
    for k in order {
        if let Some(l) = allowed.get(k) {
            if is_match(regexes::has_letter(), l) && !tidy_side(l).is_empty() && !is_phone_line(l) {
                return Some(*k);
            }
        }
    }
    None
}

/// يفصل مقدمة السجل لـ (نص الفئة، المتعاون، السطور المستخدمة).
pub fn resolve_pre(pre_lines: &[String]) -> (String, String, HashSet<usize>) {
    let mut chunks: BTreeMap<usize, String> = pre_lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !is_match(regexes::coop_re(), &norm(l)))
        .map(|(i, l)| (i, l.clone()))
        .collect();
    let mut cat_extra: Vec<String> = Vec::new();
    let mut coop = String::new();
    let mut used: HashSet<usize> = HashSet::new();
    for (i, l) in pre_lines.iter().enumerate() {
        let nl = norm(l);
        let m = match regexes::coop_re().find(&nl) {
            Ok(Some(m)) => m,
            _ => continue,
        };
        let mut left = l[..m.start().min(l.len())].to_string();
        let mut right = l[m.end().min(l.len())..].to_string();
        // حدود المطابقة على النص الموحّد مش على الأصل: نستخدم نفس التقسيم بالكلمات
        if !nl.is_char_boundary(m.start()) || !nl.is_char_boundary(m.end()) {
            // احتياط: نقسم على أول ظهور لكلمة "بالتعاون"
            if let Some(p) = l.find("بالتعاون") {
                left = l[..p].to_string();
                right = l[p..].to_string();
                if let Some(q) = right.find("مع") {
                    right = right[q + "مع".len()..].to_string();
                }
            }
        }
        let mut li: Option<usize> = None;
        let mut ri: Option<usize> = None;
        if tidy_side(&left).is_empty() {
            let order: Vec<usize> = (0..i).rev().collect();
            li = text_line(&order, &chunks);
            left = li.map(|k| pre_lines[k].clone()).unwrap_or_default();
        }
        if tidy_side(&right).is_empty() {
            let order: Vec<usize> = ((i + 1)..pre_lines.len()).collect();
            ri = text_line(&order, &chunks);
            right = ri.map(|k| pre_lines[k].clone()).unwrap_or_default();
        }
        let c;
        if decide_coop_first(&left, &right) {
            c = tidy_side(&left);
            cat_extra.push(right);
            if let Some(k) = li {
                chunks.remove(&k);
            }
        } else {
            let mut cc = tidy_side(&right);
            cat_extra.push(left);
            if let Some(k) = ri {
                chunks.remove(&k);
            }
            if !cc.is_empty() {
                let mut k = ri.unwrap_or(i) + 1;
                while k < pre_lines.len() && pre_lines[k].trim().is_empty() {
                    k += 1;
                }
                if k < pre_lines.len()
                    && chunks.contains_key(&k)
                    && is_match(regexes::has_letter(), &pre_lines[k])
                    && !is_match(regexes::org_re(), &norm(&pre_lines[k]))
                    && is_location_line(&pre_lines[k])
                {
                    cc = format!("{} {}", cc, tidy_side(&pre_lines[k]));
                    chunks.remove(&k);
                    used.insert(k);
                }
            }
            c = cc;
        }
        if !c.is_empty() && coop.is_empty() {
            coop = c;
        }
    }
    if coop.is_empty() {
        let keys: Vec<usize> = chunks.keys().copied().collect();
        for i in keys {
            let l = chunks.get(&i).cloned().unwrap_or_default();
            let n = cmp_text(&l);
            if is_match(regexes::has_letter(), &l)
                && !is_phone_line(&l)
                && !is_cat_text(&l)
                && regexes::COOP_OPTIONS
                    .iter()
                    .any(|pair| n.contains(&cmp_text(pair[0])))
            {
                coop = tidy_side(&l);
                chunks.remove(&i);
                used.insert(i);
                break;
            }
        }
    }
    let mut parts: Vec<String> = chunks.values().cloned().collect();
    parts.extend(cat_extra);
    (parts.join(" "), coop, used)
}

/// تقسيم النية لو فيها أكتر من نية.
pub fn split_intentions(text: &str) -> Vec<String> {
    let mut items: Vec<Vec<String>> = Vec::new();
    let mut idx = 0usize;
    for chunk in split_re(regexes::intent_split_re(), text) {
        let mut cur: Vec<String> = Vec::new();
        let mut prev_n = String::new();
        for tok in chunk.split_whitespace() {
            let n = norm(tok);
            let was_prev = std::mem::replace(&mut prev_n, n.clone());
            if idx > 0 && (n == "و" || n == "او") {
                if !cur.is_empty() {
                    items.push(std::mem::take(&mut cur));
                }
            } else if idx > 0
                && n.starts_with('و')
                && n.chars().count() >= 3
                && !regexes::NOT_CONJ_WORDS.contains(&n.as_str())
                && !(regexes::DATIVE_PRON.contains(&was_prev.as_str()) && n.starts_with("ول"))
            {
                if !cur.is_empty() {
                    items.push(std::mem::take(&mut cur));
                }
                cur.push(tok.chars().skip(1).collect());
            } else {
                cur.push(tok.to_string());
            }
            idx += 1;
        }
        if !cur.is_empty() {
            items.push(cur);
        }
    }
    items
        .into_iter()
        .map(|words| words.join(" ").trim_matches(|c| " .,،:;-".contains(c)).to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

/// "فداء وبركه بإذن الله عن سياره" -> ("فداء وبركه", "سياره") وإلا None.
pub fn object_intention_line(s: &str) -> Option<(String, String)> {
    if s.contains('/') {
        return None;
    }
    let n = norm(s);
    let ms: Vec<(usize, usize)> = regexes::an_token()
        .find_iter(&n)
        .flatten()
        .map(|m| (m.start(), m.end()))
        .collect();
    if ms.len() != 1 {
        return None;
    }
    let (ms_s, ms_e) = ms[0];
    let left_n = &n[..ms_s];
    let right_n = &n[ms_e.min(n.len())..];
    let trim = |t: &str| t.trim_matches(|c| ".,،:;()-".contains(c)).to_string();
    let right: Vec<String> = right_n.split_whitespace().map(trim).filter(|t| !t.is_empty()).collect();
    if right.is_empty() || right.len() > 2 || !regexes::OBJECT_INTENT_WORDS.contains(&right[0].as_str()) {
        return None;
    }
    let left_fixed = regexes::_intent_filler_re()
        .replace_all(left_n, " ")
        .into_owned();
    let mut ltoks: Vec<String> = left_fixed
        .split_whitespace()
        .map(trim)
        .filter(|t| !t.is_empty() && t != "و")
        .collect();
    if ltoks.is_empty() || ltoks.len() > 6 {
        return None;
    }
    let mut ok = true;
    for t in ltoks.iter_mut() {
        let mut t2 = t.clone();
        if t2.starts_with('و') && t2.chars().count() > 3 {
            t2 = t2.chars().skip(1).collect();
        }
        if t2.starts_with("ال") && t2.chars().count() > 4 {
            t2 = t2.chars().skip(2).collect();
        }
        if !regexes::_INTENT_BASE_WORDS.contains(&t2.as_str()) {
            ok = false;
            break;
        }
    }
    if !ok {
        return None;
    }
    let orig_left = &s[..ms_s.min(s.len())];
    let rx = regexes::cached(r"\s*(?:ان\s+شاء\s+الله|ب[إأا]ذن\s+الله)\s*")?;
    let orig_left = rx.replace_all(orig_left, " ").into_owned();
    let left_out = orig_left.split_whitespace().collect::<Vec<_>>().join(" ");
    Some((left_out, right.join(" ")))
}
