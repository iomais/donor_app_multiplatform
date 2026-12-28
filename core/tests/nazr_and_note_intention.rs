//! قواعد اتأكدت من لصقته ٢٨/١٢: «وفاء بالنذر» = الغرض نذر بكل صيغها،
//! و«لتفريج الكرب» سطر لوحده = النية مش اسم متبرع، و«شكلها سجل» للحاجات اللي فشل تحليلها.

use donor_core::{default_options, looks_like_record, parse_whatsapp_report};
use serde_json::Value;

fn records(text: &str) -> Vec<Value> {
    let out = parse_whatsapp_report(text, &default_options());
    out["records"].as_array().cloned().unwrap_or_default()
}

#[test]
fn wafa_bi_nazr_is_purpose_nazr() {
    for line in [
        "1 خروف وفاء بالنذر للستر والتيسير والرزق الحلال عن",
        "1 خروف وفاء بندر عن",
        "1 خروف وفاء بالندر عن",
        "1 خروف وفاءا لنذره عن",
        "1 خروف وفاء بالندز لشفاء عن", // بالندز مكتوبة بغلط
    ] {
        let text = format!("{}\nباسم ظريف مصطفي", line);
        let recs = records(&text);
        assert_eq!(recs.len(), 1, "«{}» مطلعتش سجل", line);
        assert_eq!(recs[0]["purpose"], "نذر", "«{}»", line);
    }
}

#[test]
fn lam_line_after_the_donor_is_the_intention_not_a_second_donor() {
    let recs = records("1 خروف صدقه بالاطعام عن\nفاعل خير\nلتفريج الكرب");
    assert_eq!(recs.len(), 1);
    let r = &recs[0];
    assert_eq!(r["intention"], "تفريج الكرب");
    let donors = r["donors"].as_array().unwrap();
    assert_eq!(donors.len(), 1, "«لتفريج الكرب» اتحسبت متبرع: {donors:?}");
    assert_eq!(donors[0]["name"], "فاعل خير");
    assert_eq!(r["body_text"], "");
}

#[test]
fn looks_like_record_only_for_donation_shapes() {
    assert!(looks_like_record("مؤسسة أمة واحدة\nضروري اليوم"));
    assert!(looks_like_record("مؤسسة سفراء-خير-أمة( الرقم الاحتياطى ): ضروري غدا"));
    assert!(looks_like_record("خروف عقيقة بالاطعام عن\nأحمد"));
    assert!(!looks_like_record("السلام عليكم ورحمة الله\nتمام يا شيخ"));
    assert!(!looks_like_record("[رسالة غير نصية: صورة]"));
}
