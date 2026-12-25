//! الكارت: نفس السطور اللي واجهة أندرويد بتعرضها، من سجل واحد.
//!
//! الرسالة اللي تحت هي اللي أكد عليها المستخدم بنفسه، فالسطور هنا هي المرجع.

use donor_core::card::{card_lines, card_json, notes_lines, title_sentence};
use donor_core::parse_whatsapp_text;
use serde_json::json;

const MSG: &str = "مؤسسة أمة_واحدة بالتعاون مع فريق ومما رزقناهم ينفقون \n\n1️⃣ خروف صدقة بالإطعام بنية الشفاء و العافية شفاء لا يغادر سقما و الحفظ من كل سوء لكل من : \n\n/ نجاة ابو النور أمين \n/ رنا رضا صالح \n\nوالدعاء لهما كثيرا";

const NOTE: &str = "شفاء لا يغادر سقما والحفظ من كل سوء، والدعاء لهما كثيرا";

#[test]
fn card_matches_the_text_he_confirmed() {
    let recs = parse_whatsapp_text(MSG);
    let rec = recs.first().expect("سجل واحد");

    let lines = card_lines(rec);
    let texts: Vec<String> = lines.iter().map(|l| l.text.clone()).collect();
    assert_eq!(
        texts,
        vec![
            "ذبائح امه واحده".to_string(),
            "فريق \"ومما رزقناهم ينفقون\"".to_string(),
            "1 خروف صدقة بالإطعام بنية الشفاء والعافية عن كلا من:".to_string(),
            "نجاة ابو النور أمين".to_string(),
            "رنا رضا صالح".to_string(),
            NOTE.to_string(),
        ]
    );
    let kinds: Vec<&str> = lines.iter().map(|l| l.kind).collect();
    assert_eq!(kinds, vec!["category", "coop", "title", "donor", "donor", "note"]);
}

#[test]
fn the_record_carries_the_dua_as_body_text() {
    // سطح المكتب بيقرا body_text، فلازم التحليل يملاها من الملاحظات.
    let recs = parse_whatsapp_text(MSG);
    let rec = recs.first().expect("سجل واحد");
    assert_eq!(rec["body_text"], NOTE, "الدعاء لازم يتحفظ في السجل");
    assert_eq!(notes_lines(rec), vec![NOTE.to_string()]);
}

#[test]
fn old_records_without_body_text_still_show_the_notes() {
    let rec = json!({
        "category": "ذبائح امه واحده",
        "animal": "خروف",
        "purpose": "صدقة",
        "intention": "الشفاء",
        "notes": ["دعاء أول", "دعاء تاني"],
        "donors": [{ "name": "محمد أحمد" }],
    });
    assert_eq!(notes_lines(&rec), vec!["دعاء أول".to_string(), "دعاء تاني".to_string()]);
    let texts: Vec<String> = card_lines(&rec).into_iter().map(|l| l.text).collect();
    assert_eq!(
        texts,
        vec![
            "ذبائح امه واحده".to_string(),
            "1 خروف صدقة بالإطعام بنية الشفاء عن:".to_string(),
            "محمد أحمد".to_string(),
            "دعاء أول".to_string(),
            "دعاء تاني".to_string(),
        ]
    );
}

#[test]
fn counts_and_purposes_read_right() {
    let one = json!({ "animal": "خروف", "quantity": 1, "purpose": "أضحية", "donors": [] });
    assert_eq!(title_sentence(&one), "1 خروف أضحية عن:");

    let two = json!({ "animal": "خروف", "quantity": "2", "purpose": "عقيقة", "donors": [] });
    assert_eq!(title_sentence(&two), "2 خروف عقيقة بالإطعام عن:");

    let many = json!({ "animal": "خروف", "quantity": 3, "purpose": "نذر", "donors": [] });
    assert_eq!(title_sentence(&many), "3 خروف نذر بالإطعام عن:");

    let cow = json!({ "animal": "بقرة", "quantity": 2, "purpose": "صدقة", "donors": [] });
    assert_eq!(title_sentence(&cow), "2 بقرة صدقة بالإطعام عن:");
}

#[test]
fn two_donors_say_kulla_man_and_the_first_title_is_skipped() {
    // سجل قديم (لقب على كل متبرع): التحويل بيجيب اللقب المشترك في العنوان،
    // واللقب الفردي بيتحوّل تمييز على سطر صاحبه — نفس العرض القديم بالحرف.
    let mut rec = json!({
        "animal": "خروف",
        "purpose": "صدقة",
        "donors": [
            { "title1": "الحاج", "title2": "", "name": "أحمد" },
            { "title1": "الحاج", "title2": "الشيخ", "name": "محمود" }
        ],
    });
    donor_core::migrate_record(&mut rec);
    assert_eq!(rec["title"], "الحاج");
    assert_eq!(title_sentence(&rec), "1 خروف صدقة بالإطعام عن كلا من الحاج:");
    let texts: Vec<String> = card_lines(&rec).into_iter().map(|l| l.text).collect();
    // اللقب المشترك في سطر العنوان بس (قاعدة «اللقب الأول مش في خانة الاسم»)،
    // فمابيتكررش على سطر المتبرع التاني — اللي بيفضل على سطره هو التمييز.
    assert_eq!(texts, vec!["1 خروف صدقة بالإطعام عن كلا من الحاج:", "أحمد", "الشيخ/ محمود"]);
}

#[test]
fn card_json_is_what_the_ui_gets() {
    let recs = parse_whatsapp_text(MSG);
    let card = card_json(recs.first().expect("سجل واحد"));
    assert_eq!(card["status"], "معتمد");
    assert_eq!(card["title"], "1 خروف صدقة بالإطعام بنية الشفاء والعافية عن كلا من:");
    assert_eq!(card["notes"], json!([NOTE]));
    assert_eq!(card["donors"], json!(["نجاة ابو النور أمين", "رنا رضا صالح"]));
    assert_eq!(card["lines"].as_array().map(|a| a.len()), Some(6));
}

#[test]
fn companion_stays_with_its_donor_when_the_record_has_one_donor() {
    // «وال بيته» في سجل فيه متبرع واحد: المرافق بيفضل مرافق (سطر لوحده)، ومش
    // بيتحول متبرع تاني — القاعدة اللي المستخدم حددها 2026-12-20.
    let recs = parse_whatsapp_text("مؤسسة أمة_واحدة \n\n1️⃣ خروف صدقة بالاطعام بنيه الشفاء عن\n علي أنس علي\nوال بيته");
    let rec = recs.first().expect("سجل واحد");
    let donors = rec["donors"].as_array().expect("متبرعين");
    assert_eq!(donors.len(), 1);
    assert_eq!(donors[0]["name"], "علي أنس علي");
    assert_eq!(donors[0]["companion"], "وال بيته");
    assert_eq!(donors[0]["companion_inline"], false);
    assert_eq!(rec["body_text"], json!(""));
    let lines = card_lines(rec);
    let kinds: Vec<&str> = lines.iter().map(|l| l.kind).collect();
    assert_eq!(kinds, vec!["category", "title", "donor", "companion"]);
    assert_eq!(lines[3].text, "وال بيته");
}

#[test]
fn companion_inside_the_name_stays_a_companion() {
    // «و عائلته» جوه سطر الاسم في سجل فيه متبرع واحد: مرافق على سطر لوحده،
    // والاسم بيفضل الاسم لوحده.
    let recs = parse_whatsapp_text("1️⃣ خروف صدقة بالاطعام عن\n\n دكتور/ كريم المرسي و عائلته\n\nبنيه الشفاء و فك الكرب");
    let rec = recs.first().expect("سجل واحد");
    let donors = rec["donors"].as_array().expect("متبرعين");
    assert_eq!(donors.len(), 1);
    assert_eq!(donors[0]["name"], "كريم المرسي");
    assert_eq!(donors[0]["companion"], "و عائلته");
    assert_eq!(donors[0]["companion_inline"], false);
    assert_eq!(rec["intention"], "الشفاء وتفريج الكرب");
}

#[test]
fn a_sentence_line_is_a_note_not_a_donor() {
    // «مغ الدعوات بنجاح عملية القلب المفتوح» جملة/دعاء مش اسم: متبرع واحد والجملة ملاحظات.
    let recs = parse_whatsapp_text(
        "ضروري اليوم\nمؤسسه أمة واحدة \n\n1️⃣ خروف صدقة بالاطعام بنية الشفاء والفداء عن \n\nروفيدة عمرو محمد هيكل\n\nمغ الدعوات بنجاح عملية القلب المفتوح",
    );
    let rec = recs.first().expect("سجل واحد");
    assert_eq!(rec["donors"].as_array().map(|a| a.len()), Some(1));
    assert_eq!(rec["donors"][0]["name"], "روفيدة عمرو محمد هيكل");
    assert_eq!(rec["body_text"], json!("مغ الدعوات بنجاح عملية القلب المفتوح"));
    assert_eq!(title_sentence(rec), "1 خروف صدقة بالإطعام بنية الشفاء والفداء عن:");
    assert!(rec["flags"].as_array().map(|a| a.len()).unwrap_or(0) >= 1);
}
