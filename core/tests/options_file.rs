//! ملف الخيارات واحد على الكمبيوتر والموبايل: `lists.json`.
//! الكمبيوتر كان بيكتب في `options.json` لوحده، فإعدادات الوكلاء اللي اتعملت
//! على الموبايل ماكانتش بتظهر في تاب القوائم.

use std::fs;
use std::path::PathBuf;

use donor_core::Store;
use serde_json::json;

fn tmp(tag: &str) -> PathBuf {
    let mut d = std::env::temp_dir();
    d.push(format!("donor-options-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn the_options_file_is_lists_json() {
    let dir = tmp("path");
    let store = Store::new(&dir);
    assert_eq!(store.options_path(), dir.join("lists.json"));
    store
        .save_options(&json!({"agent_settings": {"الشيخ ايهاب": {"code_letter": "EH"}}}))
        .unwrap();
    assert!(dir.join("lists.json").exists(), "الحفظ لازم يكون في lists.json");
    assert!(!dir.join("options.json").exists(), "ماينفعش نكتب ملف تاني");
    let back = store.load_options().unwrap();
    assert_eq!(back["agent_settings"]["الشيخ ايهاب"]["code_letter"], "EH");
}

#[test]
fn an_old_options_file_is_carried_over_once() {
    let dir = tmp("legacy");
    fs::write(
        dir.join("options.json"),
        json!({"agent_settings": {"ذبائح ش/ايهاب": {"phones": ["01000000000"]}}}).to_string(),
    )
    .unwrap();
    let store = Store::new(&dir);
    let got = store.load_options().unwrap();
    assert_eq!(got["agent_settings"]["ذبائح ش/ايهاب"]["phones"][0], "01000000000");
    assert!(dir.join("lists.json").exists(), "الملف الجديد لازم يتعمل");
    assert!(dir.join("options.json.migrated").exists(), "القديم بيتغيّر اسمه مرة واحدة");
    // تاني مرة: مفيش تكرار ولا ضياع
    let again = store.load_options().unwrap();
    assert_eq!(again["agent_settings"]["ذبائح ش/ايهاب"]["phones"][0], "01000000000");
}

#[test]
fn when_both_files_exist_lists_json_wins_and_nothing_is_lost() {
    let dir = tmp("both");
    fs::write(
        dir.join("lists.json"),
        json!({
            "agent_settings": {"ذبائح ش/ايهاب": {"code_letter": "EH"}},
            "categories": ["ذبائح امه واحده", "ذبائح ش/ايهاب"]
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        dir.join("options.json"),
        json!({
            "agent_settings": {
                "ذبائح ش/ايهاب": {"code_letter": "OLD"},
                "اضاحي ش/هادي": {"code_letter": "HD"}
            },
            "intentions": ["الشفاء من المرض"]
        })
        .to_string(),
    )
    .unwrap();
    let store = Store::new(&dir);
    let got = store.load_options().unwrap();
    // الموجود في lists.json بيفضل زي ما هو
    assert_eq!(got["agent_settings"]["ذبائح ش/ايهاب"]["code_letter"], "EH");
    // والوكيل اللي في options.json بس بيتضم
    assert_eq!(got["agent_settings"]["اضاحي ش/هادي"]["code_letter"], "HD");
    // وأي مفتاح تاني ناقص بيتضم
    assert!(got["intentions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v == "الشفاء من المرض"));
    // والقوايم الافتراضية اتكملت برضه
    assert!(got["categories"].as_array().unwrap().len() >= 2);
}
