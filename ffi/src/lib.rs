//! واجهة C بسيطة فوق `donor_core` عشان تطبيق الأندرويد (Flutter) ينادي نفس
//! المحرك اللي بينادي عليه سطح المكتب، من غير أي منطق زيادة هنا.
//!
//! كل دالة بترجّع JSON في نص C، والذاكرة بتتحرر بـ `donor_free`.

use std::ffi::{c_char, CStr, CString};

use std::sync::Mutex;

use donor_core::parse::all::parse_all;
use donor_core::parse::record::Memory;
use donor_core::parse::settings::ParseSettings;
use donor_pdf::layout::Logos;
use donor_pdf::{render_pdf, FontBytes};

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
            "companion": d.companion,
        })).collect::<Vec<_>>(),
    })
}

/// كل قوائم التطبيق (وكلاء وأكوادهم، تعاون، أنواع، أغراض، نيّات، ألقاب) -> JSON
#[no_mangle]
pub extern "C" fn donor_lists_api() -> *mut c_char {
    into_c(donor_core::lists::all().to_string())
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
    // الإعدادات ممكن تشيل كمان "memory" = ذاكرة الأسماء (الملف المولّد +
    // اللي اتعلمناه)، عشان المحلل يعرف الأسماء على الأندرويد كمان.
    let (settings, mem) = if settings_ptr.is_null() {
        (ParseSettings::default(), Memory::default())
    } else {
        let raw = unsafe { CStr::from_ptr(settings_ptr) }
            .to_string_lossy()
            .to_string();
        match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(value) => {
                let mem = match value.get("memory") {
                    Some(m) if m.is_object() => donor_core::memory_from_json(m),
                    _ => Memory::default(),
                };
                (ParseSettings::from_options(&value), mem)
            }
            Err(_) => (ParseSettings::default(), Memory::default()),
        }
    };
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
/// التكويد المشترك: {"op": "...", ...} -> JSON.
/// نفس الدالة اللي سطح المكتب بينادي عليها (donor_core::codes::api).
#[no_mangle]
pub extern "C" fn donor_codes_api(request: *const c_char) -> *mut c_char {
    let text = if request.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(request) }.to_string_lossy().to_string()
    };
    into_c(donor_core::codes::api(&text))
}

/// بصمة الكوميت اللي الكور اتبنى منها (شوف ffi/build.rs). بتقراها
/// tool/check_so_fresh.sh وبتتأكد إن المكتبة مش قديمة قبل أي بناء.
#[no_mangle]
pub extern "C" fn donor_core_version() -> *mut c_char {
    into_c(format!("donor-core@{}", env!("DONOR_GIT_COMMIT")))
}

#[no_mangle]
pub extern "C" fn donor_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

// ---------------------------------------------------------------- طباعة PDF

/// الخطوط واللوجوهات اللي التطبيق بيبعتها مرة واحدة عند أول طباعة.
#[derive(Default)]
struct PdfAssets {
    ui: Vec<u8>,
    org: Vec<u8>,
    coop: Vec<u8>,
    title: Vec<u8>,
    name: Vec<u8>,
    notes: Vec<u8>,
    emoji: Option<Vec<u8>>,
    logo_default: Option<Vec<u8>>,
    logo_noor: Option<Vec<u8>>,
}

static PDF_ASSETS: Mutex<Option<PdfAssets>> = Mutex::new(None);
static PDF_WARNINGS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// خطوط الطباعة: الدور = ui / org / coop / title / name / notes / emoji.
/// بيرجّع 1 لو اتخزن، و0 لو الدور مش معروف أو البيانات فاضية.
#[no_mangle]
pub extern "C" fn donor_pdf_set_font(role: *const c_char, data: *const u8, len: usize) -> i32 {
    if role.is_null() || data.is_null() || len == 0 {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(role) }.to_string_lossy().to_string();
    let bytes = unsafe { std::slice::from_raw_parts(data, len) }.to_vec();
    let mut guard = match PDF_ASSETS.lock() {
        Ok(g) => g,
        Err(_) => return 0,
    };
    let assets = guard.get_or_insert_with(PdfAssets::default);
    match name.as_str() {
        "ui" => assets.ui = bytes,
        "org" => assets.org = bytes,
        "coop" => assets.coop = bytes,
        "title" => assets.title = bytes,
        "name" => assets.name = bytes,
        "notes" => assets.notes = bytes,
        "emoji" => assets.emoji = Some(bytes),
        _ => return 0,
    }
    1
}

/// لوجوهات الطباعة: الدور = logo_default / logo_noor.
#[no_mangle]
pub extern "C" fn donor_pdf_set_logo(role: *const c_char, data: *const u8, len: usize) -> i32 {
    if role.is_null() || data.is_null() || len == 0 {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(role) }.to_string_lossy().to_string();
    let bytes = unsafe { std::slice::from_raw_parts(data, len) }.to_vec();
    let mut guard = match PDF_ASSETS.lock() {
        Ok(g) => g,
        Err(_) => return 0,
    };
    let assets = guard.get_or_insert_with(PdfAssets::default);
    match name.as_str() {
        "logo_default" => assets.logo_default = Some(bytes),
        "logo_noor" => assets.logo_noor = Some(bytes),
        _ => return 0,
    }
    1
}

/// سجلات JSON -> بايتات PDF. بيرجّع مؤشر للبايتات وطولها في `out_len`
/// (والذاكرة بتتحرر بـ `donor_pdf_free`)، أو null لو حصل خطأ أو الخطوط ناقصة.
#[no_mangle]
pub extern "C" fn donor_pdf_render(records_json: *const c_char, out_len: *mut usize) -> *mut u8 {
    if out_len.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { *out_len = 0 };
    if records_json.is_null() {
        return std::ptr::null_mut();
    }
    let text = unsafe { CStr::from_ptr(records_json) }
        .to_string_lossy()
        .to_string();
    let parsed: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return std::ptr::null_mut(),
    };
    let mut records: Vec<serde_json::Value> = match parsed {
        serde_json::Value::Array(a) => a,
        serde_json::Value::Object(_) => vec![parsed],
        _ => return std::ptr::null_mut(),
    };
    // نفس اللي بيحصل في الطباعة على الكمبيوتر: سطور العرض بتتعاد من بيانات
    // السجل قبل الرسم، فالتمييز يظهر على الورق حتى لو السجل محفوظ بسطور قديمة.
    for rec in records.iter_mut() {
        donor_core::refresh_card_lines(rec);
    }
    let (fonts, logos) = {
        let guard = match PDF_ASSETS.lock() {
            Ok(g) => g,
            Err(_) => return std::ptr::null_mut(),
        };
        let assets = match guard.as_ref() {
            Some(a) => a,
            None => return std::ptr::null_mut(),
        };
        if assets.ui.is_empty()
            || assets.org.is_empty()
            || assets.coop.is_empty()
            || assets.title.is_empty()
            || assets.name.is_empty()
            || assets.notes.is_empty()
        {
            return std::ptr::null_mut();
        }
        (
            FontBytes {
                ui: assets.ui.clone(),
                org: assets.org.clone(),
                coop: assets.coop.clone(),
                title: assets.title.clone(),
                name: assets.name.clone(),
                notes: assets.notes.clone(),
                emoji: assets.emoji.clone(),
            },
            Logos {
                default_logo: assets.logo_default.clone(),
                noor_logo: assets.logo_noor.clone(),
            },
        )
    };
    let out = match render_pdf(&records, &fonts, &logos) {
        Ok(o) => o,
        Err(_) => return std::ptr::null_mut(),
    };
    if let Ok(mut w) = PDF_WARNINGS.lock() {
        *w = out.warnings.clone();
    }
    let mut boxed = out.bytes.into_boxed_slice();
    let len = boxed.len();
    let ptr = boxed.as_mut_ptr();
    std::mem::forget(boxed);
    unsafe { *out_len = len };
    ptr
}

/// تحرير بايتات الـPDF اللي رجعت من `donor_pdf_render`.
#[no_mangle]
pub extern "C" fn donor_pdf_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        drop(Vec::from_raw_parts(ptr, len, len));
    }
}

/// تحذيرات آخر طباعة (JSON array من النصوص).
#[no_mangle]
pub extern "C" fn donor_pdf_warnings() -> *mut c_char {
    let list = PDF_WARNINGS
        .lock()
        .map(|w| w.clone())
        .unwrap_or_default();
    into_c(serde_json::json!(list).to_string())
}

// ============================================================
// عميل الموقع (رفع / حذف / تحميل) — نفس المحرك لسطح المكتب وأندرويد
// ============================================================

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use donor_core::site::{SiteClient, SiteRow};

struct SiteEntry {
    client: Arc<Mutex<SiteClient>>,
    cancel: Arc<AtomicBool>,
}

static SITE_HANDLES: Mutex<Vec<Option<SiteEntry>>> = Mutex::new(Vec::new());

fn json_str(v: Option<&serde_json::Value>) -> String {
    match v {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

fn read_c(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }.to_string_lossy().to_string()
}

fn err_json(msg: &str) -> *mut c_char {
    into_c(serde_json::json!({"ok": false, "error": msg}).to_string())
}

fn with_client<F>(handle: i64, f: F) -> *mut c_char
where
    F: FnOnce(&Arc<Mutex<SiteClient>>, &Arc<AtomicBool>) -> *mut c_char,
{
    let guard = match SITE_HANDLES.lock() {
        Ok(g) => g,
        Err(_) => return err_json("registry poisoned"),
    };
    let entry = match guard.get(handle as usize).and_then(|e| e.as_ref()) {
        Some(e) => e,
        None => return err_json("bad handle"),
    };
    let client = entry.client.clone();
    let cancel = entry.cancel.clone();
    drop(guard);
    f(&client, &cancel)
}

/// فتح عميل: بيرجّع {"handle": N}
#[no_mangle]
pub extern "C" fn donor_site_open(
    user_ptr: *const c_char,
    pass_ptr: *const c_char,
    dir_ptr: *const c_char,
    options_ptr: *const c_char,
) -> *mut c_char {
    let user = read_c(user_ptr);
    let pass = read_c(pass_ptr);
    let dir = read_c(dir_ptr);
    let options_raw = read_c(options_ptr);
    let mut client = SiteClient::new(&user, &pass);
    let cancel = Arc::new(AtomicBool::new(false));
    client.set_cancel_flag(cancel.clone());
    // أرقام الأنواع والأغراض من lists.json — المصدر الواحد
    let site_options: serde_json::Value =
        serde_json::from_str(&options_raw).unwrap_or_else(|_| serde_json::json!({}));
    client.set_site_maps_from_options(&site_options);
    if !dir.trim().is_empty() {
        let codes = donor_core::codes::Codes::new(dir.trim());
        let options: serde_json::Value = serde_json::from_str(&options_raw)
            .unwrap_or_else(|_| serde_json::json!({}));
        client.set_code_generator(Arc::new(move |record: &serde_json::Value| {
            let taken = std::collections::HashSet::new();
            donor_core::codes::make_code(&codes, record, &taken, None, true, &options)
        }));
    }
    let entry = SiteEntry {
        client: Arc::new(Mutex::new(client)),
        cancel,
    };
    let mut guard = match SITE_HANDLES.lock() {
        Ok(g) => g,
        Err(_) => return err_json("registry poisoned"),
    };
    let handle = guard.len();
    guard.push(Some(entry));
    into_c(serde_json::json!({"ok": true, "handle": handle}).to_string())
}

/// تسجيل الدخول + قراءة خرايط الأرقام -> {"ok":bool,"error":..,"maps":{..}}
#[no_mangle]
pub extern "C" fn donor_site_login(handle: i64) -> *mut c_char {
    with_client(handle, |client, _cancel| {
        let mut guard = match client.lock() {
            Ok(g) => g,
            Err(_) => return err_json("client poisoned"),
        };
        guard.reset_cancel();
        match guard.login() {
            Ok(()) => into_c(
                serde_json::json!({
                    "ok": true,
                    "logged_in": guard.logged_in,
                    "default_code": guard.default_code,
                    "maps": guard.maps(),
                })
                .to_string(),
            ),
            Err(e) => into_c(serde_json::json!({"ok": false, "error": e}).to_string()),
        }
    })
}

/// قراءة أرقام الأنواع والأغراض من فورم الموقع (قراءة بس)
/// -> {"ok":true,"types":{اسم:رقم},"purposes":{اسم:رقم}}
#[no_mangle]
pub extern "C" fn donor_site_options_live(handle: i64) -> *mut c_char {
    with_client(handle, |client, _cancel| {
        let mut guard = match client.lock() {
            Ok(g) => g,
            Err(_) => return err_json("client poisoned"),
        };
        match guard.fetch_site_options() {
            Ok(v) => into_c(
                serde_json::json!({
                    "ok": true,
                    "types": v.get("types").cloned().unwrap_or_else(|| serde_json::json!({})),
                    "purposes": v.get("purposes").cloned().unwrap_or_else(|| serde_json::json!({})),
                })
                .to_string(),
            ),
            Err(e) => into_c(serde_json::json!({"ok": false, "error": e}).to_string()),
        }
    })
}

/// رفع سجل واحد (JSON السجل من التطبيق).
#[no_mangle]
pub extern "C" fn donor_site_upload(handle: i64, record_ptr: *const c_char) -> *mut c_char {
    let raw = read_c(record_ptr);
    let record: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => return err_json(&format!("سجل غير صالح: {e}")),
    };
    with_client(handle, |client, _cancel| {
        let mut guard = match client.lock() {
            Ok(g) => g,
            Err(_) => return err_json("client poisoned"),
        };
        let out = guard.upload(&record);
        into_c(
            serde_json::json!({
                "ok": out.ok,
                "code": out.code,
                "site_code": out.site_code,
                "reason": out.reason,
            })
            .to_string(),
        )
    })
}

fn rows_json(rows: &[SiteRow]) -> serde_json::Value {
    serde_json::json!(rows
        .iter()
        .map(|r| serde_json::json!({"id": r.id, "code": r.code, "names": r.names}))
        .collect::<Vec<_>>())
}

/// بحث بأكواد (JSON array) -> {"ok":bool,"rows":[{id,code,names}]}
#[no_mangle]
pub extern "C" fn donor_site_search(handle: i64, codes_ptr: *const c_char) -> *mut c_char {
    let raw = read_c(codes_ptr);
    let codes: Vec<String> = match serde_json::from_str::<Vec<serde_json::Value>>(&raw) {
        Ok(list) => list.iter().map(|v| json_str(Some(v))).collect(),
        Err(_) => raw
            .split('\n')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
    };
    with_client(handle, |client, _cancel| {
        let mut guard = match client.lock() {
            Ok(g) => g,
            Err(_) => return err_json("client poisoned"),
        };
        match guard.search_rows(&codes) {
            Ok(rows) => into_c(
                serde_json::json!({"ok": true, "rows": rows_json(&rows)}).to_string(),
            ),
            Err(e) => into_c(serde_json::json!({"ok": false, "error": e}).to_string()),
        }
    })
}

/// صفوف صفحة السجلات من الموقع (كود + أسماء) -> {"ok":bool,"rows":[{id,code,names}]}
///
/// قراءة بس، وبتنادي نفس `page_rows` اللي سطح المكتب بينادي عليها في `site_rows`.
/// زيادة على الواجهة فقط: مفيش أي منطق جديد هنا ولا تغيير في الكور.
#[no_mangle]
pub extern "C" fn donor_site_rows(handle: i64) -> *mut c_char {
    with_client(handle, |client, _cancel| {
        let mut guard = match client.lock() {
            Ok(g) => g,
            Err(_) => return err_json("client poisoned"),
        };
        guard.reset_cancel();
        match guard.page_rows() {
            Ok((rows, _token)) => into_c(
                serde_json::json!({"ok": true, "rows": rows_json(&rows)}).to_string(),
            ),
            Err(e) => into_c(serde_json::json!({"ok": false, "error": e}).to_string()),
        }
    })
}

/// حذف بأكواد (فاضي = كل اللي على الموقع)
/// -> {"ok","deleted","failed","stopped","missing","codes","rows","failed_rows"}
#[no_mangle]
pub extern "C" fn donor_site_delete(handle: i64, codes_ptr: *const c_char) -> *mut c_char {
    let raw = read_c(codes_ptr);
    let codes: Vec<String> = match serde_json::from_str::<Vec<serde_json::Value>>(&raw) {
        Ok(list) => list.iter().map(|v| json_str(Some(v))).collect(),
        Err(_) => raw
            .split('\n')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
    };
    with_client(handle, |client, _cancel| {
        let mut guard = match client.lock() {
            Ok(g) => g,
            Err(_) => return err_json("client poisoned"),
        };
        guard.reset_cancel();
        match guard.delete_by_codes(&codes) {
            Ok(out) => into_c(
                serde_json::json!({
                    "ok": true,
                    "deleted": out.deleted,
                    "failed": out.failed,
                    "stopped": out.stopped,
                    "missing": out.missing,
                    "codes": out.deleted_codes,
                    "rows": rows_json(&out.deleted_rows),
                    "failed_rows": rows_json(&out.failed_rows),
                })
                .to_string(),
            ),
            Err(e) => into_c(serde_json::json!({"ok": false, "error": e}).to_string()),
        }
    })
}

/// الكوكيز الحالية (نفس اللي البايثون بيبعتها) -> {"ok","cookies":[[name,value]]}
#[no_mangle]
pub extern "C" fn donor_site_cookies(handle: i64) -> *mut c_char {
    with_client(handle, |client, _cancel| {
        let guard = match client.lock() {
            Ok(g) => g,
            Err(_) => return err_json("client poisoned"),
        };
        let list: Vec<serde_json::Value> = guard
            .cookies()
            .into_iter()
            .map(|(k, v)| serde_json::json!([k, v]))
            .collect();
        into_c(
            serde_json::json!({"ok": true, "logged_in": guard.logged_in, "cookies": list})
                .to_string(),
        )
    })
}

/// إيقاف العملية الجارية (بيتنادى من ثريد تاني).
#[no_mangle]
pub extern "C" fn donor_site_cancel(handle: i64) -> *mut c_char {
    let guard = match SITE_HANDLES.lock() {
        Ok(g) => g,
        Err(_) => return err_json("registry poisoned"),
    };
    match guard.get(handle as usize).and_then(|e| e.as_ref()) {
        Some(entry) => {
            entry.cancel.store(true, Ordering::SeqCst);
            into_c(serde_json::json!({"ok": true}).to_string())
        }
        None => err_json("bad handle"),
    }
}

/// قفل العميل وتحريره.
#[no_mangle]
pub extern "C" fn donor_site_close(handle: i64) -> *mut c_char {
    let mut guard = match SITE_HANDLES.lock() {
        Ok(g) => g,
        Err(_) => return err_json("registry poisoned"),
    };
    let idx = handle as usize;
    if idx < guard.len() {
        guard[idx] = None;
        into_c(serde_json::json!({"ok": true}).to_string())
    } else {
        err_json("bad handle")
    }
}
