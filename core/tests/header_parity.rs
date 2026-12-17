use donor_core::parse::settings::{parse_record_header, phone_key, preamble_phone_keys, Agent, ParseSettings};
use serde::Deserialize;

#[derive(Deserialize)]
struct HeaderCase { lines: Vec<String>, cat: String, coop: String, notes: Vec<String> }
#[derive(Deserialize)]
struct StrCase { s: String, v: String }
#[derive(Deserialize)]
struct LinesCase { lines: Vec<String>, v: Vec<String> }
#[derive(Deserialize)]
struct Fixtures {
    header: Vec<HeaderCase>,
    phone_key: Vec<StrCase>,
    preamble: Vec<LinesCase>,
}

fn settings() -> ParseSettings {
    let mut s = ParseSettings::default();
    s.agents = vec![
        Agent { name: "ذبائح نور البخاري".into(), phones: vec!["01559881414".into()], coop: "".into() },
        Agent {
            name: "ذبائح ش/ايهاب".into(),
            phones: vec!["01096795555".into()],
            coop: "جروب \"قوافل الخير\"".into(),
        },
    ];
    s
}

#[test]
fn header_matches_python() {
    let f: Fixtures = serde_json::from_str(include_str!("fixtures/header.json")).unwrap();
    let s = settings();
    let mut bad = 0;
    for c in &f.header {
        let mut notes: Vec<String> = Vec::new();
        let (cat, coop, _from_batch, _from_text) = parse_record_header(&c.lines, &s, &mut notes);
        if cat != c.cat || coop != c.coop || notes != c.notes {
            bad += 1;
            eprintln!(
                "header {:?} want ({:?},{:?},{:?}) got ({:?},{:?},{:?})",
                c.lines, c.cat, c.coop, c.notes, cat, coop, notes
            );
        }
    }
    for c in &f.phone_key {
        let got = phone_key(&c.s);
        if got != c.v {
            bad += 1;
            eprintln!("phone_key {:?} want {:?} got {:?}", c.s, c.v, got);
        }
    }
    for c in &f.preamble {
        let got = preamble_phone_keys(&c.lines);
        if got != c.v {
            bad += 1;
            eprintln!("preamble {:?} want {:?} got {:?}", c.lines, c.v, got);
        }
    }
    assert_eq!(bad, 0, "{} حالات مختلفة", bad);
}


// ---------- وكيل الباتش: ترويسة للسجلات اللي مالهاش ترويسة ----------

fn batch_settings(agent: &str, coop: Option<&str>) -> ParseSettings {
    let mut s = ParseSettings::default();
    s.agents = vec![Agent {
        name: "أضاحي النبيلة".into(),
        phones: vec![],
        coop: "مؤسسة النبيلة".into(),
    }];
    s.batch_agent = agent.into();
    s.batch_coop = coop.unwrap_or("").into();
    s.batch_coop_set = coop.is_some();
    s
}

#[test]
fn batch_agent_fills_headerless_record() {
    let s = batch_settings("أضاحي النبيلة", None);
    let mut notes: Vec<String> = Vec::new();
    let (cat, coop, from_batch, _from_text) = parse_record_header(&[], &s, &mut notes);
    assert_eq!(cat, "أضاحي النبيلة");
    // التعاون الافتراضي بتاع الوكيل من القوايم
    assert_eq!(coop, "مؤسسة النبيلة");
    assert!(from_batch);
}

#[test]
fn batch_agent_keeps_message_header() {
    let s = batch_settings("أضاحي النبيلة", None);
    let mut notes: Vec<String> = Vec::new();
    let lines = vec!["بالتعاون مع مؤسسة الخير".to_string()];
    let (cat, coop, from_batch, _from_text) = parse_record_header(&lines, &s, &mut notes);
    assert_eq!(coop, "مؤسسة الخير");
    assert_eq!(cat, ParseSettings::default().default_category);
    assert!(!from_batch);
}

#[test]
fn no_batch_agent_keeps_old_behaviour() {
    let s = ParseSettings::default();
    let mut notes: Vec<String> = Vec::new();
    let (cat, coop, from_batch, _from_text) = parse_record_header(&[], &s, &mut notes);
    assert_eq!(cat, ParseSettings::default().default_category);
    assert_eq!(coop, "");
    assert!(!from_batch);
}

#[test]
fn batch_agent_rides_through_options_json() {
    let text = "1️⃣ خروف صدقة بالإطعام عن\nالحاج/ ابو محمد حمدي\n";
    let options = serde_json::json!({
        "batch_agent": "أضاحي النبيلة",
        "agent_settings": { "أضاحي النبيلة": { "default_coop": "مؤسسة النبيلة" } },
    });
    let out = donor_core::parse_whatsapp_with_options_mem(text, &options, &serde_json::json!({}));
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0]["category"], "أضاحي النبيلة");
    assert_eq!(out[0]["coop"], "مؤسسة النبيلة");
    assert_eq!(out[0]["agent_from_batch"], true);

    // من غير اختيار: مفيش أي إضافة من الباتش
    let out2 = donor_core::parse_whatsapp_with_options_mem(text, &serde_json::json!({}), &serde_json::json!({}));
    assert_eq!(out2.len(), 1, "{out2:?}");
    assert_eq!(out2[0]["agent_from_batch"], false);
}

#[test]
fn explicit_empty_coop_beats_agent_default() {
    // المستخدم اختار «— من غير —» بنفسه: السطر بيتشال حتى لو الوكيل ليه افتراضي
    let s = batch_settings("أضاحي النبيلة", Some(""));
    let mut notes: Vec<String> = Vec::new();
    let (cat, coop, from_batch, _from_text) = parse_record_header(&[], &s, &mut notes);
    assert_eq!(cat, "أضاحي النبيلة");
    assert_eq!(coop, "");
    assert!(from_batch);
}

#[test]
fn explicit_coop_is_used_as_is() {
    let s = batch_settings("أضاحي النبيلة", Some("مدرسة البيان"));
    let mut notes: Vec<String> = Vec::new();
    let (_, coop, _, _) = parse_record_header(&[], &s, &mut notes);
    assert_eq!(coop, "مدرسة البيان");
}

#[test]
fn empty_coop_choice_rides_through_options_json() {
    let text = "1️⃣ خروف صدقة بالإطعام عن\nالحاج/ ابو محمد حمدي\n";
    let base = serde_json::json!({
        "batch_agent": "أضاحي النبيلة",
        "agent_settings": { "أضاحي النبيلة": { "default_coop": "مؤسسة النبيلة" } },
    });
    // من غير مفتاح batch_coop = افتراضي الوكيل
    let a = donor_core::parse_whatsapp_with_options_mem(text, &base, &serde_json::json!({}));
    assert_eq!(a[0]["coop"], "مؤسسة النبيلة", "{a:?}");

    // المفتاح موجود وفاضي = اختيار المستخدم «بدون تعاون»
    let mut with_empty = base.clone();
    with_empty["batch_coop"] = serde_json::json!("");
    let b = donor_core::parse_whatsapp_with_options_mem(text, &with_empty, &serde_json::json!({}));
    assert_eq!(b[0]["coop"], "", "{b:?}");
    assert_eq!(b[0]["agent_from_batch"], true);

    // مفتاح بقيمة = القيمة دي بالظبط
    let mut with_value = base.clone();
    with_value["batch_coop"] = serde_json::json!("مدرسة البيان");
    let c = donor_core::parse_whatsapp_with_options_mem(text, &with_value, &serde_json::json!({}));
    assert_eq!(c[0]["coop"], "مدرسة البيان", "{c:?}");
}
