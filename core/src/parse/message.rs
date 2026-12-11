//! طبقة الرسائل: تنظيف النص، تقطيع رسائل واتساب، وفلترة سطور التعليق.

use fancy_regex::Regex;

use super::regexes;
use super::text::{cmp_text, norm};

/// كلمات لو جه قبل الترحم مانحولش الصيغة.
const RAHMA_SKIP_PREV: &[&str] = &["ربنا", "اللهم", "يارب", "ربي", "الهي", "شاء", "ان", "وان"];
/// تعليقات إضافية بيضيفها المستخدم (فاضية في الأصل).
const CHATTER_EXTRA: &[&str] = &[];

fn sub(rx: &Regex, s: &str, rep: &str) -> String {
    rx.replace_all(s, rep).into_owned()
}

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn full_match(rx: &Regex, s: &str) -> bool {
    rx.find(s)
        .ok()
        .flatten()
        .map(|m| m.start() == 0 && m.end() == s.len())
        .unwrap_or(false)
}

/// توحيد صيغ الترحم بعد الاسم (رحمه الله / رحمها الله ...).
pub fn canon_rahma(text: &str) -> String {
    let mut out = text.to_string();
    let heads = ["رحمة الله علي", "رحم", "رحم", "رحم"];
    let tails = ["", " الله", " الله", " الله"];
    for (i, pat) in regexes::_RAHMA_CANON_RULES.iter().enumerate() {
        let rx = match regexes::cached(pat) {
            Some(r) => r,
            None => continue,
        };
        let nt = norm(&out);
        let mut hits: Vec<(usize, usize, String)> = Vec::new();
        for m in rx.find_iter(&nt).flatten() {
            let before = &out[..m.start()];
            if !is_match(regexes::has_letter(), before) {
                continue;
            }
            let prev: Vec<String> = norm(before).split_whitespace().map(|s| s.to_string()).collect();
            if let Some(last) = prev.last() {
                let trimmed: String = last.trim_matches(|c| ".,،:;()-".contains(c)).to_string();
                if RAHMA_SKIP_PREV.iter().any(|w| *w == trimmed) {
                    continue;
                }
            }
            let prn = rx
                .captures(&nt)
                .ok()
                .flatten()
                .and_then(|c| c.name("p").map(|p| p.as_str().to_string()))
                .unwrap_or_default();
            hits.push((m.start(), m.end(), format!("{}{}{}", heads[i], prn, tails[i])));
        }
        for (start, end, rep) in hits.into_iter().rev() {
            out = format!("{}{}{}", &out[..start], rep, &out[end..]);
        }
    }
    for pat in regexes::_RAHMA_TAIL_RULES {
        let rx = match regexes::cached(pat) {
            Some(r) => r,
            None => continue,
        };
        let nt = norm(&out);
        let mut hits: Vec<(usize, usize, String)> = Vec::new();
        for caps in rx.captures_iter(&nt).flatten() {
            let whole = match caps.get(0) {
                Some(m) => m,
                None => continue,
            };
            if !is_match(regexes::has_letter(), &out[..whole.start()]) {
                continue;
            }
            if let Some(r) = caps.name("r") {
                hits.push((whole.start(), whole.end(), out[r.start()..r.end()].to_string()));
            }
        }
        for (start, end, rep) in hits.into_iter().rev() {
            out = format!("{}{}{}", &out[..start], rep, &out[end..]);
        }
    }
    out
}

/// "مع الإطعام" -> "بالاطعام"، و"بالاطعام مع" -> "بالاطعام عن".
pub fn eat_with_to_an(s: &str) -> String {
    let mut out = s.to_string();
    let nt = norm(&out);
    let mut hits: Vec<(usize, usize)> = regexes::eat_with_prefix_re()
        .find_iter(&nt)
        .flatten()
        .map(|m| (m.start(), m.end()))
        .collect();
    for (a, b) in hits.drain(..).rev() {
        out = format!("{}بالاطعام{}", &out[..a], &out[b..]);
    }
    let nt = norm(&out);
    let mut hits: Vec<(usize, usize)> = Vec::new();
    if let Ok(caps) = regexes::eat_with_re().captures_iter(&nt).collect::<Result<Vec<_>, _>>() {
        for c in caps {
            if let Some(w) = c.name("w") {
                hits.push((w.start(), w.end()));
            }
        }
    }
    for (a, b) in hits.drain(..).rev() {
        out = format!("{}عن{}", &out[..a], &out[b..]);
    }
    out
}

/// تنظيف نص الرسائل قبل التحليل (نفس clean_text).
/// كلمة بعد «من» معناها إنها مش حرف ربط لاسم (مالها / من كل / من عند ...).
fn min_next_stop(w: &str) -> bool {
    if w.is_empty() {
        return true;
    }
    let bare = if w.starts_with("ال") && w.chars().count() > 4 {
        &w["ال".len()..]
    } else {
        w
    };
    let hit = |x: &str| {
        regexes::MIN_NEXT_STOP.contains(&x)
            || regexes::MIN_NEXT_STEM.iter().any(|s| x.starts_with(s))
    };
    hit(w) || hit(bare)
}

/// هل اللي قبل «من» فيه نوع/غرض/إطعام/بنية؟
fn min_head_before(t: &str) -> bool {
    is_match(regexes::animal_re(), t)
        || is_match(regexes::purpose_re(), t)
        || is_match(regexes::eat_re(), t)
        || is_match(regexes::int_re(), t)
}

fn trim_word(t: &str) -> &str {
    t.trim_matches(|c| ".,،:;()-".contains(c))
}

/// آخر كلمة قبل «من» (بعد التنظيف).
fn min_word_before(t: &str) -> &str {
    t.split_whitespace().last().map(trim_word).unwrap_or("")
}

/// «من» في مكان «عن» -> «عن».
///
/// بتحصل بعد نوع/غرض/إطعام/بنية، أو لما «من» تبقى في آخر سطر العنوان أو سطر
/// لوحده والاسم بعدها، عشان الاسم يتفصل صح وميروحش لا في الاسم ولا في الملاحظات.
fn min_to_an(s: &str) -> String {
    let lines: Vec<&str> = s.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let mut new_line = (*line).to_string();
        let n = norm(line);
        if let Ok(Some(m)) = regexes::_min_an_re().find(&n) {
            let before = &n[..m.start()];
            let toks: Vec<&str> = n[m.end()..].split_whitespace().collect();
            let nxt = toks.first().map(|t| trim_word(t)).unwrap_or("");
            let alone = before.trim_matches(|c| " .,،:;-".contains(c)).is_empty() && toks.is_empty();
            let head = min_head_before(before);
            // «لكل من ...» / «كل من ...»: «من» هنا تبعيض، مش «عن»
            let blocked = regexes::MIN_BEFORE_BLOCK.contains(&min_word_before(before));
            let ok = if alone {
                true
            } else if blocked {
                false
            } else if head && !nxt.is_empty() {
                !min_next_stop(nxt) && !regexes::MIN_NEXT_NOT_NAME.contains(&nxt)
            } else if head {
                // «من» في آخر سطر العنوان والاسم في السطر اللي بعده
                lines[i + 1..]
                    .iter()
                    .find(|l| !l.trim().is_empty())
                    .map(|next| {
                        norm(next)
                            .split_whitespace()
                            .next()
                            .map(|w| {
                                let w = trim_word(w);
                                !min_next_stop(w) && !regexes::MIN_NEXT_NOT_NAME.contains(&w)
                            })
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            } else {
                false
            };
            if ok {
                new_line = format!("{}عن{}", &line[..m.start()], &line[m.end()..]);
            }
        }
        out.push(new_line);
    }
    out.join("\n")
}

pub fn clean_text(s: &str) -> String {
    let mut s = regexes::_strip_chars().replace_all(s, "").into_owned();
    s = s.replace('\u{a0}', " ");
    s = s.replace("\r\n", "\n").replace('\r', "\n");
    s = s.replace('*', "");
    for (cp, rep) in regexes::_FIX_CHARS {
        if let Some(ch) = char::from_u32(*cp) {
            s = s.replace(ch, rep);
        }
    }
    s = sub(regexes::from_re(), &s, "عن");
    // «من» مكتوبة مكان «عن» (بعد نوع/غرض/إطعام/بنية أو سطر «من» لوحده) -> «عن»
    s = min_to_an(&s);
    let s = s.split('\n').map(canon_rahma).collect::<Vec<_>>().join("\n");
    eat_with_to_an(&s)
}

/// تقطيع رسائل واتساب على الهيدر (نفس split_messages).
pub fn split_messages(text: &str) -> Vec<String> {
    let rx = regexes::header_re();
    let matches: Vec<(usize, usize)> = rx
        .find_iter(text)
        .flatten()
        .map(|m| (m.start(), m.end()))
        .collect();
    if matches.is_empty() {
        return vec![text.to_string()];
    }
    let mut parts: Vec<String> = Vec::new();
    if !text[..matches[0].0].trim().is_empty() {
        parts.push(text[..matches[0].0].to_string());
    }
    for (i, (_, end)) in matches.iter().enumerate() {
        let stop = if i + 1 < matches.len() { matches[i + 1].0 } else { text.len() };
        parts.push(sub(regexes::forwarded_re(), &text[*end..stop], ""));
    }
    parts
}

/// هل السطر ده سطر بداية سجل (نوع + غرض)؟
pub fn is_start_line(line: &str) -> bool {
    let nl = norm(line);
    let has_purpose = is_match(regexes::purpose_re(), &nl) || is_match(regexes::eat_re(), &nl);
    if is_match(regexes::animal_re(), &nl) {
        return has_purpose;
    }
    let num_rx = regexes::cached(r"^\s*\d{1,3}\s*[-.)]?\s+").expect("num");
    let starts_with_number = is_match(regexes::keycap_re(), line) || is_match(&num_rx, line);
    has_purpose && is_match(regexes::an_token(), &nl) && starts_with_number
}

/// هل النص ده اسم جهة مستهدفة؟
pub fn is_cat_text(s: &str) -> bool {
    let n = cmp_text(s);
    if is_match(regexes::org_re(), &n) {
        return true;
    }
    regexes::CATEGORIES.iter().any(|c| n.contains(&cmp_text(c)))
}

/// سطر تعليق في الجروب (مش بيانات).
pub fn is_chatter_line(line: &str) -> bool {
    let raw = line.trim();
    if raw.is_empty() {
        return false;
    }
    if is_match(regexes::system_re(), raw) {
        return true;
    }
    if CHATTER_EXTRA.iter().any(|x| cmp_text(raw) == cmp_text(x)) {
        return true;
    }
    if is_start_line(raw) || is_cat_text(raw) {
        return false;
    }
    let n: String = norm(raw)
        .trim_matches(|c| " .،,-_!~".contains(c))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if n.is_empty() || n.split_whitespace().count() > 8 {
        return false;
    }
    regexes::CHATTER_RES
        .iter()
        .filter_map(|p| regexes::cached(p))
        .any(|rx| full_match(&rx, &n))
}

/// يشيل سطور التعليقات من البلوك، ويرجّع (السطور، عدد المشال).
pub fn drop_chatter(lines: &[String]) -> (Vec<String>, usize) {
    let kept: Vec<String> = lines.iter().filter(|l| !is_chatter_line(l)).cloned().collect();
    let dropped = lines.len() - kept.len();
    (kept, dropped)
}
