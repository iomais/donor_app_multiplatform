//! انحدار: رسالة بتنتهي بـ «لكل من :» وبعدها أسماء المتبرعين كانت بتتجاهل بالكامل.
//!
//! السبب: كلمة «عن» هي الوحيدة اللي كانت بتقفل جملة النية، فـ«لكل من :» كانت بتخلي
//! النية مفتوحة لآخر الرسالة، والأسماء بتتقرأ كتكملة للنية، والسجل بيتشال لأن مفيهوش متبرعين.

use donor_core::parse::all::parse_all;
use donor_core::parse::record::Memory;
use donor_core::parse::settings::ParseSettings;

/// ذاكرة الأسماء من الملف المولّد (نفس اللي بيتشحن جنب الـexe).
fn generated_memory() -> donor_core::parse::record::Memory {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/generated_gender_by_name.json");
    let raw = std::fs::read_to_string(path).expect("generated_gender_by_name.json");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
    donor_core::memory_from_json(&value)
}


const MSG: &str = "مؤسسة أمة_واحدة بالتعاون مع فريق ومما رزقناهم ينفقون \n\n1️⃣ خروف صدقة بالاطعام بنية الشفاء و العافية شفاء لا يغادر سقما و الحفظ من كل سوء لكل من : \n\n/ نجاة ابو النور أمين \n/ رنا رضا صالح \n\nوالدعاء لهما كثيرا";

#[test]
fn lkull_man_closes_the_intention_and_keeps_donors() {
    let res = parse_all(MSG, 1, &ParseSettings::default(), &generated_memory());

    assert_eq!(res.ignored, 0, "الرسالة اتجاهلت بالكامل");
    assert!(res.excluded.is_empty(), "فيه سجلات مستبعدة: {:?}", res.excluded.len());
    assert_eq!(res.records.len(), 1, "المفروض سجل واحد");

    let r = &res.records[0];
    assert_eq!(r.category, "ذبائح امه واحده");
    assert_eq!(r.coop, "فريق \"ومما رزقناهم ينفقون\"");
    assert_eq!(r.animal, "خروف");
    assert_eq!(r.purpose, "صدقة");
    assert_eq!(r.quantity, "1");
    assert_eq!(r.intention, "الشفاء والعافية");

    let names: Vec<String> = r.donors.iter().map(|d| d.name.clone()).collect();
    assert_eq!(names, vec!["نجاة ابو النور أمين", "رنا رضا صالح"]);

    // النص اللي أكده: الدعاء اللي بعد النية، وبعده «والدعاء لهما كثيرا»، في سطر واحد.
    assert_eq!(
        r.notes,
        vec!["شفاء لا يغادر سقما والحفظ من كل سوء، والدعاء لهما كثيرا"],
        "الملاحظات مش زي المتوقع"
    );
    // تنبيه النوع من قايمة الأسماء مقصود (مش موجود في الرسالة)، والباقي مفيش
    let other: Vec<&String> = r
        .flags
        .iter()
        .filter(|f| !(f.starts_with("النوع «") && f.contains("قايمة الأسماء")))
        .collect();
    assert!(other.is_empty(), "مفيش داعي لتنبيه مراجعة: {:?}", other);
}

#[test]
fn an_form_gives_the_same_result() {
    let msg = MSG.replace("لكل من :", "عن :");
    let res = parse_all(&msg, 1, &ParseSettings::default(), &generated_memory());
    assert_eq!(res.records.len(), 1);
    let r = &res.records[0];
    assert_eq!(r.intention, "الشفاء والعافية");
    let names: Vec<String> = r.donors.iter().map(|d| d.name.clone()).collect();
    assert_eq!(names, vec!["نجاة ابو النور أمين", "رنا رضا صالح"]);
}

#[test]
fn lkull_man_without_separator_is_not_a_terminator() {
    // «لكل من يمرض» دعاء عادي، مش بداية أسماء
    let msg = "مؤسسة أمة واحدة\n\n1️⃣ خروف صدقة بالاطعام بنية الشفاء لكل من يمرض\n\n/ نجاة ابو النور أمين";
    let res = parse_all(msg, 1, &ParseSettings::default(), &generated_memory());
    assert_eq!(res.records.len(), 1);
    assert_eq!(res.records[0].intention, "الشفاء لكل من يمرض");
    let names: Vec<String> = res.records[0].donors.iter().map(|d| d.name.clone()).collect();
    assert_eq!(names, vec!["نجاة ابو النور أمين"]);
}

#[test]
fn man_before_a_name_still_converts_to_an() {
    // «من» مكتوبة مكان «عن» قبل الاسم (ومعاها غلطة «إأ»): لازم تتحوّل لـ«عن»
    // والاسم يفضل متبرع، وميروحش أي حاجة في الملاحظات.
    let msg = "1️⃣ خروف صدقة بالإطعام من إأحمد عبدالله";
    let res = parse_all(msg, 1, &ParseSettings::default(), &generated_memory());
    assert_eq!(res.records.len(), 1, "المفروض سجل واحد");
    let r = &res.records[0];
    assert_eq!(r.intention, "", "النية المفروض تفضل فاضية: {:?}", r.intention);
    assert!(r.notes.is_empty(), "الملاحظات المفروض تفضل فاضية: {:?}", r.notes);
    let names: Vec<String> = r.donors.iter().map(|d| d.name.clone()).collect();
    assert_eq!(names, vec!["أحمد عبدالله"]);
}

#[test]
fn man_inside_the_intention_stays_man() {
    // «من المرض» جوه النية بتفضل «من»، والفاصل «عن» هو اللي بيقفل النية
    let msg = "1️⃣ خروف صدقة بالإطعام بنية الشفاء من المرض عن فلان الفلاني";
    let res = parse_all(msg, 1, &ParseSettings::default(), &generated_memory());
    assert_eq!(res.records.len(), 1, "المفروض سجل واحد");
    let r = &res.records[0];
    assert_eq!(r.intention, "الشفاء");
    let names: Vec<String> = r.donors.iter().map(|d| d.name.clone()).collect();
    assert_eq!(names, vec!["فلان الفلاني"]);
    assert!(r.notes.is_empty(), "الملاحظات المفروض تفضل فاضية: {:?}", r.notes);
}

#[test]
fn man_in_the_notes_is_never_converted() {
    // «من» جوه الملاحظات مابتتلمسش خالص
    let msg = "1️⃣ خروف صدقة بالإطعام عن أحمد عبدالله\n\nوالدعاء لهما كثيرا بنية الشفاء من المرض";
    let res = parse_all(msg, 1, &ParseSettings::default(), &generated_memory());
    assert_eq!(res.records.len(), 1);
    let r = &res.records[0];
    let names: Vec<String> = r.donors.iter().map(|d| d.name.clone()).collect();
    assert_eq!(names, vec!["أحمد عبدالله"]);
    assert_eq!(r.notes, vec!["والدعاء لهما كثيرا بنية الشفاء من المرض"]);
}
