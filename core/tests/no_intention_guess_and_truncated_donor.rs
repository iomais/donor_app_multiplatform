//! قرارات المستخدم على 3 رسائل حقيقية (31/12):
//! 1) مفيش استنتاج للنية من كلمات الدعاء (شفاء/فداء/بركة/ستر/حفظ) — النية تفضل
//!    فاضية إلا لو مكتوبة صريحة.
//! 2) اسم متبرع مقطوع (حرف عربي واحد) مش متبرع: بيتشال ويتحط flag «نص ناقص».

use donor_core::{default_options, parse_whatsapp_report};
use serde_json::Value;

fn records(text: &str) -> Vec<Value> {
    let out = parse_whatsapp_report(text, &default_options());
    out["records"].as_array().cloned().unwrap_or_default()
}

fn reasons(text: &str) -> Vec<String> {
    let out = parse_whatsapp_report(text, &default_options());
    out["reasons"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|r| r.as_str().unwrap_or("").to_string())
        .collect()
}

const MSG1: &str = "مؤسسة أمة_واحدة بالتعاون مع فريق ومما رزقناهم ينفقون
1️⃣ خاروف صدقة بالاطعام عن الطيب بن الطيبين
/ عبد القادر بلدية
اللهم ارزقه الصحة والعافية وراحه البال والذريه الصالحه و وفقه لما تحب وترضى وبعد عنه كل شر  وبارك له في صحته وعافيته وبيته وزوجته
وجعل هذه الدماء بركة له
وارزقه ووالديه بكل قطرة دماء حسنة في الجنه";

const MSG2: &str = "مؤسسة أمة_واحدة بالتعاون مع فريق ومما رزقناهم ينفقون
3️⃣ خاروف صدقة بالاطعام عن الطيب بن الطيبين

/ مالك سعد الخواجة

اللهم بارك فيه ورزقه خير الدنيا والآخرة واحفظه من كل شر و أشفيه شفاءا عاجلاً غير آجل شفاءا لا يغادر سقما و جعله قرة عين لوالديه ورزقه حفظ كتابك الكريم والتفقه في الدين  وارزقه أعلي الدرجات في الدنيا والآخرة وجعله من سعداء الدارين
 وجعل هذه الدماء بركة له
وارزقه ووالديه بكل قطرة دماء حسنات في الجنه اللهم أمين يارب العالمين";

const MSG3: &str = "مؤسسه أمة واحدة

1️⃣ خروف صدقة بالاطعام عن ا

 شريف عزالدين";

// البركة في الدعاء مش نية.
#[test]
fn dua_word_baraka_is_not_an_intention() {
    let recs = records(MSG1);
    assert_eq!(recs.len(), 1, "{recs:?}");
    assert_eq!(recs[0]["intention"], "", "النية اتخمنت من الدعاء: {recs:?}");
}

// الحفظ في الدعاء مش نية.
#[test]
fn dua_word_hifz_is_not_an_intention() {
    let recs = records(MSG2);
    assert_eq!(recs.len(), 1, "{recs:?}");
    assert_eq!(recs[0]["intention"], "", "النية اتخمنت من الدعاء: {recs:?}");
}

// النية المكتوبة صريحة («بنية ...») لسه بتتقري زي ما هي.
#[test]
fn explicit_intention_is_still_read() {
    let recs = records("1 خروف صدقة بالاطعام عن\nفاعل خير\nبنية الشفاء والعافية");
    assert_eq!(recs.len(), 1, "{recs:?}");
    let int = recs[0]["intention"].as_str().unwrap_or("");
    assert!(int.starts_with("الشفاء"), "النية الصريحة ضاعت: {int:?}");
}

// الحرف الواحد بعد «عن» مش متبرع، والسجل يتحط عليه flag «نص ناقص».
#[test]
fn single_letter_is_not_a_donor_and_flags_the_record() {
    let recs = records(MSG3);
    assert_eq!(recs.len(), 1, "{recs:?}");
    let donors = recs[0]["donors"].as_array().cloned().unwrap_or_default();
    let names: Vec<String> = donors
        .iter()
        .map(|d| d["name"].as_str().unwrap_or("").to_string())
        .collect();
    assert_eq!(names, vec!["شريف عزالدين".to_string()], "متبرعين غلط: {donors:?}");
    let flags = recs[0]["flags"].as_array().cloned().unwrap_or_default();
    assert!(
        flags.iter().any(|f| f.as_str().unwrap_or("").contains("نص ناقص")),
        "مفيش flag نص ناقص: {flags:?}"
    );
}

// لو مفيش ولا متبرع صحيح: السجل مايتسجلش بمتبرع وهمي، ويطلع للمراجعة بسببه.
#[test]
fn a_record_with_only_a_truncated_name_is_not_saved_with_a_fake_donor() {
    let text = "1 خروف صدقة بالاطعام عن ا";
    let recs = records(text);
    assert!(recs.is_empty(), "اتسجل بمتبرع وهمي: {recs:?}");
    let rs = reasons(text);
    assert!(
        rs.iter().any(|f| f.contains("نص ناقص")),
        "مفيش سبب «نص ناقص» للمراجعة: {rs:?}"
    );
}
