//! «و ال بيته» مرافق واحد: الاسم يقف قبل «و»، والعبارة كلها تروح للمرافق.
//! قبل كده كان الاسم يخلص بـ«و ال» و«بيته» تنزل لوحدها مرافق.

use donor_core::parse_whatsapp_text;

fn donor(text: &str) -> serde_json::Value {
    let recs = parse_whatsapp_text(text);
    assert_eq!(recs.len(), 1, "سجل واحد متوقع");
    recs[0]["donors"][0].clone()
}

#[test]
fn wa_al_baytuhu_stays_whole() {
    let text = "مؤسسه أمة واحدة\n\n1️⃣ خروف صدقة بالاطعام بنيه الشفاء عن\n\nمحمد أمين محرم و ال بيته";
    let d = donor(text);
    assert_eq!(d["name"].as_str().unwrap(), "محمد أمين محرم");
    assert_eq!(d["companion"].as_str().unwrap(), "و ال بيته");
}

#[test]
fn the_second_name_works_the_same() {
    let text = "مؤسسه أمة واحدة\n\n1️⃣ خروف صدقة بالاطعام بنيه الشفاء عن\n\nاحمد أمين محرم و ال بيته";
    let d = donor(text);
    assert_eq!(d["name"].as_str().unwrap(), "احمد أمين محرم");
    assert_eq!(d["companion"].as_str().unwrap(), "و ال بيته");
}

#[test]
fn the_written_form_without_space_still_works() {
    let text = "مؤسسه أمة واحدة\n\n1️⃣ خروف صدقة بالاطعام عن\n\nمحمد أمين محرم وال بيته";
    let d = donor(text);
    assert_eq!(d["name"].as_str().unwrap(), "محمد أمين محرم");
    assert_eq!(d["companion"].as_str().unwrap(), "وال بيته");
}

#[test]
fn a_plain_name_gets_no_companion() {
    let text = "مؤسسه أمة واحدة\n\n1️⃣ خروف صدقة بالاطعام عن\n\nمحمد أمين محرم";
    let d = donor(text);
    assert_eq!(d["name"].as_str().unwrap(), "محمد أمين محرم");
    assert_eq!(d["companion"].as_str().unwrap_or(""), "");
}
