//! سجل فيه أكتر من متبرع ومختلفين (نية مختلفة أو حالة وفاة مختلفة):
//! مفيش نية ولا لقب وفاة في العنوان، وكل متبرع ياخد لاحقته في آخر سطره.
//! السجلات العادية (نية واحدة أو لقب واحد بيشمل الكل) ما تتغيرش.

use donor_core::card::{card_lines, title_sentence};
use donor_core::parse_whatsapp_text;

fn lines(txt: &str) -> (String, Vec<String>, Vec<String>) {
    let recs = parse_whatsapp_text(txt);
    assert_eq!(recs.len(), 1, "سجل واحد");
    let r = &recs[0];
    let texts: Vec<String> = card_lines(r).iter().map(|l| l.text.clone()).collect();
    let flags: Vec<String> = r
        .get("flags")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    (title_sentence(r), texts, flags)
}

const MIXED: &str = "مؤسسه أمة واحدة \n\n1\u{20e3} خروف  صدقة بالاطعام  عن كل من \n\u{1F448} عبدالغنى عشرى ( بنية الشفاء)\nوالمغفور لهم بإذن الله \n\u{1F448} السعيد عشرى\n \u{1F448}رسميه ماضى";

#[test]
fn mixed_record_puts_each_suffix_on_its_own_line() {
    let (title, texts, flags) = lines(MIXED);
    assert_eq!(title, "1 خروف صدقة بالإطعام عن كلا من:");
    assert_eq!(
        texts,
        vec![
            "ذبائح امه واحده".to_string(),
            "1 خروف صدقة بالإطعام عن كلا من:".to_string(),
            "عبدالغنى عشرى - بنية الشفاء".to_string(),
            "السعيد عشرى - رحمه الله".to_string(),
            "رسميه ماضى - رحمه الله".to_string(),
        ]
    );
    // النوع مش معروف للاتنين -> مراجعة قبل الاعتماد
    assert_eq!(flags.len(), 2, "فلاجين للنوع المجهول: {:?}", flags);
    assert!(flags.iter().all(|f| f.contains("حدد النوع قبل الاعتماد")));
}

#[test]
fn single_deceased_record_keeps_the_title() {
    let (title, texts, flags) = lines(
        "مؤسسه أمة واحدة\n1\u{20e3} خروف صدقة بالاطعام عن\nالمغفور له بإذن الله\nالحاج/ محمد أحمد",
    );
    assert_eq!(title, "1 خروف صدقة بالإطعام عن المغفور له بإذن الله:");
    assert!(texts.contains(&"الحاج/ محمد أحمد".to_string()), "{:?}", texts);
    assert!(flags.is_empty(), "{:?}", flags);
}

#[test]
fn all_deceased_record_keeps_the_old_rule() {
    let (title, texts, _) = lines(
        "مؤسسه أمة واحدة\n1\u{20e3} خروف صدقة بالاطعام عن كل من\nالمغفور لهم بإذن الله\n\u{1F448} السعيد عشرى\n\u{1F448} محمود على",
    );
    assert!(title.contains("المغفور لهم بإذن الله"), "{}", title);
    assert!(
        texts.iter().any(|t| t.contains("المغفور لهم بإذن الله")),
        "اللقب الجماعي بيفضل زي ما هو: {:?}",
        texts
    );
    assert!(!texts.iter().any(|t| t.contains("رحمه الله")), "{:?}", texts);
}

// سجل عادي (متبرع واحد أو نية واحدة للكل): النية اللي بين قوسين بترجع خانة النية فوق،
// والاسم بيفضل نضيف — مفيش أي تغيير عن الأول.
#[test]
fn single_donor_paren_intention_goes_to_the_title() {
    let (title, texts, _) = lines(
        "مؤسسه أمة واحدة\n1\u{20e3} خروف صدقة بالاطعام عن\n\u{1F448} أحمد محمد ( بنية الشفاء)",
    );
    assert!(title.contains("بنية الشفاء"), "{}", title);
    assert!(texts.contains(&"أحمد محمد".to_string()), "{:?}", texts);
    assert!(!texts.iter().any(|t| t.contains(" - بنية")), "{:?}", texts);
}

#[test]
fn same_intention_for_everyone_goes_to_the_title() {
    let (title, texts, _) = lines(
        "مؤسسه أمة واحدة\n1\u{20e3} خروف صدقة بالاطعام عن\n\u{1F448} أحمد محمد ( بنية الشفاء)\n\u{1F448} سعيد علي ( بنية الشفاء)",
    );
    assert!(title.contains("بنية الشفاء"), "{}", title);
    assert!(texts.contains(&"أحمد محمد".to_string()), "{:?}", texts);
    assert!(texts.contains(&"سعيد علي".to_string()), "{:?}", texts);
}
