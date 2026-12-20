//! نصوص السجل زي ما الواجهة بتبنيها (نفس display.dart) — العنوان وسطر كل متبرع والملاحظات
//! واسم المؤسسة وأرقام التواصل.

use serde_json::Value;

pub const CONTACT_LABEL: &str = "للتواصل واتس";
pub const COOP_LABEL: &str = "بالتعاون مع:";
pub const ORG_NAME: &str = "مؤسسة أمة واحدة";
pub const ORG_NAME_NOOR: &str = "مؤسسة نور البخاري";
pub const PHONES: [&str; 2] = ["01000374776", "01030542544"];
pub const PHONES_NOOR: [&str; 1] = ["01559881414"];
pub const PHONES_QAWAFEL: [&str; 1] = ["01096795555"];
pub const CATEGORY_NOOR_KEYWORD: &str = "نور البخاري";
pub const COOP_QAWAFEL_KEYWORD: &str = "قوافل الخير";
pub const CATEGORY_QAWAFEL_KEYWORD: &str = "ش/ايهاب";
pub const NOTES_EMOJI: &str = "🤲 ";
pub const MARTYR_SUFFIX: &str = " بإذن الله";
pub const TITLE2_SEPARATOR: &str = "/ ";

pub fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string().trim_matches('"').trim().to_string(),
    }
}

pub fn int_of(v: Option<&Value>, fallback: i64) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(fallback),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(fallback),
        Some(Value::Bool(b)) => {
            if *b {
                1
            } else {
                0
            }
        }
        _ => fallback,
    }
}

/// تطبيع للمقارنة: نشيل التشكيل والتطويل والمسافات ونوحّد الألف والياء والتاء.
pub fn norm_ar(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        let c = ch as u32;
        let drop = (0x064B..=0x065F).contains(&c)
            || c == 0x0670
            || (0x06D6..=0x06ED).contains(&c)
            || c == 0x0640
            || (0x200B..=0x200F).contains(&c)
            || c == 0xFEFF
            || c < 0x20
            || ch.is_whitespace();
        if drop {
            continue;
        }
        out.push(match ch {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' | 'ی' | 'ئ' => 'ي',
            'ة' => 'ه',
            'ک' => 'ك',
            _ => ch,
        });
    }
    out
}

fn lookup(table: &'static [(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

pub fn animal_text(animal: &str, quantity: Option<&Value>) -> String {
    let a = animal.trim();
    let raw = int_of(quantity, 1);
    let n = if raw <= 0 { 1 } else { raw };
    if n <= 1 {
        return a.to_string();
    }
    if n == 2 {
        if let Some(d) = lookup(donor_core::tables::DUALS, a) {
            return d.to_string();
        }
        return format!("{n} {a}");
    }
    if n <= 10 {
        if let Some(p) = lookup(donor_core::tables::PLURALS, a) {
            return format!("{n} {p}");
        }
    }
    format!("{n} {a}")
}

pub fn purpose_text(purpose: &str) -> String {
    let p = purpose.trim();
    if p.is_empty() || p == "أضحية" {
        return "أضحية".to_string();
    }
    if matches!(p, "عقيقة" | "نذر" | "صدقة") {
        return format!("{p} بالإطعام");
    }
    p.to_string()
}

/// أرقام عربية-هندية للعنوان (٣ مش 3)
fn ar_digits(n: i64) -> String {
    n.to_string()
        .chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap_or(c),
            other => other,
        })
        .collect()
}

/// عنوان «تعدد الأنواع»: سطر أول بالأعداد والأنواع مربوطة بـ«و»،
/// وسطر تاني بالغرض (أو الأغراض لو مختلفة) + النية + «عن:».
fn types_title(record: &Value, types: &[Value]) -> String {
    let mut line1: Vec<String> = Vec::new();
    let mut purposes: Vec<String> = Vec::new();
    for t in types {
        let animal = text_of(t.get("animal"));
        if animal.is_empty() {
            continue;
        }
        let q = int_of(t.get("quantity"), 1);
        let q = if q <= 0 { 1 } else { q };
        line1.push(format!("{} {}", ar_digits(q), animal));
        let p = purpose_text(&text_of(t.get("purpose")));
        if !p.is_empty() && !purposes.contains(&p) {
            purposes.push(p);
        }
    }
    if line1.is_empty() {
        return String::new();
    }
    let donors = record
        .get("donors")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut parts: Vec<String> = Vec::new();
    if !purposes.is_empty() {
        parts.push(purposes.join(" و "));
    }
    let intention = text_of(record.get("intention"));
    if !intention.is_empty() {
        parts.push(format!("بنية {intention}"));
    }
    parts.push(if donors.len() > 1 { "عن كلا من".into() } else { "عن".into() });
    let mut t1 = text_of(record.get("title1"));
    if t1.is_empty() {
        if let Some(d) = donors.first() {
            t1 = text_of(d.get("title1"));
        }
    }
    if !t1.is_empty() {
        t1 = donor_core::titles::with_bidn(&t1);
        parts.push(t1);
    }
    let mut line2 = parts.join(" ");
    if !line2.ends_with(':') {
        line2.push(':');
    }
    format!("{}\n{line2}", line1.join(" و "))
}

pub fn title_sentence(record: &Value) -> String {
    let override_title = text_of(record.get("override_title"));
    if !override_title.is_empty() {
        return override_title;
    }
    // تعدد الأنواع: عنوان من سطرين — الأعداد والأنواع، وبعدها الغرض والنية
    if let Some(types) = record.get("types").and_then(|v| v.as_array()) {
        if types.len() > 1 {
            let t = types_title(record, types);
            if !t.is_empty() {
                return t;
            }
        }
    }
    let donors = record
        .get("donors")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut parts: Vec<String> = Vec::new();
    parts.push(animal_text(
        &text_of(record.get("animal")),
        record.get("quantity"),
    ));
    parts.push(purpose_text(&text_of(record.get("purpose"))));
    let intention = text_of(record.get("intention"));
    if !intention.is_empty() {
        parts.push(format!("بنية {intention}"));
    }
    parts.push(if donors.len() > 1 { "عن كلا من".into() } else { "عن".into() });
    let mut t1 = text_of(record.get("title1"));
    if t1.is_empty() {
        if let Some(d) = donors.first() {
            t1 = text_of(d.get("title1"));
        }
    }
    if !t1.is_empty() {
        t1 = donor_core::titles::with_bidn(&t1);
        parts.push(t1);
    }
    let mut out = parts
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    // سطر العنوان في القاعدة بينتهي بنقطتين بعد «عن» / «عن كلا من»
    if !out.is_empty() && !out.ends_with(':') {
        out.push(':');
    }
    out
}

/// سطر المرافق («و عائلته» / «وأسرته» / «وال بيته») تحت اسم المتبرع.
pub fn companion_line(donor: &Value) -> String {
    text_of(donor.get("companion")).trim().to_string()
}

/// سطر المتبرع كامل: الاسم، ومعه المرافق لو الكور قال إنه على نفس السطر.
pub fn donor_line_full(donor: &Value, first: bool) -> String {
    let line = donor_line(donor, first);
    if donor_core::card::companion_inline(donor) {
        format!("{} {}", line, companion_line(donor)).trim().to_string()
    } else {
        line
    }
}

pub fn donor_line(donor: &Value, first: bool) -> String {
    let name = text_of(donor.get("name"));
    let t1 = text_of(donor.get("title1"));
    let t2 = text_of(donor.get("title2"));
    let mut head = String::new();
    if !t1.is_empty() && !first {
        head.push_str(&t1);
        head.push(' ');
    }
    if !t2.is_empty() {
        head.push_str(&t2);
        head.push_str(TITLE2_SEPARATOR);
    }
    format!("{head}{name}").trim().to_string()
}

pub fn is_noor(record: &Value) -> bool {
    norm_ar(&text_of(record.get("category"))).contains(&norm_ar(CATEGORY_NOOR_KEYWORD))
}

pub fn org_name_for(record: &Value) -> String {
    if is_noor(record) {
        return ORG_NAME_NOOR.to_string();
    }
    let over = text_of(record.get("org_name_override"));
    if !over.is_empty() {
        return over;
    }
    ORG_NAME.to_string()
}

pub fn phones_for(record: &Value) -> Vec<String> {
    if let Some(Value::Array(list)) = record.get("phones_override") {
        let phones: Vec<String> = list
            .iter()
            .map(|p| p.as_str().unwrap_or("").trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        if !phones.is_empty() {
            return phones;
        }
    }
    if is_noor(record) {
        return PHONES_NOOR.iter().map(|s| s.to_string()).collect();
    }
    let coop = norm_ar(&text_of(record.get("coop")));
    let category = norm_ar(&text_of(record.get("category")));
    if coop.contains(&norm_ar(COOP_QAWAFEL_KEYWORD))
        || category.contains(&norm_ar(CATEGORY_QAWAFEL_KEYWORD))
    {
        return PHONES_QAWAFEL.iter().map(|s| s.to_string()).collect();
    }
    PHONES.iter().map(|s| s.to_string()).collect()
}

pub fn notes_lines(record: &Value) -> Vec<String> {
    text_of(record.get("body_text"))
        .split('\n')
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn multi(types: Vec<(&str, &str, &str)>) -> Value {
        let arr: Vec<Value> = types
            .into_iter()
            .map(|(q, a, p)| json!({ "quantity": q, "animal": a, "purpose": p }))
            .collect();
        json!({
            "types": arr,
            "intention": "تفريج الكرب",
            "donors": [{ "name": "أحمد محمد" }],
        })
    }

    #[test]
    fn types_title_two_lines() {
        let t = title_sentence(&multi(vec![
            ("3", "خروف", "عقيقة"),
            ("1", "بقرة", "عقيقة"),
            ("2", "ماعز", "عقيقة"),
        ]));
        assert_eq!(
            t,
            "٣ خروف و ١ بقرة و ٢ ماعز\nعقيقة بالإطعام بنية تفريج الكرب عن:"
        );
    }

    #[test]
    fn types_title_joins_different_purposes() {
        let t = title_sentence(&multi(vec![
            ("2", "خروف", "صدقة"),
            ("1", "ماعز", "عقيقة"),
        ]));
        assert_eq!(
            t,
            "٢ خروف و ١ ماعز\nصدقة بالإطعام و عقيقة بالإطعام بنية تفريج الكرب عن:"
        );
    }

    #[test]
    fn types_title_needs_two_types() {
        // نوع واحد بيرجع للعنوان العادي (مش سطرين)
        let t = title_sentence(&json!({
            "types": [{ "quantity": "2", "animal": "خروف", "purpose": "صدقة" }],
            "intention": "تفريج الكرب",
            "animal": "خروف",
            "quantity": "2",
            "purpose": "صدقة",
            "donors": [{ "name": "أحمد محمد" }],
        }));
        assert!(!t.contains('\n'), "{t}");
    }
}
