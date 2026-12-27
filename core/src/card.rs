//! نص الكارت: السطور اللي بتتعرض على الشاشة وتتطبع لسجل واحد.
//!
//! الملف ده مستقل عن المحلل: مدخله سجل JSON ومخرجه سطور جاهزة، عشان أندرويد
//! وسطح المكتب يرسموا نفس الكلام. القواعد منقولة من واجهة أندرويد
//! (`lib/engine/display.dart`) لأنها المرجع اللي اتأكد عليه.

use serde_json::{json, Value};

use crate::tables::{DUALS, PLURALS};

/// بيلزق بعد اللقب الأول لو كان «المغفور» ومن غير «بإذن».
pub const MARTYR_SUFFIX: &str = " بإذن الله";
/// بين اللقب الثاني والاسم.
pub const TITLE2_SEPARATOR: &str = "/ ";

/// سطر واحد من الكارت.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardLine {
    pub text: String,
    /// نوع السطر: category / coop / title / donor / companion / note
    pub kind: &'static str,
    /// رقم المتبرع صاحب السطر (سطور المتبرع والمرافق بس) — الواجهات بتستخدمه
    /// للصك ولون النوع ومفتاح النوع، من غير ما تحسب شكل السطر بنفسها.
    pub donor: Option<usize>,
}

impl CardLine {
    fn new(text: impl Into<String>, kind: &'static str) -> Self {
        CardLine { text: text.into(), kind, donor: None }
    }

    fn of_donor(text: impl Into<String>, kind: &'static str, donor: usize) -> Self {
        CardLine { text: text.into(), kind, donor: Some(donor) }
    }
}

fn text(rec: &Value, key: &str) -> String {
    match rec.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string().trim_matches('"').trim().to_string(),
    }
}

fn as_int(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

/// العدد + النوع: خروف، خروفان، 3 خراف...
pub fn animal_text(animal: &str, quantity: Option<&Value>) -> String {
    let a = animal.trim();
    let n = as_int(quantity);
    let n = if n <= 0 { 1 } else { n };
    if n <= 1 {
        return a.to_string();
    }
    if n == 2 {
        if let Some((_, dual)) = DUALS.iter().find(|(k, _)| *k == a) {
            return dual.to_string();
        }
        return format!("{n} {a}");
    }
    if n <= 10 {
        if let Some((_, plural)) = PLURALS.iter().find(|(k, _)| *k == a) {
            return format!("{n} {plural}");
        }
    }
    format!("{n} {a}")
}

/// الغرض زي ما بيتكتب في الكارت: «صدقة بالاطعام».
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

/// سطر العنوان: «1 خروف صدقة بالاطعام بنية الشفاء والعافية عن كلا من».
pub fn title_sentence(rec: &Value) -> String {
    let override_title = text(rec, "override_title");
    if !override_title.is_empty() {
        return override_title;
    }
    let donors = rec.get("donors").and_then(|v| v.as_array()).cloned().unwrap_or_default();

    let mut parts: Vec<String> = Vec::new();
    // الكارت بيكتب العدد زي ما هو (1 خروف)، والصيغ المثنّاة/الجمع في animal_text
    // للـ PDF والملخصات.
    let animal = text(rec, "animal");
    if !animal.is_empty() {
        let qty = text(rec, "quantity");
        let qty = if qty.is_empty() { "1".to_string() } else { qty };
        parts.push(format!("{qty} {animal}"));
    }
    parts.push(purpose_text(&text(rec, "purpose")));
    let intention = text(rec, "intention");
    if !intention.is_empty() {
        parts.push(format!("بنية {intention}"));
    }
    parts.push(if donors.len() > 1 { "عن كلا من".to_string() } else { "عن".to_string() });

    // اللقب مصدره واحد: `title` على مستوى السجل. مفيش رجوع لنسخة المتبرع
    // (اتشالت)، عشان تفضية الخانة تتحفظ فعلًا.
    let mut t1 = text(rec, "title");
    if donors.len() == 1 && !t1.is_empty() {
        let d = &donors[0];
        let mut g = text(d, "gender");
        if g.is_empty() {
            g = text(d, "hint");
        }
        if g == "أنثى" {
            if let Some(fixed) = female_deceased(&t1) {
                t1 = fixed;
            }
        }
    }
    if !t1.is_empty() {
        t1 = crate::titles::with_bidn(&t1);
        parts.push(t1);
    }
    parts.retain(|p| !p.is_empty());
    let mut out = parts.join(" ");
    // سطر العنوان في القاعدة بينتهي بنقطتين بعد «عن» / «عن كلا من»
    if !out.is_empty() && !out.ends_with(':') {
        out.push(':');
    }
    out
}

/// نص المرافق بجنس صاحبه: رجل -> «وزوجته / وأولاده / وأسرته»، أنثى ->
/// «وزوجها / وأولادها / وأسرتها». لو النوع مش متحدد بعد، النص بيفضل زي ما جه
/// في الرسالة من غير أي تغيير (وعلى الكارت بيتحسب «ذكر» زي باقي القواعد).
const COMPANION_GENDER_PAIRS: &[(&str, &str)] = &[
    ("زوجته", "زوجها"),
    ("أبنائه", "أبنائها"),
    ("أبناؤه", "أبناؤها"),
    ("أسرته", "أسرتها"),
    ("أهله", "أهلها"),
    ("أولاده", "أولادها"),
    ("بيته", "بيتها"),
    ("عائلته", "عائلتها"),
    ("ابنته", "ابنتها"),
    ("ابنه", "ابنها"),
    ("أخته", "أختها"),
    ("أخوه", "أخوها"),
    ("جده", "جدها"),
    ("والدته", "والدتها"),
    ("والده", "والدها"),
    ("أمه", "أمها"),
    ("أبوه", "أبوها"),
    ("أحفاده", "أحفادها"),
    ("أخوته", "أخوتها"),
    ("أخوانه", "أخوانها"),
    ("أصهاره", "أصهارها"),
    ("أعمامه", "أعمامها"),
    ("أخواله", "أخوالها"),
    ("أقاربه", "أقاربها"),
    ("بناته", "بناتها"),
    ("ذريته", "ذريتها"),
    ("عشيرته", "عشيرتها"),
    ("نسله", "نسلها"),
];

fn companion_word(w: &str, female: bool) -> String {
    // بنفصل واو العطف عشان الكلمة تتقارن لوحدها، ونرجّعها زي ما كانت
    let (prefix, body) = if let Some(rest) = w.strip_prefix("وال") {
        ("وال", rest)
    } else if let Some(rest) = w.strip_prefix('و') {
        ("و", rest)
    } else {
        ("", w)
    };
    if body.is_empty() {
        return w.to_string();
    }
    let key = crate::parse::text::norm(body);
    let key = key.trim();
    for (male, fem) in COMPANION_GENDER_PAIRS {
        if key == crate::parse::text::norm(male).trim() || key == crate::parse::text::norm(fem).trim() {
            let out = if female { fem } else { male };
            return format!("{prefix}{out}");
        }
    }
    w.to_string()
}

/// نص المرافق المعروض، بجنس صاحبه.
pub fn companion_text(donor: &Value) -> String {
    let raw = text(donor, "companion");
    if raw.is_empty() {
        return raw;
    }
    // نوع المرافق: لو المستخدم اختاره بنفسه (companion_gender) فهو الأول،
    // وإلا بيتبع نوع المتبرع صاحبه.
    let own = text(donor, "companion_gender");
    let gender = if own.is_empty() { text(donor, "gender") } else { own };
    if gender != "أنثى" && gender != "ذكر" {
        // النوع لسه مش متحدد: النص زي ما جه
        return raw;
    }
    let female = gender == "أنثى";
    raw.split_whitespace()
        .map(|w| companion_word(w, female))
        .collect::<Vec<_>>()
        .join(" ")
}

/// المرافق على نفس سطر صاحبه؟ القرار محسوم وقت التحليل في الكور (companion_inline)
/// وكل الواجهات بتقراه من هنا: الكارت، الطباعة، وتبويب الإضافة.
pub fn companion_inline(donor: &Value) -> bool {
    if text(donor, "companion").is_empty() {
        return false;
    }
    match donor.get("companion_inline") {
        Some(Value::Bool(b)) => *b,
        // الواجهات (أندرويد) بتبعت العلم كنص أحيانًا
        Some(Value::String(s)) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// «المغفور له» في سطر العنوان بيتحوّل لـ«المغفور لها» لما يكون المتبرع الوحيد
/// أنثى. (قبل كده كان بيتحسب من نسخة اللقب اللي جوه المتبرع، والنسخة دي اتشالت.)
/// «المغفور لهم/لهما» مبتتلمسش.
fn female_deceased(title: &str) -> Option<String> {
    let needle = "المغفور له";
    let idx = title.find(needle)?;
    let after = &title[idx + needle.len()..];
    // «لهم» / «لهما» (جمع ومثنى) أو «لها» (مؤنث already): مبتتلمسش
    if after.starts_with('م') || after.starts_with('ا') {
        return None;
    }
    Some(format!("{}المغفور لها{}", &title[..idx], after))
}

/// سطر متبرع: «اللقب الثاني/ الاسم»، واللقب الأول بيظهر من المتبرع التاني.
/// سطر المتبرع: التمييز (`profession`) + الاسم. اللقب بقى في سطر العنوان بس.
pub fn donor_line(donor: &Value) -> String {
    let name = text(donor, "name");
    let t2 = text(donor, "profession");
    if t2.is_empty() {
        name
    } else {
        format!("{t2}{TITLE2_SEPARATOR}{name}").trim().to_string()
    }
}

/// سطور الملاحظات: من body_text لو موجود، وإلا من مصفوفة notes.
pub fn notes_lines(rec: &Value) -> Vec<String> {
    let body = text(rec, "body_text");
    let raw: Vec<String> = if body.is_empty() {
        rec.get("notes")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().map(|n| n.as_str().unwrap_or("").to_string()).collect())
            .unwrap_or_default()
    } else {
        body.split('\n').map(|l| l.to_string()).collect()
    };
    raw.into_iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

/// كل سطور الكارت بالترتيب: الفئة، التعاون، العنوان، المتبرعين، الملاحظات.
pub fn card_lines(rec: &Value) -> Vec<CardLine> {
    let mut lines: Vec<CardLine> = Vec::new();
    let category = text(rec, "category");
    if !category.is_empty() {
        lines.push(CardLine::new(category, "category"));
    }
    let coop = text(rec, "coop");
    if !coop.is_empty() {
        lines.push(CardLine::new(coop, "coop"));
    }
    let title = title_sentence(rec);
    if !title.is_empty() {
        lines.push(CardLine::new(title, "title"));
    }
    if let Some(donors) = rec.get("donors").and_then(|v| v.as_array()) {
        for (i, d) in donors.iter().enumerate() {
            let mut line = donor_line(d);
            let comp = companion_text(d);
            // شكل المرافق محسوم في الكور (companion_inline) — هنا بنعرضه وبس.
            let inline = !comp.is_empty() && companion_inline(d);
            if inline {
                line = format!("{} {}", line, comp).trim().to_string();
            }
            if !line.is_empty() {
                lines.push(CardLine::of_donor(line, "donor", i));
            }
            if !comp.is_empty() && !inline {
                lines.push(CardLine::of_donor(comp, "companion", i));
            }
        }
    }
    for note in notes_lines(rec) {
        lines.push(CardLine::new(note, "note"));
    }
    lines
}

/// صفوف الرفع للموقع: نفس صفوف تبويب «إضافة» بالحرف.
/// المرافق اللي على نفس سطر صاحبه بيدخل جوّه نص الاسم، واللي في صف لوحده
/// بيبقى صف متبرع مستقل بنصه. الموقع مالوش مفهوم «مرافق»، فمفيش أي حقل
/// مرافق في الناتج — وده نفس منطق الكارت والـPDF (card_lines).
pub fn site_rows(rec: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let Some(donors) = rec.get("donors").and_then(|v| v.as_array()) else {
        return out;
    };
    for d in donors {
        let name = text(d, "name");
        let comp = companion_text(d);
        let inline = !comp.is_empty() && companion_inline(d);
        let row_name = if inline {
            format!("{name} {comp}").trim().to_string()
        } else {
            name
        };
        if !row_name.is_empty() {
            // التمييز من `profession`، وبنقبل `title2` كمان لسجلات قديمة اتخزنت
            // قبل ما الاسم يتوحّد (migrate_record بتحوّلها عند التحميل).
            let mut profession = text(d, "profession");
            if profession.is_empty() {
                profession = text(d, "title2");
            }
            out.push(json!({
                "name": row_name,
                "title2": profession,
                "gender": text(d, "gender"),
                "sook": text(d, "sook"),
                // النوع اللي التحليل استنتجه من الاسم — الرفع بيفضّله على خانة النوع
                "hint": text(d, "hint"),
            }));
        }
        if !comp.is_empty() && !inline {
            let mut g = text(d, "companion_gender");
            if g.is_empty() {
                g = text(d, "gender");
            }
            out.push(json!({
                "name": comp,
                "title2": "",
                "gender": g,
                "sook": "",
                "hint": "",
            }));
        }
    }
    out
}

/// سطور العرض بصيغة JSON — المصدر الوحيد اللي الكارت وتبويب الإضافة والـPDF
/// بيرسموا منه. كل سطر: النص + النوع + رقم المتبرع (لو السطر لمتبرع).
pub fn card_lines_json(rec: &Value) -> Vec<Value> {
    card_lines(rec)
        .iter()
        .map(|l| {
            json!({
                "text": l.text,
                "kind": l.kind,
                "donor": l.donor,
            })
        })
        .collect()
}

/// الكارت كـ JSON للواجهات: الحالة والسطور والعنوان والمتبرعين والملاحظات.
pub fn card_json(rec: &Value) -> Value {
    let lines = card_lines(rec);
    json!({
        "status": crate::status_of(rec),
        "title": title_sentence(rec),
        "donors": rec
            .get("donors")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().map(donor_line).collect::<Vec<_>>())
            .unwrap_or_default(),
        "notes": notes_lines(rec),
        "lines": lines.iter().map(|l| json!({ "text": l.text, "kind": l.kind, "donor": l.donor })).collect::<Vec<_>>(),
    })
}
