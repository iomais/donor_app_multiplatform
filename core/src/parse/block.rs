//! تجهيز أسطر البلوك قبل تحليل السجل: دمج سطر البداية، الغرض المتأخر، وحدود السجل.

use fancy_regex::Regex;

use super::message::{is_cat_text, is_start_line};
use super::regexes;
use super::text::{cmp_text, norm};

/// أول كلمة بتدل إن السطر ده اسم جهة متعاونة.
const COOP_PREFIXES: &[&str] = &["فريق", "جروب", "مجموعه", "جمعيه"];

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn full(rx: &Regex, s: &str) -> bool {
    rx.find(s)
        .ok()
        .flatten()
        .map(|m| m.start() == 0 && m.end() == s.len())
        .unwrap_or(false)
}

/// هل النص ده شكله جهة متعاونة؟
pub fn is_coop_text(s: &str) -> bool {
    let n = cmp_text(s);
    if regexes::COOP_OPTIONS
        .iter()
        .any(|pair| pair.first().map(|kw| n.contains(&cmp_text(kw))).unwrap_or(false))
    {
        return true;
    }
    n.split_whitespace()
        .next()
        .map(|t| COOP_PREFIXES.contains(&t))
        .unwrap_or(false)
}

/// سطر أرقام بس (تليفون)؟
pub fn is_phone_line(s: &str) -> bool {
    !is_match(regexes::has_letter(), s) && s.chars().filter(|c| c.is_ascii_digit()).count() >= 9
}

/// "1️⃣ بقرة" وتحتها "عقيقة بالاطعام عن كل من" = سطر بداية واحد.
pub fn join_split_start(lines: &[String]) -> Vec<String> {
    let mut out = lines.to_vec();
    let num_rx = regexes::cached(r"^\s*\d{1,3}\s*[-.)]?\s+").expect("num");
    for i in 0..out.len() {
        let l = out[i].clone();
        let nl = norm(&l);
        let is_animal_only = is_match(regexes::animal_re(), &nl)
            && !(is_match(regexes::purpose_re(), &nl) || is_match(regexes::eat_re(), &nl))
            && (is_match(regexes::keycap_re(), &l) || is_match(&num_rx, &l));
        if !is_animal_only {
            continue;
        }
        let mut j = i + 1;
        while j < out.len() && !is_match(regexes::has_letter(), &out[j]) {
            j += 1;
        }
        if j < out.len() {
            let nj = norm(&out[j]);
            if (is_match(regexes::purpose_re(), &nj) || is_match(regexes::eat_re(), &nj))
                && !is_match(regexes::animal_re(), &nj)
            {
                out[i] = format!("{} {}", l.trim_end(), out[j].trim());
                out[j] = String::new();
            }
        }
    }
    out
}

/// الغرض المتأخر في سطر تحت الاسم: يترجّع لسطر البداية قبل "عن".
pub fn join_late_purpose(lines: &[String]) -> Vec<String> {
    let mut out = lines.to_vec();
    let head_rx = regexes::cached(r"(?<!\S)عن(?=[\s/:.…،,؛]|$)").expect("an");
    let tok_rx = regexes::cached(r"^\s*(\S+)\s*(.*)$").expect("tok");
    for i in 0..out.len() {
        let l = out[i].clone();
        let nl = norm(&l);
        if !(is_match(regexes::animal_re(), &nl)
            && is_match(regexes::an_token(), &nl)
            && !(is_match(regexes::purpose_re(), &nl) || is_match(regexes::eat_re(), &nl)))
        {
            continue;
        }
        let mo = match head_rx.find(&l).ok().flatten() {
            Some(m) => m,
            None => continue,
        };
        let mut seen = 0;
        for j in (i + 1)..out.len() {
            if out[j].trim().is_empty() {
                continue;
            }
            seen += 1;
            if seen > 4 || is_match(regexes::animal_re(), &norm(&out[j])) {
                break;
            }
            let caps = match tok_rx.captures(&out[j]).ok().flatten() {
                Some(c) => c,
                None => continue,
            };
            let first = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            let second = caps.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
            if full(regexes::purpose_start_re(), &norm(&first)) {
                out[i] = format!("{}{} {}", &l[..mo.start()], first, &l[mo.start()..]);
                out[j] = second;
                break;
            }
        }
    }
    out
}

/// فين بتبدأ مقدمة السجل اللي بعده (مؤسسة أمة واحدة / ضروري / رقم...).
pub fn find_cut(seg: &[String]) -> usize {
    let mut j = seg.len();
    for idx in (0..seg.len()).rev() {
        if is_match(regexes::org_re(), &norm(&seg[idx])) {
            j = idx;
            break;
        }
    }
    let mut cut = j;
    if j < seg.len() && is_match(regexes::coop_re(), norm(&seg[j]).trim_start()) {
        let mut k = j as i64 - 1;
        while k >= 0 && seg[k as usize].trim().is_empty() {
            k -= 1;
        }
        if k >= 0 {
            let line = &seg[k as usize];
            if is_coop_text(line) && !is_cat_text(line) {
                cut = k as usize;
            }
        }
    }
    // بنعدّي السطور الفاضية وأرقام التليفون بس. سطر «ضروري …» آخر الرسالة
    // بيخص السجل اللي قبله (توصية ذبح)، مش مقدمة السجل اللي بعده.
    while cut >= 1 {
        let prev = &seg[cut - 1];
        if !prev.trim().is_empty() && !is_phone_line(prev) {
            break;
        }
        cut -= 1;
    }
    cut
}

/// حدود السجل: بدايات الأسطر (سطر بداية لكل سجل).
pub fn start_indexes(lines: &[String]) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| is_start_line(l))
        .map(|(i, _)| i)
        .collect()
}
