//! واجهة C بسيطة فوق `donor_core` عشان تطبيق الأندرويد (Flutter) ينادي نفس
//! المحرك اللي بينادي عليه سطح المكتب، من غير أي منطق زيادة هنا.
//!
//! كل دالة بترجّع JSON في نص C، والذاكرة بتتحرر بـ `donor_free`.

use std::ffi::{c_char, CStr, CString};

use donor_core::parse::all::parse_all;
use donor_core::parse::record::Memory;
use donor_core::parse::settings::ParseSettings;

fn into_c(s: String) -> *mut c_char {
    match CString::new(s) {
        Ok(c) => c.into_raw(),
        Err(_) => CString::new("{\"error\":\"nul byte\"}")
            .map(|c| c.into_raw())
            .unwrap_or(std::ptr::null_mut()),
    }
}

fn json_record(r: &donor_core::parse::all::Record) -> serde_json::Value {
    serde_json::json!({
        "no": r.no,
        "category": r.category,
        "coop": r.coop,
        "quantity": r.quantity,
        "animal": r.animal,
        "purpose": r.purpose,
        "intention": r.intention,
        "notes": r.notes,
        "flags": r.flags,
        "slaughter": r.slaughter,
        "donors": r.donors.iter().map(|d| serde_json::json!({
            "title1": d.title1,
            "title2": d.title2,
            "name": d.name,
            "gender": d.gender,
            "hint": d.hint,
            "sook": d.sook,
            "intention": d.intention,
        })).collect::<Vec<_>>(),
    })
}

/// نص واتساب كامل -> {"records":[...], "excluded":[...], "ignored":N}
#[no_mangle]
pub extern "C" fn donor_parse_whatsapp(ptr: *const c_char) -> *mut c_char {
    if ptr.is_null() {
        return into_c("{\"error\":\"null input\"}".to_string());
    }
    let text = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().to_string();
    let settings = ParseSettings::default();
    let mem = Memory::default();
    let out = parse_all(&text, 1, &settings, &mem);
    let body = serde_json::json!({
        "records": out.records.iter().map(json_record).collect::<Vec<_>>(),
        "excluded": out.excluded.iter().map(json_record).collect::<Vec<_>>(),
        "ignored": out.ignored,
    });
    into_c(body.to_string())
}

/// نفس التحليل بس بإعدادات المستخدم (محتوى lists.json) -> {"records":...}
#[no_mangle]
pub extern "C" fn donor_parse_whatsapp_settings(
    ptr: *const c_char,
    settings_ptr: *const c_char,
) -> *mut c_char {
    if ptr.is_null() {
        return into_c("{\"error\":\"null input\"}".to_string());
    }
    let text = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().to_string();
    let settings = if settings_ptr.is_null() {
        ParseSettings::default()
    } else {
        let raw = unsafe { CStr::from_ptr(settings_ptr) }
            .to_string_lossy()
            .to_string();
        match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(value) => ParseSettings::from_options(&value),
            Err(_) => ParseSettings::default(),
        }
    };
    let mem = Memory::default();
    let out = parse_all(&text, 1, &settings, &mem);
    let body = serde_json::json!({
        "records": out.records.iter().map(json_record).collect::<Vec<_>>(),
        "excluded": out.excluded.iter().map(json_record).collect::<Vec<_>>(),
        "ignored": out.ignored,
    });
    into_c(body.to_string())
}

/// تصدير TXT من الموقع -> [records]
#[no_mangle]
pub extern "C" fn donor_parse_txt(ptr: *const c_char) -> *mut c_char {
    if ptr.is_null() {
        return into_c("{\"error\":\"null input\"}".to_string());
    }
    let text = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().to_string();
    let recs = donor_core::parse_txt_export(&text);
    into_c(serde_json::Value::Array(recs).to_string())
}

/// نسخة المحرك، عشان الواجهة تقدر تعرض أي كور شغال.
#[no_mangle]
pub extern "C" fn donor_core_version() -> *mut c_char {
    into_c(env!("CARGO_PKG_VERSION").to_string())
}

#[no_mangle]
pub extern "C" fn donor_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}
