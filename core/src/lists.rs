//! قوائم التطبيق وخرايط الأكواد — منقولة بالحرف من `donors_app.py`
//! (DEFAULTS + AGENT_CODES + CATEGORIES + COOP_OPTIONS + TITLE2_LIST +
//! ANIMAL_NAME_TO_ID + PURPOSE_NAME_TO_ID + ANIMAL_TYPES + PURPOSE_TYPES +
//! ANIMAL_CANON + PURPOSE_ALIAS + PURPOSE_CANON).
//!
//! دي المصدر الوحيد للقوائم في التطبيقين. خيارات صفحة الموقع (props) بتغلب
//! الأرقام دي وقت الرفع لو رجعت.

use std::collections::BTreeMap;

use serde_json::{json, Value};

/// الوكلاء وأكوادهم (AGENT_CODES).
pub const AGENT_CODES: &[(&str, &str)] = &[
    ("ذبائح امه واحده", "UW"),
    ("اضاحى أمه واحده", "UA"),
    ("أبقار أمه واحده", "UQ"),
    ("ذبائح نور البخاري", "NB"),
    ("ذبائح ش/ايهاب", "EH"),
    ("اضاحي ش/ايهاب", "YO"),
    ("ذبائح يوم عرفه", "عرفة"),
    ("أضاحي النبيلة", "KR"),
    ("أضاحي عمر", "OR"),
    ("ش/احمد العيسوي", "IS"),
    ("د/محمد خشبة", "DT"),
    ("اضاحي ش/هادي", "HD"),
    ("اضاحي محمود ماهر", "ZA"),
    ("أضاحى أحمد نبيل", "NA"),
    ("أضاحى دكتور على", "AL"),
    ("أضاحى الجبالى", "SB"),
    ("الشيخ محمد خضير", "KH"),
    ("اضاحي الحاجه / فاطمه عبد المجيد", "FT"),
    ("اضاحي ابو حمزه", "TA"),
    ("اضاحي ام / اسلام", "OM"),
    ("اضاحي ش/ محمد الموافى", "MF"),
    ("اضاحي/ ش تامر شكرى", "SH"),
    ("اضاحي م/ محمد دوا", "DA"),
    ("اضاحي م/ أحمد سلطان", "ST"),
    ("اضاحي مدحت", "ME"),
    ("اضاحي ا/ حنان صفوت", "HN"),
    ("أضاحى طارق الغتيت", "GH"),
    ("اضاحي ا. نورا عبد المعبود", "NR"),
    ("أضاحي د.محمد سعد فودة", "FD"),
    ("اضاحي م/ رباب", "RB"),
    ("اضاحي ا/ محمد على اكتوبر", "OK"),
    ("اضاحي ا/ سعاد الحداد", "SD"),
    ("اضاحي التيسير", "TY"),
];
/// فئات الذبائح (CATEGORIES).
pub const CATEGORIES: &[&str] = &[
    "اضاحى أمه واحده",
    "أبقار أمه واحده",
    "أضاحي النبيلة",
    "أضاحي عمر",
    "ش/احمد العيسوي",
    "د/محمد خشبة",
    "اضاحي ش/ايهاب",
    "اضاحي ش/هادي",
    "اضاحي محمود ماهر",
    "ذبائح يوم عرفه",
    "ذبائح امه واحده",
    "أضاحى أحمد نبيل",
    "أضاحى دكتور على",
    "أضاحى الجبالى",
    "ذبائح ش/ايهاب",
    "الشيخ محمد خضير",
    "مؤسسة نُور البُخاري",
    "ذبائح نور البخاري",
    "اضاحي الحاجه / فاطمه عبد المجيد",
    "اضاحي ابو حمزه",
    "اضاحي ام / اسلام",
    "اضاحي ش/ محمد الموافى",
    "اضاحي/ ش تامر شكرى",
    "اضاحي م/ محمد دوا",
    "اضاحي م/ أحمد سلطان",
    "اضاحي مدحت",
    "اضاحي ا/ حنان صفوت",
    "أضاحى طارق الغتيت",
    "اضاحي ا. نورا عبد المعبود",
    "أضاحي د.محمد سعد فودة",
    "اضاحي م/ رباب",
    "اضاحي ا/ محمد على اكتوبر",
    "اضاحي ا/ سعاد الحداد",
    "اضاحي التيسير",
];
/// فئات الأضاحي (DEFAULTS["adahi_categories"]).
pub const ADAHI_CATEGORIES: &[&str] = &[
    "اضاحى أمه واحده",
    "أبقار أمه واحده",
    "أضاحي النبيلة",
    "أضاحي عمر",
    "ش/احمد العيسوي",
    "د/محمد خشبة",
    "اضاحي ش/ايهاب",
    "اضاحي ش/هادي",
    "اضاحي محمود ماهر",
    "أضاحى أحمد نبيل",
    "أضاحى دكتور على",
    "أضاحى الجبالى",
    "ذبائح ش/ايهاب",
    "الشيخ محمد خضير",
    "اضاحي الحاجه / فاطمه عبد المجيد",
    "اضاحي ابو حمزه",
    "اضاحي ام / اسلام",
    "اضاحي ش/ محمد الموافى",
    "اضاحي/ ش تامر شكرى",
    "اضاحي م/ محمد دوا",
    "اضاحي م/ أحمد سلطان",
    "اضاحي مدحت",
    "اضاحي ا/ حنان صفوت",
    "أضاحى طارق الغتيت",
    "اضاحي ا. نورا عبد المعبود",
    "أضاحي د.محمد سعد فودة",
    "اضاحي م/ رباب",
    "اضاحي ا/ محمد على اكتوبر",
    "اضاحي ا/ سعاد الحداد",
    "اضاحي التيسير",
];
/// فئات قائمة السجل (DEFAULTS["categories"]).
pub const CATEGORY_OPTIONS: &[&str] = &[
    "ذبائح امه واحده",
    "ذبائح نور البخاري",
    "ذبائح ش/ايهاب",
    "ذبائح يوم عرفه",
];
/// أسماء التعاون (DEFAULTS["coop_options"]، أول قيمة فاضية).
pub const COOP_OPTIONS: &[&str] = &[
    "",
    "فريق \"ومما رزقناهم ينفقون\"",
    "الشيخ \"محمد خضير\"",
    "جروب \"قوافل الخير\"",
    "مبادرة \"فاستبقوا الخيرات\"",
    "جمعية \"تواصل الخيرية\" بقرية شها - المنصورة",
    "جمعية \"صنائع المعروف\" بالسمارة",
    "مؤسسة \"طيب الاثر\"",
    "\"مجمع الصحابة\" بشها",
    "فريق \"قطار الخير\"",
    "مدرسة البيان",
];
/// كلمة التعاون المفتاحية → الصيغة الكاملة (COOP_OPTIONS).
pub const COOP_RULES: &[(&str, &str)] = &[
    ("ومما رزقناهم", "فريق \"ومما رزقناهم ينفقون\""),
    ("محمد خضير", "الشيخ \"محمد خضير\""),
    ("قوافل الخير", "جروب \"قوافل الخير\""),
    ("صنائع المعروف", "جمعية \"وصنائع المعروف بالسمارة\""),
];
/// النيّات (DEFAULTS["intentions"]).
pub const INTENTIONS: &[&str] = &[
    "الشفاء",
    "الفداء",
    "الشكر",
    "البركة",
    "الهداية",
    "سعة الرزق",
    "تفريج الهم",
    "فك الكرب",
    "تيسير الأمور",
    "قضاء الحاجة",
    "التوفيق والسداد",
    "دفع البلاء",
    "إفطار صائم",
];
/// الألقاب الأولى (DEFAULTS["titles"]).
pub const TITLES: &[&str] = &[
    "المغفور له",
    "المغفور لها",
    "المغفور لهما",
    "المغفور لهم",
    "الشيخ",
    "الأم الغالية",
    "الأب الغالي",
    "الوالد",
    "الوالد الغالي",
    "الابن الغالي",
    "الطيب",
    "الطيبة",
    "عائلة",
    "أسرة",
    "المولود",
    "المولودة",
    "السيد",
    "السيدة",
];
/// ألقاب المهن (DEFAULTS["professions"]).
pub const PROFESSIONS: &[&str] = &[
    "الأستاذ",
    "الأستاذة",
    "الحاج",
    "الحاجة",
    "الدكتور",
    "الدكتورة",
    "المهندس",
    "المهندسة",
    "الطفل",
    "الطفلة",
    "الكابتن",
];
/// الألقاب الثانية (TITLE2_LIST).
pub const TITLE2: &[&str] = &[
    "الحاج",
    "الحاجة",
    "الأستاذ",
    "الأستاذة",
    "الدكتور",
    "الدكتورة",
    "المهندس",
    "المهندسة",
    "الكابتن",
    "الطفل",
    "الطفلة",
    "المستشار",
    "المستشارة",
];
/// أنواع الذبائح وأرقامها على الموقع (ANIMAL_NAME_TO_ID).
pub const ANIMALS: &[(&str, &str)] = &[
    ("خروف", "1"),
    ("جدي", "2"),
    ("ماعز", "2"),
    ("بقرة", "3"),
    ("جمل", "4"),
];
/// أنواع الذبائح في القائمة (ANIMAL_TYPES).
pub const ANIMAL_TYPES: &[&str] = &[
    "خروف",
    "ماعز",
    "بقرة",
];
/// توحيد أسماء الأنواع (ANIMAL_CANON).
pub const ANIMAL_CANON: &[(&str, &str)] = &[
    ("خاروف", "خروف"),
    ("خروف", "خروف"),
    ("خراف", "خروف"),
    ("ماعز", "ماعز"),
    ("بقره", "بقرة"),
    ("بقر", "بقرة"),
    ("بقرتين", "بقرة"),
    ("بقرتان", "بقرة"),
    ("ابقار", "بقرة"),
    ("أبقار", "بقرة"),
];
/// الأغراض وأرقامها على الموقع (PURPOSE_NAME_TO_ID).
pub const PURPOSES: &[(&str, &str)] = &[
    ("أضحية", "1"),
    ("udhiyah", "1"),
    ("1", "1"),
    ("صدقة", "2"),
    ("sadaqah", "2"),
    ("2", "2"),
    ("عقيقة", "3"),
    ("aqiqah", "3"),
    ("3", "3"),
    ("نذر", "4"),
    ("nazr", "4"),
    ("4", "4"),
];
/// الأغراض في القائمة (PURPOSE_TYPES).
pub const PURPOSE_TYPES: &[&str] = &[
    "صدقة",
    "عقيقة",
    "نذر",
    "أضحية",
    "أخرى",
];
/// أسماء بديلة للأغراض (PURPOSE_ALIAS).
pub const PURPOSE_ALIAS: &[(&str, &str)] = &[
    ("ندر", "نذر"),
    ("وندر", "نذر"),
    ("بندر", "نذر"),
    ("عقيقيه", "عقيقه"),
    ("عقيفه", "عقيقه"),
    ("عقبقه", "عقيقه"),
    ("عقيقى", "عقيقه"),
    ("ضحيه", "اضحيه"),
    ("اضحبه", "اضحيه"),
    ("اضحيت", "اضحيه"),
];
/// توحيد أسماء الأغراض (PURPOSE_CANON).
pub const PURPOSE_CANON: &[(&str, &str)] = &[
    ("صدقه", "صدقة"),
    ("عقيقه", "عقيقة"),
    ("نذر", "نذر"),
    ("اضحيه", "أضحية"),
];

/// أرقام التواصل الافتراضية (PHONES).
pub const CONTACT_PHONES: &[&str] = &["01000374776", "01030542544"];
/// رقم نور البخاري (PHONES_NOOR_ELBOKHARY) وكلمته (CATEGORY_NOOR_KEYWORD).
pub const NOOR_PHONE: &str = "01559881414";
pub const NOOR_KEYWORD: &str = "نور البخاري";
/// رقم قوافل الخير (PHONES_QAWAFEL) وكلماته.
pub const QAWAFEL_PHONE: &str = "01096795555";
pub const QAWAFEL_COOP_KEYWORD: &str = "قوافل الخير";
pub const QAWAFEL_CATEGORY_KEYWORD: &str = "ش/ايهاب";
/// صيغة التعاون الكاملة لقوافل الخير.
pub const COOP_QAWAFEL_FULL: &str = "جروب \"قوافل الخير\"";
/// PHONE_RULES: رقم → (فئة، تعاون).
pub const PHONE_RULES: &[(&str, &str, &str)] = &[(
    "01096795555",
    "ذبائح ش/ايهاب",
    "جروب \"قوافل الخير\"",
)];

/// أرقام وتعاون كل وكيل (مشتقة من قواعد السكريبت: نور البخاري وقوافل الخير).
pub fn agent_phones() -> Vec<(&'static str, Vec<&'static str>, &'static str)> {
    AGENT_CODES
        .iter()
        .map(|(name, _)| {
            let mut phones: Vec<&'static str> = Vec::new();
            let mut coop = "";
            if name.contains(NOOR_KEYWORD) {
                phones.push(NOOR_PHONE);
            }
            if name.contains(QAWAFEL_CATEGORY_KEYWORD) {
                phones.push(QAWAFEL_PHONE);
                coop = COOP_QAWAFEL_FULL;
            }
            (*name, phones, coop)
        })
        .collect()
}

/// كود الوكيل من اسمه (تطابق تام).
pub fn agent_code(name: &str) -> Option<&'static str> {
    let n = name.trim();
    AGENT_CODES
        .iter()
        .find(|(k, _)| *k == n)
        .map(|(_, v)| *v)
}

/// رقم نوع الذبيحة على الموقع.
pub fn animal_id(name: &str) -> Option<&'static str> {
    let n = name.trim();
    ANIMALS.iter().find(|(k, _)| *k == n).map(|(_, v)| *v)
}

/// رقم الغرض على الموقع.
pub fn purpose_id(name: &str) -> Option<&'static str> {
    let n = name.trim();
    PURPOSES.iter().find(|(k, _)| *k == n).map(|(_, v)| *v)
}

/// أرقام الأنواع على الموقع — الافتراضي مطابق للموقع النهارده.
/// `None` = النوع مش متسجل على الموقع، والرفع بيقف بدل ما يبعت رقم غلط.
pub const SITE_TYPES: &[(&str, Option<&str>)] = &[
    ("خروف", Some("1")),
    ("بقرة", Some("2")),
    ("ماعز", Some("3")),
];
/// أسماء اتشالت من القايمة (مالهاش خيار على الموقع) — بتتشال من أي ملف قديم.
pub const SITE_TYPES_RETIRED: &[&str] = &["جدي", "جمل"];
/// أرقام الأغراض على الموقع (`أخرى` = الفراغ في قائمة الموقع).
pub const SITE_PURPOSES: &[(&str, Option<&str>)] = &[
    ("أضحية", Some("1")),
    ("صدقة", Some("2")),
    ("عقيقة", Some("3")),
    ("نذر", Some("4")),
    ("أخرى", Some("")),
];

/// خريطة الأرقام الافتراضية: اسم -> رقم أو None.
pub fn site_map_defaults(items: &[(&str, Option<&str>)]) -> BTreeMap<String, Option<String>> {
    items
        .iter()
        .map(|(k, v)| (k.to_string(), v.map(|s| s.to_string())))
        .collect()
}

/// خريطة الأرقام من محتوى lists.json. أي اسم ناقص بياخد الافتراضي،
/// فأي ملف قديم من غير المفتاح بيفضل شغال.
pub fn site_map_from_options(
    options: &Value,
    key: &str,
    defaults: &[(&str, Option<&str>)],
) -> BTreeMap<String, Option<String>> {
    let mut map = site_map_defaults(defaults);
    let Some(obj) = options.get(key).and_then(|v| v.as_object()) else {
        return map;
    };
    for (name, val) in obj {
        let name = name.trim();
        if name.is_empty() || SITE_TYPES_RETIRED.contains(&name) {
            continue;
        }
        let value = match val {
            Value::Null => None,
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) => {
                let t = s.trim();
                if t.is_empty() {
                    None
                } else {
                    Some(t.to_string())
                }
            }
            _ => continue,
        };
        map.insert(name.to_string(), value);
    }
    map
}

/// خريطة الأرقام الافتراضية كـJSON (اسم -> رقم أو null).
pub fn site_map_json(items: &[(&str, Option<&str>)]) -> Value {
    let mut obj = serde_json::Map::new();
    for (k, v) in items {
        obj.insert(
            k.to_string(),
            match v {
                Some(s) => Value::String(s.to_string()),
                None => Value::Null,
            },
        );
    }
    Value::Object(obj)
}

fn pairs_json(items: &[(&str, &str)]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|(k, v)| json!({ "name": k, "code": v }))
            .collect(),
    )
}

fn strs_json(items: &[&str]) -> Value {
    Value::Array(items.iter().map(|s| Value::String(s.to_string())).collect())
}

/// كل القوائم في JSON واحد للواجهات.
pub fn all() -> Value {
    json!({
        "agents": pairs_json(AGENT_CODES),
        "categories": strs_json(CATEGORIES),
        "adahi_categories": strs_json(ADAHI_CATEGORIES),
        "category_options": strs_json(CATEGORY_OPTIONS),
        "coop_options": strs_json(COOP_OPTIONS),
        "coop_rules": pairs_json(COOP_RULES),
        "intentions": strs_json(INTENTIONS),
        "titles": strs_json(TITLES),
        "professions": strs_json(PROFESSIONS),
        "title2": strs_json(TITLE2),
        "animals": pairs_json(ANIMALS),
        "animal_types": strs_json(ANIMAL_TYPES),
        "animal_canon": pairs_json(ANIMAL_CANON),
        "purposes": pairs_json(PURPOSES),
        "site_types": site_map_json(SITE_TYPES),
        "site_purposes": site_map_json(SITE_PURPOSES),
        "purpose_types": strs_json(PURPOSE_TYPES),
        "purpose_alias": pairs_json(PURPOSE_ALIAS),
        "purpose_canon": pairs_json(PURPOSE_CANON),
        "contact_phones": strs_json(CONTACT_PHONES),
        "agent_phones": Value::Array(
            agent_phones()
                .into_iter()
                .map(|(name, phones, coop)| json!({
                    "name": name,
                    "phones": phones,
                    "coop": coop,
                }))
                .collect(),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_match_python() {
        assert_eq!(AGENT_CODES.len(), 33);
        assert_eq!(CATEGORIES.len(), 34);
        assert_eq!(ADAHI_CATEGORIES.len(), 30);
        assert_eq!(CATEGORY_OPTIONS.len(), 4);
        // + «مدرسة البيان» اللي اتضافت بقرار من المستخدم (مش من ملف البايثون)
        assert_eq!(COOP_OPTIONS.len(), 11);
        assert_eq!(COOP_RULES.len(), 4);
        assert_eq!(INTENTIONS.len(), 13);
        assert_eq!(TITLES.len(), 18);
        assert_eq!(PROFESSIONS.len(), 11);
        assert_eq!(TITLE2.len(), 13);
        assert_eq!(ANIMALS.len(), 5);
        assert_eq!(ANIMAL_TYPES.len(), 3);
        assert_eq!(PURPOSES.len(), 12);
        assert_eq!(PURPOSE_TYPES.len(), 5);
        assert_eq!(agent_phones().len(), 33);
        assert_eq!(CONTACT_PHONES.len(), 2);
    }

    #[test]
    fn site_ids() {
        assert_eq!(animal_id("خروف"), Some("1"));
        assert_eq!(animal_id("جدي"), Some("2"));
        assert_eq!(animal_id("ماعز"), Some("2"));
        assert_eq!(animal_id("بقرة"), Some("3"));
        assert_eq!(animal_id("جمل"), Some("4"));
        assert_eq!(purpose_id("أضحية"), Some("1"));
        assert_eq!(purpose_id("صدقة"), Some("2"));
        assert_eq!(purpose_id("عقيقة"), Some("3"));
        assert_eq!(purpose_id("نذر"), Some("4"));
        assert_eq!(agent_code("ذبائح امه واحده"), Some("UW"));
        assert_eq!(agent_code("ذبائح يوم عرفه"), Some("عرفة"));
    }
}
