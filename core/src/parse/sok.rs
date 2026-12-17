//! «صك» في سطر المتبرع: عدد الصكوك بيتقرأ ويتشال هو والكلمة من الاسم.
//! «صك» / «الصك» = 1، «صكين» / «صكتين» = 2، «صكوك» لوحدها = عدد مش معروف،
//! ومع رقم (٢ أو «اثنين») الرقم هو اللي يتحكم — قبل الكلمة أو بعدها.
//! مفيش ذكر للصكوك = فاضي (مفيش أي قيمة افتراضية).

use super::text::norm;

/// كلمة الصك -> العدد اللي بتحدده لو مفيش رقم جنبها.
const SOK_WORDS: &[(&str, Option<u32>)] = &[
    ("صك", Some(1)),
    ("الصك", Some(1)),
    ("صكين", Some(2)),
    ("الصكين", Some(2)),
    ("صكتين", Some(2)),
    ("الصكتين", Some(2)),
    ("صكوك", None),
    ("الصكوك", None),
];

/// أرقام بالكلام.
const NUMBER_WORDS: &[(&str, u32)] = &[
    ("واحد", 1),
    ("واحده", 1),
    ("اثنين", 2),
    ("اثنان", 2),
    ("اثنتين", 2),
    ("اثنتان", 2),
    ("ثلاثه", 3),
    ("ثلاث", 3),
    ("اربعه", 4),
    ("اربع", 4),
    ("خمسه", 5),
    ("خمس", 5),
    ("سته", 6),
    ("ست", 6),
    ("سبعه", 7),
    ("سبع", 7),
    ("ثمانيه", 8),
    ("ثمان", 8),
    ("تسعه", 9),
    ("تسع", 9),
    ("عشره", 10),
    ("عشر", 10),
];

/// بيشيل علامات الترقيم من طرف الكلمة (أقواس، شرطات، فواصل…).
fn clean_token(tok: &str) -> String {
    tok.trim_matches(|c: char| {
        "()[]{}«»\"'*،,.،:؛-–—/\\|".contains(c)
    })
    .to_string()
}

/// رقم من الأرقام العربية/الفارسية/الإنجليزية، أو None.
fn digits_value(tok: &str) -> Option<u32> {
    let mut out = String::new();
    for ch in tok.chars() {
        let d = match ch {
            '0'..='9' => ch,
            '\u{0660}'..='\u{0669}' => char::from_u32('0' as u32 + (ch as u32 - 0x0660))?,
            '\u{06F0}'..='\u{06F9}' => char::from_u32('0' as u32 + (ch as u32 - 0x06F0))?,
            _ => return None,
        };
        out.push(d);
    }
    if out.is_empty() {
        return None;
    }
    out.parse::<u32>().ok()
}

/// الكلمة دي رقم صكوك؟ (أرقام أو كلام)
fn number_of(tok: &str) -> Option<u32> {
    let t = clean_token(tok);
    if t.is_empty() {
        return None;
    }
    if let Some(n) = digits_value(&t) {
        return Some(n);
    }
    let n = norm(&t);
    NUMBER_WORDS
        .iter()
        .find(|(w, _)| norm(w) == n)
        .map(|(_, v)| *v)
}

/// بيرجع (النص من غير كلمة الصك ورقمها، عدد الصكوك كنص أو فاضي).
pub fn extract_sok(text: &str) -> (String, String) {
    let toks: Vec<&str> = text.split_whitespace().collect();
    let mut drop = vec![false; toks.len()];
    let mut count: Option<u32> = None;
    for i in 0..toks.len() {
        let t = clean_token(toks[i]);
        if t.is_empty() {
            continue;
        }
        let tn = norm(&t);
        let Some((_, def)) = SOK_WORDS.iter().find(|(w, _)| norm(w) == tn) else {
            continue;
        };
        let mut c = *def;
        // الرقم بعد الكلمة الأول، وبعدها اللي قبلها
        let mut took = false;
        if i + 1 < toks.len() {
            if let Some(n) = number_of(toks[i + 1]) {
                c = Some(n);
                drop[i + 1] = true;
                took = true;
            }
        }
        if !took && i > 0 && !drop[i - 1] {
            if let Some(n) = number_of(toks[i - 1]) {
                c = Some(n);
                drop[i - 1] = true;
            }
        }
        drop[i] = true;
        if count.is_none() {
            count = c;
        }
    }
    if !drop.iter().any(|x| *x) {
        return (text.to_string(), String::new());
    }
    let kept: Vec<&str> = toks
        .iter()
        .enumerate()
        .filter(|(i, _)| !drop[*i])
        .map(|(_, t)| *t)
        .collect();
    let mut out = kept.join(" ");
    out = out
        .trim()
        .trim_matches(|c: char| " -–—،,:؛".contains(c))
        .trim()
        .to_string();
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }
    (out, count.map(|n| n.to_string()).unwrap_or_default())
}
