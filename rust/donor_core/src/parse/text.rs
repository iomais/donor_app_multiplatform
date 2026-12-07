//! طبقة النص: نفس دوال التطبيع في البرنامج الأصلي (بايثون) بالحرف.

use fancy_regex::Regex;
use unicode_normalization::UnicodeNormalization;

use super::regexes;

/// تطبيق خريطة محارف (كل مفتاح محرف واحد ومخرجه محرف واحد، فالطول ما بيتغيّرش).
fn translate(s: &str, map: &[(u32, &str)]) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let cp = ch as u32;
        match map.iter().find(|(k, _)| *k == cp) {
            Some((_, rep)) => out.push_str(rep),
            None => out.push(ch),
        }
    }
    out
}

/// توحيد الحروف للمقارنة فقط (نفس طول النص الأصلي).
pub fn norm(s: &str) -> String {
    translate(s, regexes::_NORM_MAP)
}

/// تصحيح المحارف الفارسية/المصرية في النص (ك ← ك، ه ← ة ...) زي الأصل.
pub fn fix_chars(s: &str) -> String {
    translate(s, regexes::_FIX_CHARS)
}

/// تطبيع للمقارنة بلا تشكيل ولا مسافات ولا همزات مختلفة.
pub fn norm_ar(s: &str) -> String {
    let nfkc: String = s.nfkc().collect();
    let mut out = String::with_capacity(nfkc.len());
    for ch in nfkc.chars() {
        let cp = ch as u32;
        // Mn/Me/Cf/Cc: تشكيل ورموز خفية ومحارف تحكم، والتطويل
        if cp == 0x0640 || cp < 0x20 || (0x7f..=0x9f).contains(&cp) {
            continue;
        }
        if is_mark(ch) || is_format(ch) || ch.is_whitespace() {
            continue;
        }
        out.push(ch);
    }
    out.replace('أ', "ا")
        .replace('إ', "ا")
        .replace('آ', "ا")
        .replace('ٱ', "ا")
        .replace('ى', "ي")
        .replace('ی', "ي")
        .replace('ئ', "ي")
        .replace('ة', "ه")
        .replace('ک', "ك")
}

fn is_mark(ch: char) -> bool {
    matches!(ch as u32,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A
        | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x06DF..=0x06E4
        | 0x06E7..=0x06E8 | 0x06EA..=0x06ED | 0x0711 | 0x0730..=0x074A
        | 0x07A6..=0x07B0 | 0x0816..=0x082D | 0x08D3..=0x08FF | 0x20D0..=0x20F0
        | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F)
}

fn is_format(ch: char) -> bool {
    matches!(ch as u32,
        0x00AD | 0x061C | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064
        | 0x2066..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB)
}

/// نص للمقارنة: شيل محارف الزينة ثم التطبيع ثم مسافة واحدة.
pub fn cmp_text(s: &str) -> String {
    let stripped = regexes::_strip_chars().replace_all(s, "").into_owned();
    norm(&stripped).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// شيل كل ما يطابق النمط (على النسخة الموحدة) من النص الأصلي، ويرجّع (النص، اللي اتشال).
pub fn remove_norm(text: &str, rx: &Regex) -> (String, Vec<String>) {
    let nt = norm(text);
    let mut out = String::with_capacity(text.len());
    let mut found = Vec::new();
    let mut last = 0usize;
    for m in rx.find_iter(&nt).flatten() {
        out.push_str(&text[last..m.start()]);
        out.push(' ');
        found.push(text[m.start()..m.end()].to_string());
        last = m.end();
    }
    out.push_str(&text[last..]);
    (out, found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_keeps_length() {
        let s = "أحمد محمود";
        assert_eq!(norm(s).chars().count(), s.chars().count());
    }

    #[test]
    fn cmp_collapses() {
        assert_eq!(cmp_text("  أحمد   محمود "), "احمد محمود");
    }
}
