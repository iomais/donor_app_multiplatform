//! ترويسة السجل لما نص التعديل مافيهوش ترويسة: الكور لازم يقول للواجهة إن اسم
//! الوكيل/التعاون مش مكتوب في النص، عشان «تعديل» مايضيّعش الوكيل الأصلي.

use donor_core::{agent_defaults, default_options, parse_whatsapp_report};
use serde_json::Value;

fn records(text: &str) -> Vec<Value> {
    let out = parse_whatsapp_report(text, &default_options());
    out["records"].as_array().cloned().unwrap_or_default()
}

fn flag(rec: &Value, key: &str) -> bool {
    rec[key].as_bool().unwrap_or(false)
}

const WITH_HEADER: &str = "ذبائح ش/ايهاب\nبالتعاون مع: جروب \"قوافل الخير\"\n1 خروف عقيقة بالإطعام عن\nمحمد أمين محرم";

#[test]
fn header_in_text_sets_name_and_coop_flags() {
    let recs = records(WITH_HEADER);
    assert_eq!(recs.len(), 1, "{recs:?}");
    let r = &recs[0];
    assert_eq!(r["category"], "ذبائح ش/ايهاب");
    assert_eq!(r["coop"], "جروب \"قوافل الخير\"");
    assert!(flag(r, "agent_name_from_text"));
    assert!(flag(r, "agent_coop_from_text"));
    assert!(flag(r, "agent_from_text"));
    assert!(!flag(r, "agent_from_batch"));
}

#[test]
fn editing_the_record_source_alone_reports_no_agent_header() {
    let recs = records(WITH_HEADER);
    let source = recs[0]["source"].as_str().unwrap().to_string();
    // نص التعديل هو rec.source: من غير سطر الوكيل
    let again = records(&source);
    assert_eq!(again.len(), 1, "{again:?}");
    let r = &again[0];
    assert_eq!(r["category"], "ذبائح امه واحده", "المحلل بيرجع الافتراضي");
    assert_eq!(r["coop"], "");
    assert!(!flag(r, "agent_name_from_text"));
    assert!(!flag(r, "agent_coop_from_text"));
    assert!(!flag(r, "agent_from_text"));
    // العلم بيقول للمستخدم إن الوكيل افتراضي
    let flags: Vec<String> = r["flags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap_or("").to_string())
        .collect();
    assert!(flags.iter().any(|f| f.contains("مفيش ترويسة وكيل")), "{flags:?}");
}

#[test]
fn coop_only_in_text_keeps_the_agent_flag_off() {
    // «بالتعاون مع» قبل سطر البداية = ترويسة، لكن من غير اسم وكيل
    let text = "بالتعاون مع: فريق \"ومما رزقناهم ينفقون\"\n1 خروف عقيقة بالإطعام عن\nمحمد أمين محرم";
    let recs = records(text);
    assert_eq!(recs.len(), 1, "{recs:?}");
    let r = &recs[0];
    assert!(!flag(r, "agent_name_from_text"));
    assert!(flag(r, "agent_coop_from_text"));
    assert_eq!(r["coop"], "فريق \"ومما رزقناهم ينفقون\"");
}

#[test]
fn agent_defaults_carry_the_builtin_code_phones_and_coop() {
    let defs = agent_defaults();
    let list = defs.as_array().unwrap();
    let eh = list
        .iter()
        .find(|d| d["name"] == "ذبائح ش/ايهاب")
        .expect("ذبائح ش/ايهاب");
    assert_eq!(eh["code"], "EH");
    assert_eq!(eh["phones"][0], "01096795555");
    assert_eq!(eh["coop"], "جروب \"قوافل الخير\"");
    let nb = list
        .iter()
        .find(|d| d["name"] == "ذبائح نور البخاري")
        .expect("نور البخاري");
    assert_eq!(nb["code"], "NB");
    assert_eq!(nb["phones"][0], "01559881414");
    assert_eq!(nb["coop"], "");
    // الوكيل العادي مالوش أرقام ولا تعاون مدمج
    let uw = list.iter().find(|d| d["name"] == "ذبائح امه واحده").unwrap();
    assert_eq!(uw["code"], "UW");
    assert_eq!(uw["phones"].as_array().unwrap().len(), 0);
    assert_eq!(uw["coop"], "");
}
