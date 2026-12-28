//! محلّل سطر البداية: العدد + النوع + الغرض + النية + باقي الكلام.

use fancy_regex::Regex;

use super::regexes;
use super::text::norm;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StartLine {
    pub count: i64,
    pub animal: String,
    pub purposes: Vec<String>,
    pub intention: String,
    pub open: bool,
    pub rest: String,
    pub leftover: String,
    pub fida: bool,
    pub eat_default: bool,
    pub animal_defaulted: bool,
    /// العدد مش مكتوب في الرسالة (اتحط 1 افتراضيًا).
    pub count_defaulted: bool,
}

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn find(rx: &Regex, s: &str) -> Option<(usize, usize)> {
    rx.find(s).ok().flatten().map(|m| (m.start(), m.end()))
}

fn full(rx: &Regex, s: &str) -> bool {
    rx.find(s).ok().flatten().map(|m| m.start() == 0 && m.end() == s.len()).unwrap_or(false)
}

fn canon(map: &[(&str, &str)], key: &str) -> Option<String> {
    map.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string())
}

/// فرق حرف واحد بالظبط (استبدال / زيادة / نقص).
fn edit1(a: &str, b: &str) -> bool {
    if a == b {
        return false;
    }
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    if (ac.len() as i64 - bc.len() as i64).abs() > 1 {
        return false;
    }
    if ac.len() == bc.len() {
        return ac.iter().zip(bc.iter()).filter(|(x, y)| x != y).count() == 1;
    }
    let (s, l) = if ac.len() < bc.len() { (&ac, &bc) } else { (&bc, &ac) };
    (0..l.len()).any(|i| {
        let mut t = l.clone();
        t.remove(i);
        t == *s
    })
}

fn fuzzy_purpose(token: &str) -> String {
    let t: String = norm(token).trim_matches(|c| ".,،:;()-*".contains(c)).to_string();
    if let Some((_, canon_key)) = regexes::PURPOSE_ALIAS.iter().find(|(k, _)| *k == t) {
        if let Some(v) = canon(regexes::PURPOSE_CANON, canon_key) {
            return v;
        }
    }
    for c in ["عقيقه", "صدقه"] {
        if t.chars().count() >= 5 && edit1(&t, c) {
            if let Some(v) = canon(regexes::PURPOSE_CANON, c) {
                return v;
            }
        }
    }
    String::new()
}

fn arabic_digit(ch: char) -> Option<i64> {
    match ch {
        '0'..='9' => Some(ch as i64 - '0' as i64),
        '\u{0660}'..='\u{0669}' => Some(ch as i64 - '\u{0660}' as i64),
        _ => None,
    }
}

pub fn parse_start(line: &str) -> StartLine {
    let mut out = StartLine {
        count: 1,
        animal_defaulted: true,
        count_defaulted: true,
        ..Default::default()
    };
    let mut raw = line.to_string();
    let keycap = find(regexes::keycap_re(), line);
    let mut had_keycap = false;
    if let Some((ks, ke)) = keycap {
        had_keycap = true;
        let digit: String = line[ks..ke].chars().filter(|c| arabic_digit(*c).is_some()).collect();
        out.count = digit.chars().next().and_then(arabic_digit).unwrap_or(1);
        out.count_defaulted = false;
        raw = regexes::keycap_re().replace_all(line, " ").into_owned();
        if let Some(rx) = regexes::cached(r"^\s*((?:[0-9\u{0660}-\u{0669}]\u{fe0f}?\u{20e3}\s*)+)") {
            if let Ok(Some(c)) = rx.captures(line) {
                if let Some(m) = c.get(1) {
                    let digits: String = regexes::keycap_re()
                        .find_iter(m.as_str())
                        .flatten()
                        .filter_map(|mm| mm.as_str().chars().find(|ch| arabic_digit(*ch).is_some()))
                        .collect();
                    if digits.chars().count() > 1 {
                        let ordered: String = if digits.starts_with('0') {
                            digits.chars().rev().collect()
                        } else {
                            digits
                        };
                        out.count = ordered.parse::<i64>().unwrap_or(out.count);
        out.count_defaulted = false;
                    }
                }
            }
        }
    } else if let Some(rx) = regexes::cached(r"^\s*(\d{1,3})\s*[-.)]?\s+") {
        if let Ok(Some(c)) = rx.captures(line) {
            if let Some(m) = c.get(1) {
                out.count = m.as_str().parse::<i64>().unwrap_or(1);
        out.count_defaulted = false;
            }
            if let Some(m) = c.get(0) {
                raw = line[m.end()..].to_string();
            }
        }
    }
    raw = regexes::emoji_re().replace_all(&raw, "").into_owned();
    let nl = norm(&raw);

    let animal_match = regexes::animal_re().captures(&nl).ok().flatten();
    let mut animal = String::new();
    if let Some(c) = &animal_match {
        if let Some(g) = c.get(1) {
            animal = canon(regexes::ANIMAL_CANON, g.as_str()).unwrap_or_default();
        }
    }
    out.animal_defaulted = animal.is_empty();
    let mut typo_spans: Vec<(usize, usize)> = Vec::new();
    if let Some(c) = &animal_match {
        if let Some(g) = c.get(0) {
            if full(regexes::animal_dual_re(), g.as_str()) && out.count == 1 && !had_keycap {
                out.count = 2;
        out.count_defaulted = false;
            }
            if let Some(rx) = regexes::cached(r"^\s+([0-9\u{0660}-\u{0669}]{1,3})(?![0-9\u{0660}-\u{0669}])") {
                if let Ok(Some(mc)) = rx.captures(&nl[g.end()..]) {
                    if let Some(num) = mc.get(1) {
                        out.count = num.as_str().parse::<i64>().unwrap_or(out.count);
        out.count_defaulted = false;
                        typo_spans.push((g.end() + num.start(), g.end() + num.end()));
                    }
                }
            }
        }
    }
    out.animal = if animal.is_empty() { "خروف".to_string() } else { animal };

    // «وفاء بالنذر» وكل صيغها (بندر / بالندر / بالندز) = الغرض نذر
    if is_match(regexes::nazr_wa_re(), &nl) && !out.purposes.contains(&"نذر".to_string()) {
        out.purposes.push("نذر".to_string());
    }
    for caps in regexes::purpose_start_re().captures_iter(&nl).flatten() {
        if let Some(g) = caps.get(1) {
            if let Some(p) = canon(regexes::PURPOSE_CANON, g.as_str()) {
                if !out.purposes.contains(&p) {
                    out.purposes.push(p);
                }
            }
        }
    }
    let mut cut0 = nl.chars().count();
    for rx in [regexes::an_token(), regexes::int_re()] {
        if let Some((s, _)) = find(rx, &nl) {
            cut0 = cut0.min(s);
        }
    }
    let head_slice: String = nl.chars().take(cut0).collect();
    if let Some(rx) = regexes::cached(r"\S+") {
        for m in rx.find_iter(&head_slice).flatten() {
            let w = m.as_str();
            if full(regexes::animal_re(), w)
                || full(regexes::purpose_start_re(), w)
                || full(regexes::eat_re(), w)
            {
                continue;
            }
            let fp = fuzzy_purpose(w);
            if !fp.is_empty() && !out.purposes.contains(&fp) && (out.purposes.is_empty() || fp == "نذر") {
                out.purposes.push(fp);
                typo_spans.push((m.start(), m.end()));
            }
        }
    }
    if out.purposes.contains(&"نذر".to_string()) && out.purposes.contains(&"صدقة".to_string()) {
        out.purposes.retain(|p| p != "صدقة");
    }

    let mut typo = false;
    let mut fidya_siyam = false;
    if out.purposes.is_empty() {
        let mut cut = nl.chars().count();
        for rx in [regexes::an_token(), regexes::int_re()] {
            if let Some((s, _)) = find(rx, &nl) {
                cut = cut.min(s);
            }
        }
        let head: String = nl.chars().take(cut).collect();
        let fidya = is_match(regexes::fidya_siyam_re(), &head);
        let fida_m = find(regexes::fida_purpose_re(), &head);
        let typo_m = find(regexes::sadaqa_typo_re(), &head);
        if fidya {
            out.purposes.push("صدقة".into());
            fidya_siyam = true;
        } else if fida_m.is_some() {
            out.purposes.push("صدقة".into());
            out.fida = true;
        } else if typo_m.is_some() {
            typo = true;
            out.purposes.push("صدقة".into());
        }
    }
    if out.purposes.is_empty() && is_match(regexes::eat_re(), &nl) {
        out.purposes.push("صدقة".into());
        out.eat_default = true;
    }

    let mut intention;
    let mut rest = String::new();
    let mut is_open = false;
    if let Some((is_, ie)) = find(regexes::int_re(), &nl) {
        let mut head = raw[..is_].to_string();
        let seg_raw = raw[ie..].to_string();
        let seg_nl = &nl[ie..];
        let toks: Vec<(usize, usize)> = regexes::an_token()
            .find_iter(seg_nl)
            .flatten()
            .map(|m| (m.start(), m.end()))
            .collect();
        if !toks.is_empty() {
            let mut t = *toks.last().unwrap();
            if toks.len() > 1 && seg_nl[toks[0].1..t.0].contains('/') {
                t = toks[0];
            }
            intention = seg_raw[..t.0].to_string();
            rest = seg_raw[t.1..].to_string();
        } else {
            let head_norm = norm(&head);
            let ht: Vec<(usize, usize)> = regexes::an_token()
                .find_iter(&head_norm)
                .flatten()
                .map(|m| (m.start(), m.end()))
                .collect();
            if let Some(t) = ht.last() {
                rest = head[t.1..].to_string();
                head = head[..t.0].to_string();
                intention = seg_raw.clone();
            } else {
                intention = seg_raw.clone();
                is_open = true;
            }
        }
        out.intention = intention.clone();
        out.rest = rest.clone();
        out.open = is_open;
        out.leftover = leftover_of(&head, out.fida, fidya_siyam, typo, &typo_spans);
        return out;
    }
    let head = if let Some((s, e)) = find(regexes::an_token(), &nl) {
        let h = raw[..s].to_string();
        rest = raw[e..].to_string();
        h
    } else {
        raw.clone()
    };
    out.rest = rest.clone();
    if out.intention.is_empty() && fidya_siyam {
        out.intention = "فدية صيام".to_string();
    }
    out.leftover = leftover_of(&head, out.fida, fidya_siyam, typo, &typo_spans);
    out
}

/// الكلام الزيادة في سطر البداية (بيروح للملاحظات).
fn leftover_of(head: &str, fida: bool, fidya_siyam: bool, typo: bool, typo_spans: &[(usize, usize)]) -> String {
    let hn = norm(head);
    let mut chars: Vec<char> = head.chars().collect();
    let mut rxs: Vec<&Regex> = vec![
        regexes::animal_re(),
        regexes::purpose_start_re(),
        regexes::eat_re(),
        regexes::org_re(),
        regexes::urgent_re(),
        regexes::filler_re(),
        regexes::nazr_wa_re(),
    ];
    let extra = [
        (fida, regexes::fida_purpose_re()),
        (fidya_siyam, regexes::fidya_siyam_re()),
        (typo, regexes::sadaqa_typo_re()),
    ];
    for (on, rx) in extra {
        if on {
            rxs.push(rx);
        }
    }
    let char_index = |byte_pos: usize| hn[..byte_pos].chars().count();
    for rx in rxs {
        for m in rx.find_iter(&hn).flatten() {
            let a = char_index(m.start());
            let b = char_index(m.end()).min(chars.len());
            for k in a..b {
                chars[k] = ' ';
            }
        }
    }
    for (a, b) in typo_spans {
        let ca = char_index(*a);
        let cb = char_index(*b).min(chars.len());
        for k in ca..cb {
            chars[k] = ' ';
        }
    }
    let joined: String = chars.into_iter().collect();
    let left = joined
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c| " .,-_:/،".contains(c))
        .to_string();
    let has_letters = regexes::cached(r"[\u{0621}-\u{064A}]{2,}")
        .map(|rx| is_match(&rx, &left))
        .unwrap_or(false);
    if has_letters { left } else { String::new() }
}
