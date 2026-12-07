//! توصيات الذبح: ولد/بنت/ذكر/أنثى، "ضروري ..." (أي يوم)، "ورقتين منفصلتين".
//! نقل حرفي لدوال محرك الدارت (`_slStrip`, `_slFold`, `extractSlaughterFromLine`,
//! `extractSlaughterLines`) عشان المخرجات تفضل زي ما هي بالظبط.

use super::regexes;
use std::collections::HashSet;

const GENDER: [&str; 8] = ["ولد", "بنت", "ذكر", "دكر", "انثي", "انثا", "انتي", "انسي"];

const REL: [&str; 11] = [
    "اليوم", "انهارده", "النهارده", "انهاردا", "النهاردا", "بكره", "بكرا", "غدا", "غد", "الغد",
    "بعد",
];

const DAYS: [&str; 13] = [
    "السبت", "الاحد", "الاثنين", "الاتنين", "الثلاثاء", "الثلاثا", "التلات", "الاربعاء",
    "الاربعا", "الاربع", "الخميس", "الجمعه", "الجمعا",
];

const FILL: [&str; 5] = ["جدا", "يوم", "و", "في", "ال"];

/// بيشيل التشكيل والتطويل (بيغيّر الطول).
fn strip(s: &str) -> String {
    s.chars()
        .filter(|c| {
            let c = *c as u32;
            !((0x064B..=0x065F).contains(&c) || c == 0x0670 || c == 0x0640)
        })
        .collect()
}

/// تطبيع بنفس الطول (كل حرف بيتحوّل لحرف واحد، فالأماكن ثابتة).
fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' | 'ئ' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            c => c,
        })
        .collect()
}

fn edit1(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if (a.len() as i64 - b.len() as i64).abs() > 1 {
        return false;
    }
    let (mut i, mut j, mut diff) = (0usize, 0usize, 0i32);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        diff += 1;
        if diff > 1 {
            return false;
        }
        if a.len() > b.len() {
            i += 1;
        } else if a.len() < b.len() {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    diff + (a.len() - i) as i32 + (b.len() - j) as i32 <= 1
}

fn in_vocab(t: &str, vocab: &[&str]) -> bool {
    if vocab.contains(&t) {
        return true;
    }
    if t.chars().count() < 5 {
        return false;
    }
    vocab
        .iter()
        .any(|v| v.chars().count() >= 5 && edit1(t, v))
}

/// سطر كله كلمات توقيت/استعجال بأي ترتيب.
fn is_time_line(toks: &[&str]) -> bool {
    if toks.is_empty() || toks.len() > 7 {
        return false;
    }
    let mut key = false;
    for t in toks {
        if t.starts_with("ضرور") && t.chars().count() <= 8 {
            key = true;
        } else if in_vocab(t, &REL) {
            if *t != "بعد" {
                key = true;
            }
        } else if in_vocab(t, &DAYS) || FILL.contains(t) || *t == "بعد" {
            // مسموح
        } else {
            return false;
        }
    }
    key
}

fn gender_set() -> HashSet<&'static str> {
    GENDER.iter().copied().collect()
}

/// بيطلّع توصيات الذبح من سطر واحد: (السطر بعد الشيل، التوصيات المطلوعة).
pub fn extract_from_line(line: &str) -> (String, Vec<String>) {
    let raw = strip(line);
    let folded = fold(&raw);
    let mut found: Vec<String> = Vec::new();
    let mut rest = raw.clone();

    let toks: Vec<&str> = folded
        .split(|c: char| c.is_whitespace() || "،,؛;.-_/|:".contains(c))
        .filter(|t| !t.is_empty())
        .collect();

    let g = gender_set();
    if !toks.is_empty() && toks.len() <= 3 && toks.iter().all(|t| g.contains(t) || *t == "و") {
        return (String::new(), vec![raw.trim().to_string()]);
    }
    if is_time_line(&toks) {
        return (String::new(), vec![raw.trim().to_string()]);
    }
    if let Some(rx) = regexes::cached(r"^\s*(?:يتم\s+)?(?:ال)?ذبح\s+(?:في|عند|ب|داخل|على)") {
        if rx.is_match(&folded).unwrap_or(false) {
            return (String::new(), vec![raw.trim().to_string()]);
        }
    }

    // ورقتين منفصلتين
    let papers = regexes::cached(r"ورقت(?:ين|ان|ي)\s*منفصل\S*|ورقتين|ورقتان");
    if let Some(rx) = papers {
        if let Ok(Some(pm)) = rx.find(&folded) {
            let (s, e) = (pm.start(), pm.end());
            let stripped = rx.replace_all(&folded, "").into_owned();
            let only = regexes::cached(r"[\s\-:.،]+")
                .map(|r2| r2.replace_all(&stripped, "").into_owned())
                .unwrap_or_default()
                .is_empty();
            if only {
                return (String::new(), vec![raw.trim().to_string()]);
            }
            if raw.is_char_boundary(s) && raw.is_char_boundary(e) {
                found.push(raw[s..e].trim().to_string());
                rest = format!("{}{}", &raw[..s], &raw[e..]);
            }
        }
    }

    // ضروري ... لحد آخر السطر (بحد 6 كلمات)
    let f2 = fold(&rest);
    let urgent = regexes::cached(r"ضرور\S{0,2}");
    if let Some(rx) = urgent {
        if let Ok(Some(um)) = rx.find(&f2) {
            let start = um.start();
            if rest.is_char_boundary(start) {
                let tail = &rest[start..];
                let words: Vec<&str> = tail.split_whitespace().collect();
                let phrase = words.iter().take(6).cloned().collect::<Vec<_>>().join(" ");
                let consumed = words.len() <= 6;
                found.push(phrase.trim().to_string());
                rest = if consumed {
                    rest[..start].to_string()
                } else {
                    format!("{}{}", &rest[..start], words[6..].join(" "))
                };
            }
        }
    }

    let out_line = if rest.trim().is_empty() {
        String::new()
    } else if found.is_empty() {
        line.to_string()
    } else {
        rest.trim().to_string()
    };
    (out_line, found)
}

/// على قايمة أسطر: بيشيل سطور/جمل التوصيات ويضيفها لـ out.
pub fn extract_lines(lines: &[String], out: &mut Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for l in lines {
        let (kept_line, found) = extract_from_line(l);
        for f in &found {
            if !f.is_empty() && !out.contains(f) {
                out.push(f.clone());
            }
        }
        if found.is_empty() {
            kept.push(l.clone());
        } else if !kept_line.trim().is_empty() {
            kept.push(kept_line);
        }
    }
    kept
}
