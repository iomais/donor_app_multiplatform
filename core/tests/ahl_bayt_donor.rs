//! «أهل بيت …» / «ال بيت …»: سطر بيت مش اسم فرد — يبقى متبرع في حالة واحدة بس:
//! لما يكون هو المحتوى الوحيد بعد «عن» ومفيش أي اسم متبرع تاني في السجل.

use serde_json::Value;

fn parse(text: &str) -> Vec<Value> {
    donor_core::parse_whatsapp_with_options_mem(text, &serde_json::json!({}), &serde_json::json!({}))
}

fn names(rec: &Value) -> Vec<String> {
    rec["donors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap_or("").to_string())
        .collect()
}

fn notes(rec: &Value) -> Vec<String> {
    // الملاحظات بقت نص واحد (body_text) — السطور بتتطلع منه وقت العرض.
    rec["body_text"]
        .as_str()
        .unwrap_or("")
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

fn flags(rec: &Value) -> Vec<String> {
    rec["flags"]
        .as_array()
        .map(|a| a.iter().map(|n| n.as_str().unwrap_or("").to_string()).collect())
        .unwrap_or_default()
}

const HEAD: &str = "مؤسسه أمة واحدة\n\n";

#[test]
fn ahl_bayt_alone_becomes_donor() {
    let text = format!(
        "{HEAD}1 خروف صدقه بالاطعام عن\nأهل بيت محمد جمال\n\nمع الدعاء بفك الكرب والغمه والستر والصحه والعافيه لاهلي اجمعين\n"
    );
    let out = parse(&text);
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(names(&out[0]), vec!["أهل بيت محمد جمال".to_string()]);
    assert_eq!(notes(&out[0]), vec!["مع الدعاء بفك الكرب والغمه والستر والصحه والعافيه لاهلي اجمعين".to_string()]);
    assert!(
        flags(&out[0]).iter().any(|f| f.contains("اتاخدت من الملاحظات")),
        "{:?}",
        flags(&out[0])
    );
}

#[test]
fn ahl_bayt_with_other_donor_stays_note() {
    let text = format!("{HEAD}1 خروف صدقه بالاطعام عن\nأهل بيت محمد جمال\nمحمد علي\n");
    let out = parse(&text);
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(names(&out[0]), vec!["محمد علي".to_string()]);
    assert!(notes(&out[0]).contains(&"أهل بيت محمد جمال".to_string()), "{:?}", notes(&out[0]));
}

#[test]
fn ahl_bayt_next_to_named_donor_on_start_line_stays_note() {
    let text = format!("{HEAD}1 خروف صدقه بالاطعام عن محمد علي\nأهل بيت محمد جمال\n");
    let out = parse(&text);
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(names(&out[0]), vec!["محمد علي".to_string()]);
    assert!(notes(&out[0]).contains(&"أهل بيت محمد جمال".to_string()), "{:?}", notes(&out[0]));
}

#[test]
// قرار المستخدم 31/12: مفيش استنتاج للنية من كلمات الدعاء، فالنية بتفضل فاضية
// والملاحظة بتفضل زي ما جت.
fn karb_in_dua_sets_intention_and_keeps_note() {
    let text = format!("{HEAD}1 خروف صدقه بالاطعام عن محمد جمال\n\nمع الدعاء بفك الكرب والستر لاهلي اجمعين\n");
    let out = parse(&text);
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0]["intention"].as_str().unwrap_or(""), "");
    assert_eq!(
        notes(&out[0]),
        vec!["مع الدعاء بفك الكرب والستر لاهلي اجمعين".to_string()]
    );
}

#[test]
// نفس القرار: «بتفريج الكرب» في الدعاء مش نية مستنتجة.
fn tafreej_word_in_dua_also_counts() {
    let text = format!("{HEAD}1 خروف صدقه بالاطعام عن محمد جمال\n\nوالدعاء بتفريج الكرب والهم\n");
    let out = parse(&text);
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0]["intention"].as_str().unwrap_or(""), "");
    assert!(notes(&out[0]).contains(&"والدعاء بتفريج الكرب والهم".to_string()));
}
