#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! طبقة Tauri: أوامر صغيرة بتتكلم مع donor_core. المنطق كله في الـ core.

use std::sync::Mutex;

mod listener;

use donor_core::{next_code, stamp, status_of, totals, Store};
use serde_json::{json, Value};
use tauri::Manager;

struct AppState {
    store: Mutex<Store>,
}

#[tauri::command]
fn list_records(state: tauri::State<'_, AppState>) -> Result<Vec<Value>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.load()
}

#[tauri::command]
fn app_info(state: tauri::State<'_, AppState>) -> Result<Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let records = store.load()?;
    Ok(json!({
        "dir": store.dir().to_string_lossy(),
        "records_path": store.records_path().to_string_lossy(),
        "count": records.len(),
        "totals": totals(&records),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

/// حفظ سجل: لو الكود موجود بيتحدّث، ولو جديد بيتضاف بكود جديد.
#[tauri::command]
fn save_record(state: tauri::State<'_, AppState>, mut record: Value) -> Result<Vec<Value>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut records = store.load()?;
    let code = record
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if code.is_empty() {
        let new_code = next_code(&records);
        if let Some(obj) = record.as_object_mut() {
            obj.insert("code".into(), Value::String(new_code));
            obj.entry("timestamp".to_string())
                .or_insert_with(|| Value::String(stamp()));
            obj.insert("status".into(), Value::String("معتمد".into()));
        }
        records.push(record);
    } else {
        let mut replaced = false;
        for existing in records.iter_mut() {
            let same = existing
                .get("code")
                .and_then(|v| v.as_str())
                .map(|c| c == code)
                .unwrap_or(false);
            if same {
                *existing = record.clone();
                replaced = true;
                break;
            }
        }
        if !replaced {
            records.push(record);
        }
    }

    store.save(&records)?;
    Ok(records)
}

/// الحذف في التطبيق علامة على السجل مش مسح نهائي، عشان الأرشفة والمراجعة.
#[tauri::command]
fn delete_record(state: tauri::State<'_, AppState>, code: String) -> Result<Vec<Value>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut records = store.load()?;
    for rec in records.iter_mut() {
        let same = rec
            .get("code")
            .and_then(|v| v.as_str())
            .map(|c| c == code)
            .unwrap_or(false);
        if same {
            if let Some(obj) = rec.as_object_mut() {
                obj.insert("deleted".into(), Value::Bool(true));
            }
        }
    }
    store.save(&records)?;
    Ok(records)
}

#[tauri::command]
fn restore_record(state: tauri::State<'_, AppState>, code: String) -> Result<Vec<Value>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut records = store.load()?;
    for rec in records.iter_mut() {
        let same = rec
            .get("code")
            .and_then(|v| v.as_str())
            .map(|c| c == code)
            .unwrap_or(false);
        if same {
            if let Some(obj) = rec.as_object_mut() {
                obj.remove("deleted");
            }
        }
    }
    store.save(&records)?;
    Ok(records)
}

#[tauri::command]
fn export_records(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let records = store.load()?;
    store.export(&records)
}

#[tauri::command]
fn import_records(state: tauri::State<'_, AppState>, text: String) -> Result<Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let (records, added) = store.import(&text)?;
    Ok(json!({ "added": added, "records": records }))
}

#[tauri::command]
fn archive_records(state: tauri::State<'_, AppState>) -> Result<Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let records = store.load()?;
    let (kept, path) = store.archive(&records)?;
    Ok(json!({ "path": path, "records": kept }))
}

#[tauri::command]
fn load_options(state: tauri::State<'_, AppState>) -> Result<Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.load_options()
}

#[tauri::command]
fn save_options(state: tauri::State<'_, AppState>, options: Value) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.save_options(&options)
}

/// تفاصيل سجل واحد لمعاينة البطاقة (نفس ترتيب سطور الطباعة).

/// تحليل نص TXT مُصدَّر من البرنامج الأصلي (نفس سلوك parse_txt_file) من غير حفظ.
#[tauri::command]
fn parse_txt_text(text: String) -> Result<Vec<Value>, String> {
    Ok(donor_core::parse_txt_export(&text))
}

/// تحليل لصقة واتساب بمحلل Rust (نفس سلوك البرنامج الأصلي).
/// بياخد إعدادات المستخدم من lists.json عشان الوكلاء وأرقامهم وخصوماتهم تتحسب.
#[tauri::command]
fn parse_whatsapp_text(
    state: tauri::State<'_, AppState>,
    text: String,
) -> Result<Vec<Value>, String> {
    let options = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.load_options().unwrap_or_else(|_| serde_json::json!({}))
    };
    Ok(donor_core::parse_whatsapp_with_options(&text, &options))
}

/// نفس التحليل، بس بيرجّع كمان أسباب الرفض اللي المحلل طلعها (عشان الكارت الأحمر).
#[tauri::command]
fn parse_whatsapp_report(
    state: tauri::State<'_, AppState>,
    text: String,
) -> Result<Value, String> {
    let options = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.load_options().unwrap_or_else(|_| serde_json::json!({}))
    };
    Ok(donor_core::parse_whatsapp_report(&text, &options))
}

/// تغيير حالة سجل (اعتماد / إرجاع للمراجعة).
#[tauri::command]
fn set_status(state: tauri::State<'_, AppState>, code: String, status: String) -> Result<Vec<Value>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut records = store.load()?;
    for rec in records.iter_mut() {
        let same = rec.get("code").and_then(|v| v.as_str()).map(|c| c == code).unwrap_or(false);
        if same {
            if let Some(obj) = rec.as_object_mut() {
                obj.insert("status".into(), Value::String(status.clone()));
                if status == "معتمد" {
                    obj.remove("deleted");
                }
            }
        }
    }
    store.save(&records)?;
    Ok(records)
}

#[tauri::command]
fn record_card(record: Value) -> Value {
    json!({
        "status": status_of(&record),
        "lines": card_lines(&record),
    })
}

fn card_lines(rec: &Value) -> Vec<String> {
    let text = |key: &str| -> String {
        rec.get(key)
            .map(|v| match v {
                Value::String(s) => s.trim().to_string(),
                Value::Null => String::new(),
                other => other.to_string().trim_matches('"').to_string(),
            })
            .unwrap_or_default()
    };

    let mut lines: Vec<String> = Vec::new();
    let category = text("category");
    let coop = text("coop");
    if !category.is_empty() || !coop.is_empty() {
        let mut first = category.clone();
        if !coop.is_empty() {
            if !first.is_empty() {
                first.push_str("  |  ");
            }
            first.push_str(&coop);
        }
        lines.push(first);
    }

    let qty = donor_core::quantity_of(rec.get("quantity"));
    let animal = text("animal");
    let purpose = if text("purpose").is_empty() {
        "أضحية".to_string()
    } else {
        text("purpose")
    };
    let intention = text("intention");
    let mut second = format!("{qty} {animal} {purpose}");
    if !intention.is_empty() {
        second.push(' ');
        second.push_str(&intention);
    }
    lines.push(second.trim().to_string());

    let title1 = text("title1");
    let donors = rec
        .get("donors")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if !donors.is_empty() {
        let mut head = String::from("بالإطعام عن كلٍّ من");
        if !title1.is_empty() {
            head.push(' ');
            head.push_str(&title1);
        }
        lines.push(head);
        for donor in donors {
            let sook = donor.get("sook").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
            let title2 = donor.get("title2").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
            let name = donor.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
            let mut line = String::new();
            if !sook.is_empty() {
                line.push_str(&format!("{sook}: "));
            }
            if !title2.is_empty() {
                line.push_str(&title2);
                line.push_str("/ ");
            }
            line.push_str(&name);
            if !line.trim().is_empty() {
                lines.push(line.trim().to_string());
            }
        }
    }

    let body = text("body_text");
    if !body.is_empty() {
        lines.push(body);
    }

    lines
}

fn main() {
    let app = tauri::Builder::default()
        .setup(|app| {
            let dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            app.manage(AppState {
                store: Mutex::new(Store::new(dir)),
            });
            app.manage(listener::Listener::new());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_records,
            app_info,
            save_record,
            delete_record,
            restore_record,
            export_records,
            import_records,
            archive_records,
            load_options,
            save_options,
            parse_txt_text, parse_whatsapp_text, parse_whatsapp_report,
            set_status,
            record_card,
            listener::listen_connect,
            listener::listen_set_group,
            listener::listen_pause,
            listener::listen_quit,
            listener::listen_groups,
            listener::listen_logout,
            listener::listen_status,
            listener::install_listener,
            listener::listener_state
        ])
        .build(tauri::generate_context!())
        .expect("خطأ في تجهيز التطبيق");

    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event {
            handle.state::<listener::Listener>().kill();
        }
    });
}
