#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! طبقة Tauri: أوامر صغيرة بتتكلم مع donor_core. المنطق كله في الـ core.

use std::sync::Mutex;

mod browser;
mod listener;
mod pdf_assets;
mod site;

use donor_core::{codes, stamp, stamp_compact, status_of, totals, Store};
use serde_json::{json, Value};
use tauri::Manager;

struct AppState {
    store: Mutex<Store>,
    /// محتوى gender_by_name.json (نفس صيغة ملف الموبايل). بيتحدّث في الذاكرة
    /// وبيتكتب على القرص مع كل تغيير نوع من الكارت.
    gender_memory: Mutex<Value>,
    /// محتوى generated_gender_by_name.json (القوايم المولّدة) اللي بيتقرا من
    /// جانب الـexe. للقراءة بس، مش بيتكتب.
    generated_memory: Value,
}

/// المسار الأساسي لملف ذاكرة الأسماء: جوه مجلد بيانات التطبيق (جنب records.json)،
/// مش جانب الـexe — عشان يفضل بعد التحديث/إعادة التثبيت.
fn gender_memory_primary(app_dir: &std::path::Path) -> std::path::PathBuf {
    app_dir.join("gender_by_name.json")
}

/// ترتيب قراءة ذاكرة الأسماء: مجلد بيانات التطبيق الأول، وبعده الأماكن القديمة
/// جانب الـexe (وجانب مجلد data اللي جواه) للتوافق مع النسخ القديمة.
fn gender_memory_paths(app_dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = vec![gender_memory_primary(app_dir)];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join("gender_by_name.json"));
            out.push(dir.join("data").join("gender_by_name.json"));
        }
    }
    out
}

/// القوايم المولّدة (generated_gender_by_name.json): جنب الـexe الأول، وبعده
/// exe/data، وبعده مجلد بيانات التطبيق (لو حد حطها هناك). مش موجودة = مفيش
/// أسماء مدمجة، ومفيش أي كسر.
fn load_generated_memory(app_dir: &std::path::Path, resource_dir: Option<&std::path::Path>) -> Value {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("generated_gender_by_name.json"));
            candidates.push(dir.join("data").join("generated_gender_by_name.json"));
        }
    }
    // لينكس (deb / AppImage): الملف بيتحط مع موارد الحزمة مش جانب الـexe
    if let Some(dir) = resource_dir {
        candidates.push(dir.join("generated_gender_by_name.json"));
    }
    candidates.push(app_dir.join("generated_gender_by_name.json"));
    // وقت التطوير: الملف اللي في الريبو
    candidates.push(std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/generated_gender_by_name.json"
    )));
    for path in candidates {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(value) = serde_json::from_str::<Value>(&text) {
                if value.is_object() {
                    return value;
                }
            }
        }
    }
    json!({})
}

/// كتابة JSON بشكل آمن: ملف مؤقت في نفس المجلد ثم استبدال.
fn write_json_atomic(path: &std::path::Path, value: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text.as_bytes())
        .map_err(|e| format!("تعذر الكتابة في {}: {}", tmp.display(), e))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| format!("تعذر استبدال {}: {}", path.display(), e))
}

/// بيقرا الملف مرة واحدة عند التشغيل. لو مش موجود أو مش مقروء بيرجع {} وبنشتغل
/// بترجيح المحلل زي الأول.
fn load_gender_memory(app_dir: &std::path::Path) -> Value {
    let primary = gender_memory_primary(app_dir);
    let mut found: Option<Value> = None;
    let mut from_legacy = false;
    for path in gender_memory_paths(app_dir) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(value) = serde_json::from_str::<Value>(&text) {
                if value.is_object() {
                    if path != primary {
                        from_legacy = true;
                    }
                    found = Some(value);
                    break;
                }
            }
        }
    }
    let value = found.unwrap_or_else(|| json!({}));
    if from_legacy && !primary.exists() {
        let _ = write_json_atomic(&primary, &value);
    }
    value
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
    // سطور العرض بتتحسب هنا قبل الحفظ، فالتمييز (والمرافق بنوعه) بيوصل للكارت
    // وللطباعة على طول — من غير ما كل شاشة تفتكر تطلب التحديث لوحدها.
    donor_core::refresh_card_lines(&mut record);
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut records = store.load()?;
    let code = record
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if code.is_empty() {
        // نفس نظام التكويد المشترك مع الأندرويد (كود الوكيل-يومشهر-رقم).
        let options = store.load_options().unwrap_or_else(|_| json!({}));
        let taken: std::collections::HashSet<String> = records
            .iter()
            .filter_map(|r| r.get("code").and_then(|v| v.as_str()))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let new_code = codes::make_code(&store.codes(), &record, &taken, None, true, &options);
        if let Some(obj) = record.as_object_mut() {
            obj.insert("code".into(), Value::String(new_code));
            obj.entry("timestamp".to_string())
                .or_insert_with(|| Value::String(stamp()));
            obj.insert("status".into(), Value::String("معتمد".into()));
        }
        records.push(record);
    } else {
        let mut replaced = false;
        // المقارنة بالكود المنظّف ومن غير حساسية لحالة الأحرف — الكود نفسه بيتحفظ زي ما هو.
        let want = donor_core::site::norm_code(&code);
        for existing in records.iter_mut() {
            let same = existing
                .get("code")
                .and_then(|v| v.as_str())
                .map(|c| donor_core::site::norm_code(c) == want)
                .unwrap_or(false);
            if same {
                // القفل بيتحفظ: سجل مستورد بكوده يفضل مقفول حتى بعد التعديل
                let locked = existing.get("code_locked").cloned();
                *existing = record.clone();
                if let (Some(flag), Some(obj)) = (locked, existing.as_object_mut()) {
                    obj.insert("code_locked".into(), flag);
                }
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

/// تغيير كود سجل في المخزن: لما الموقع يولّد كود مختلف عن اللي عندنا وقت الرفع
/// من المتصفح، بنكتب كود الموقع مكان الكود المحلي في نفس السجل.
#[tauri::command]
fn replace_record_code(
    state: tauri::State<'_, AppState>,
    old_code: String,
    new_code: String,
) -> Result<Vec<Value>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut records = store.load()?;
    let old_code = old_code.trim().to_string();
    let new_code = new_code.trim().to_string();
    if new_code.is_empty() {
        return Err("الكود الجديد فاضي.".into());
    }
    // المقارنة بحالة أحرف موحّدة، والكود بيتحفظ بهيئته زي ما الموقع عرضه.
    let want = donor_core::site::norm_code(&new_code);
    let was = donor_core::site::norm_code(&old_code);
    let clash = records.iter().any(|r| {
        r.get("code")
            .and_then(|v| v.as_str())
            .map(|c| donor_core::site::norm_code(c) == want && donor_core::site::norm_code(c) != was)
            .unwrap_or(false)
    });
    if clash {
        return Err(format!("الكود {new_code} موجود في سجل آخر."));
    }
    let mut found = false;
    for rec in records.iter_mut() {
        let same = rec
            .get("code")
            .and_then(|v| v.as_str())
            .map(|c| donor_core::site::norm_code(c) == was)
            .unwrap_or(false);
        if same {
            if let Some(obj) = rec.as_object_mut() {
                obj.insert("code".into(), Value::String(new_code.clone()));
            }
            found = true;
            break;
        }
    }
    if !found {
        return Err(format!("لا يوجد سجل بالكود {old_code}."));
    }
    store.save(&records)?;
    // العداد المحلي بيتعلم بكود الموقع (رقمه ووكيله) عشان ميتولّدش تاني
    codes::commit_code_serial(&store.codes(), &new_code);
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

/// شيل السجل من الملف خالص (مش علامة محذوف) — للتراجع عن الاعتماد، عشان
/// مايفضلش صف «محذوف» في السجل بعد ما الرسالة ترجع للانتظار.
#[tauri::command]
fn purge_record(state: tauri::State<'_, AppState>, code: String) -> Result<Vec<Value>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut records = store.load()?;
    records.retain(|rec| {
        rec.get("code").and_then(|v| v.as_str()).map(|c| c != code).unwrap_or(true)
    });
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

/// طباعة: بيبني PDF بنفس صفحة أندرويد من الكريت بتاع pdf ويفتحه، ويرجّع مساره.
#[tauri::command]
fn print_pdf(
    state: tauri::State<'_, AppState>,
    site: tauri::State<'_, site::SiteState>,
    records: Vec<Value>,
) -> Result<String, String> {
    if site.cancelled() {
        return Err("توقف إنشاء ملف PDF.".into());
    }
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut list = if records.is_empty() { store.load()? } else { records };
    if list.is_empty() {
        return Err("لا توجد سجلات للطباعة.".into());
    }
    // الطباعة بتعيد حساب سطور العرض من بيانات السجل نفسها، فسجل قديم سطوره
    // المحفوظة ناقصة التمييز بيطبع صح برضه.
    for rec in list.iter_mut() {
        donor_core::refresh_card_lines(rec);
    }
    let out = donor_pdf::render_pdf(&list, &pdf_assets::fonts(), &pdf_assets::logos())?;
    let path = store.dir().join(format!("ذبائح_{}.pdf", stamp_compact()));
    std::fs::write(&path, &out.bytes).map_err(|e| format!("تعذر كتابة ملف الطباعة: {e}"))?;
    let path_text = path.to_string_lossy().to_string();
    open_path(&path_text);
    Ok(path_text)
}

/// يفتح الملف بالبرنامج الافتراضي: ويندوز بـ«start»، ولينكس بـxdg-open.
fn open_path(path: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

/// طابور الاعتماد (رسائل واتس اب اللي مستنية موافقة): بيتحفظ على القرص
/// عشان ما يضيعش مع قفل البرنامج أو كراش أو قطع كهربا.
#[tauri::command]
fn load_listen_feed(state: tauri::State<'_, AppState>) -> Result<Value, String> {
    let dir = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.dir().to_path_buf()
    };
    let path = dir.join("listen_feed.json");
    if !path.exists() {
        return Ok(json!([]));
    }
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("تعذر قراءة طابور الاعتماد: {e}"))?;
    // ملف تالف أو مش قائمة: بنرجّع طابور فاضي بدل ما نكسر فتح البرنامج،
    // والملف بيتشال عشان ما يفضلش يتحاول كل مرة.
    match serde_json::from_str::<Value>(&raw) {
        Ok(Value::Array(items)) => Ok(Value::Array(items)),
        _ => {
            let _ = std::fs::remove_file(&path);
            Ok(json!([]))
        }
    }
}

#[tauri::command]
fn save_listen_feed(state: tauri::State<'_, AppState>, feed: Vec<Value>) -> Result<(), String> {
    let dir = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.dir().to_path_buf()
    };
    let body = serde_json::to_string_pretty(&Value::Array(feed)).map_err(|e| e.to_string())?;
    // ملف مؤقت ثم استبدال: الكتابة المقطوعة ما بتضيّعش الطابور القديم.
    let path = dir.join("listen_feed.json");
    let tmp = dir.join("listen_feed.json.tmp");
    std::fs::write(&tmp, body).map_err(|e| format!("تعذر حفظ طابور الاعتماد: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("تعذر حفظ طابور الاعتماد: {e}"))?;
    Ok(())
}

/// يفتح مجلد البيانات في مستكشف الملفات (ويندوز) أو مدير الملفات (لينكس).
#[tauri::command]
fn open_data_dir(state: tauri::State<'_, AppState>) -> Result<Value, String> {
    let dir = state.store.lock().map_err(|e| e.to_string())?.dir().to_path_buf();
    if !dir.exists() {
        return Err("مجلد البيانات مش موجود.".to_string());
    }
    let path = dir.to_string_lossy().to_string();
    open_folder(&path);
    Ok(json!({ "path": path }))
}

/// يفتح مجلد في مدير الملفات: ويندوز بـ explorer، ولينكس بـ xdg-open.
fn open_folder(path: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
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
    let total = records.len();
    let (kept, path) = store.archive(&records)?;
    // عدد اللي اتنقل للأرشيف، عشان الواجهة تقوله للمستخدم
    let archived = total.saturating_sub(kept.len());
    Ok(json!({ "path": path, "records": kept, "archived": archived }))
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

/// أكواد الوكلاء الفعلية (كود الوكيل من إعدادات الوكيل، وإلا المدمج) — نفس
/// `codes::agent_code_for` اللي مولّد الأكواد بيستخدمها، عشان تاب القوائم يعرض
/// نفس الكود اللي هيطلع في السجل.
/// إعدادات الوكلاء المدمجة (كود/أرقام/تعاون) — نافذة إعدادات الوكيل بتفتح
/// على القيم دي لما المستخدم مايكونش حفظ قيم بنفسه.
#[tauri::command]
fn agent_defaults() -> Value {
    donor_core::agent_defaults()
}

#[tauri::command]
fn agent_codes(names: Vec<String>, options: Value) -> Vec<Value> {
    names
        .into_iter()
        .map(|name| {
            let code = codes::agent_code_for(&json!({ "category": name }), &options);
            json!({ "name": name, "code": code })
        })
        .collect()
}

/// حفظ صورة لوجو وكيل في مجلد بيانات التطبيق (agent_logos) ويرجّع مسارها،
/// عشان يتحفظ في agent_settings[الوكيل].logo_path زي الموبايل.
#[tauri::command]
fn save_agent_logo(
    state: tauri::State<'_, AppState>,
    name: String,
    filename: String,
    bytes: Vec<u8>,
) -> Result<String, String> {
    if bytes.is_empty() {
        return Err("الصورة فاضية.".into());
    }
    let dir = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.dir().join("agent_logos")
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("تعذر تجهيز مجلد اللوجوهات: {e}"))?;
    let ext = std::path::Path::new(&filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let safe: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path = dir.join(format!("{safe}_{stamp}.{ext}"));
    std::fs::write(&path, &bytes).map_err(|e| format!("تعذر كتابة الصورة: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

// ---------------------------------------------------------------- الموقع

/// دخول الموقع بحساب المستخدم (الحساب بيجي من الإعدادات، مش مكتوب في الكود).
#[tauri::command]
async fn site_login(
    site: tauri::State<'_, site::SiteState>,
    user: String,
    pass: String,
) -> Result<Value, String> {
    site.login(&user, &pass).await?;
    Ok(json!({ "ok": true }))
}

/// بداية دفعة رفع: محاولة دخول واحدة جديدة مسموحة (بدل ما نكررها لكل سجل).
#[tauri::command]
async fn site_begin_batch(site: tauri::State<'_, site::SiteState>) -> Result<Value, String> {
    site.begin_batch()?;
    Ok(json!({ "ok": true }))
}

/// يفتح متصفح ظاهر مرة واحدة عشان المستخدم يعدّي تحقق الموقع بإيده،
/// وبعدها بينقل كوكيز الجلسة لبروفايل الـAPI (site_session.json)
/// فالرفع بالـAPI يبقى شغال من غير متصفح.
#[tauri::command]
async fn site_verify_browser(
    site: tauri::State<'_, site::SiteState>,
    br: tauri::State<'_, std::sync::Arc<browser::BrowserState>>,
    user: String,
    pass: String,
) -> Result<Value, String> {
    let arc = br.inner().clone();
    let (u, p) = (user.clone(), pass.clone());
    let cookies = tauri::async_runtime::spawn_blocking(move || {
        arc.verify_and_collect(&u, &p, 240)
    })
    .await
    .map_err(|e| e.to_string())??;
    let count = site.adopt_cookies(&user, &pass, cookies).await?;
    Ok(json!({ "ok": true, "cookies": count }))
}

/// حالة الاتصال بالموقع من الجلسة المحفوظة (من غير ما يطلب دخول تاني).
#[tauri::command]
async fn site_session(site: tauri::State<'_, site::SiteState>) -> Result<Value, String> {
    // الجلسة المحفوظة لو صالحة → متصل. ولو مش صالحة بس فيه بيانات حساب محفوظة،
    // الشاشة برضه بتعرض «متصل»: الرفع بيدخل لوحده بالبيانات دي، والفورم بيرجع
    // بس لما مفيش بيانات خالص أو الدخول فشل.
    // «تسجيل الخروج» بيعلّم site_signed_out: البيانات بتفضل محفوظة (الخانات مليانة)،
    // بس الحالة تفضل «مش داخل» لحد ما يسجّل دخول بنفسه — حتى بعد قفل البرنامج وفتحه.
    let signed_out = site.is_signed_out();
    let session = if signed_out { false } else { site.restore().await.unwrap_or(false) };
    let has_creds = site.has_credentials();
    Ok(json!({
        "connected": !signed_out && (session || has_creds),
        "session": session,
        "has_credentials": has_creds,
        "signed_out": signed_out,
    }))
}

/// إلغاء الاتصال بالموقع ومسح الجلسة المحفوظة.
#[tauri::command]
fn site_logout(site: tauri::State<'_, site::SiteState>) -> Result<Value, String> {
    site.logout()?;
    Ok(json!({ "ok": true }))
}

/// خيارات صفحة الإنشاء (فئات، أغراض، أنواع) — للمراجعة قبل الرفع.
#[tauri::command]
async fn site_options(site: tauri::State<'_, site::SiteState>) -> Result<Value, String> {
    site.load_create_page().await
}

/// مجلد الـexe نفسه (نفس المكان اللي duplicate_names.txt بيقعد فيه).
fn exe_dir() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
}

/// ترحيل لمرة واحدة عند التشغيل: لو فيه duplicate_names.txt في مجلد بيانات
/// التطبيق ومفيش نسخة جانبه، بننسخه جانب الـexe عشان السطور القديمة تفضل معاه.
/// النسخة القديمة بتفضل مكانها (نسخ مش نقل).
fn migrate_duplicate_log(app_dir: &std::path::Path) {
    let Some(dir) = exe_dir() else { return };
    let old = app_dir.join("duplicate_names.txt");
    let new = dir.join("duplicate_names.txt");
    if old.is_file() && !new.exists() {
        let _ = std::fs::copy(&old, &new);
    }
}

/// سطر لكل اسم مكرر. الملف بيبقى جانب الـexe دايمًا (زي duplicate_names.txt في
/// السكريبت القديم)، ومفيش رجوع صامت: لو مجلد الـexe مش قابل للكتابة بنكتب في
/// مجلد بيانات التطبيق وبنرجّع المسار الحقيقي، والواجهة بتوري المسار ده.
/// بيرجع المسار اللي اتكتب فيه فعلًا.
fn write_duplicate_log(
    state: &tauri::State<'_, AppState>,
    names: &str,
    date: &str,
    record: &Value,
) -> Option<std::path::PathBuf> {
    use std::io::Write;
    let app_dir = match state.store.lock() {
        Ok(store) => store.dir().to_path_buf(),
        Err(_) => return None,
    };
    let code = record
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let line = format!("الأسماء: {} | التاريخ: {} | السجل: {}\n", names, date, code);
    // جانب الـexe الأول، وبعده مجلد بيانات التطبيق لو المجلد محمي/مش قابل للكتابة.
    let mut targets: Vec<std::path::PathBuf> = Vec::new();
    if let Some(dir) = exe_dir() {
        targets.push(dir.join("duplicate_names.txt"));
    }
    targets.push(app_dir.join("duplicate_names.txt"));
    for path in targets {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            if f.write_all(line.as_bytes()).is_ok() {
                return Some(path);
            }
        }
    }
    None
}

/// رفع سجل واحد. بيرجّع الكود لما ينجح، والسبب لما يفشل.
/// engine = "browser" بيمشي بمحرك المتصفح (CDP)، وغير كده الـAPI العادي.
#[tauri::command]
async fn site_upload_one(
    site: tauri::State<'_, site::SiteState>,
    br: tauri::State<'_, std::sync::Arc<browser::BrowserState>>,
    state: tauri::State<'_, AppState>,
    record: Value,
    user: String,
    pass: String,
    engine: Option<String>,
    headless: Option<bool>,
    first: Option<bool>,
    last: Option<bool>,
) -> Result<Value, String> {
    if engine.as_deref() == Some("browser") {
        let arc = br.inner().clone();
        let rec = record.clone();
        let on_behalf = site::on_behalf_text(&record);
        let headless = headless.unwrap_or(true);
        let first = first.unwrap_or(false);
        let last = last.unwrap_or(false);
        let out = tauri::async_runtime::spawn_blocking(move || {
            arc.ensure(headless, &user, &pass)?;
            arc.upload(&rec, &on_behalf, first, last)
        })
        .await
        .map_err(|e| e.to_string())?;
        return match out {
            Ok(v) => {
                let ok = v.get("ok").and_then(|b| b.as_bool()).unwrap_or(false);
                // زي البايثون: كل اسم مكرر بيتسجل في duplicate_names.txt
                let mut dup_log = Value::Null;
                let dup = v.get("duplicate_accepted").and_then(|b| b.as_bool()).unwrap_or(false);
                if ok && dup {
                    let date = v
                        .get("duplicate_date")
                        .and_then(|d| d.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let names = v
                        .get("duplicate_names")
                        .and_then(|d| d.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    dup_log = write_duplicate_log(&state, &names, &date, &record)
                        .map(|p| json!(p.to_string_lossy()))
                        .unwrap_or(Value::Null);
                }
                let site_code = v.get("site_code").cloned().unwrap_or(Value::Null);
                let has_site_code = site_code
                    .as_str()
                    .map(|s| !s.trim().is_empty())
                    .unwrap_or(false);
                let code = if ok && has_site_code {
                    site_code.clone()
                } else {
                    record.get("code").cloned().unwrap_or(Value::Null)
                };
                Ok(json!({ "ok": ok, "code": code,
                    "site_code": if ok && has_site_code { site_code } else { Value::Null },
                    "duplicate_log": dup_log,
                    "stopped_after_submit": v.get("stopped_after_submit").and_then(|b| b.as_bool()).unwrap_or(false),
                    "reason": if ok { Value::Null } else { v.get("message").cloned().unwrap_or(json!("رفض الموقع السجل.")) },
                    "detail": v }))
            }
            Err(e) => {
                // مفيش تسجيل دخول: الواجهة بتوقف الرفع كله وتوري خانات الدخول
                let needs_login = e.starts_with("NEEDS_LOGIN:");
                // الموقع رافض الشبكة (403/429): الواجهة بتوقف الدفعة كلها
                let blocked = e.starts_with(donor_core::site::NET_BLOCKED);
                let reason = if needs_login {
                    e["NEEDS_LOGIN:".len()..].trim().to_string()
                } else if blocked {
                    e[donor_core::site::NET_BLOCKED.len()..].trim().to_string()
                } else {
                    e
                };
                Ok(json!({ "ok": false, "reason": reason, "needs_login": needs_login, "blocked": blocked }))
            }
        };
    }
    if site.cancelled() {
        return Ok(json!({ "ok": false, "reason": "توقف." }));
    }
    match site.upload_one(&record, &user, &pass).await {
        Ok(code) => Ok(json!({ "ok": true, "code": code })),
        Err(e) => Ok(site_error_json(e)),
    }
}

/// خطأ الموقع في شكل الواجهة: `blocked` لما الموقع يرفض الاتصال من الشبكة (403/429)،
/// و`unconfirmed` لما الرد 200 بس التحقق مش قادر يأكد ظهور السجل.
fn site_error_json(e: String) -> Value {
    if let Some(rest) = e.strip_prefix(donor_core::site::NET_BLOCKED) {
        return json!({ "ok": false, "reason": rest.trim(), "blocked": true });
    }
    if let Some(rest) = e.strip_prefix(donor_core::site::UNCONFIRMED) {
        return json!({ "ok": false, "unconfirmed": true, "reason": rest.trim() });
    }
    json!({ "ok": false, "reason": e })
}

/// حذف السجلات المختارة من الموقع بس: بنقارن كود كل صف على الموقع بالكود
/// اللي في التطبيق، وبنحذف المطابق (زي ما السكريبت القديم بيعمل).
#[tauri::command]
async fn site_delete_codes(
    site: tauri::State<'_, site::SiteState>,
    br: tauri::State<'_, std::sync::Arc<browser::BrowserState>>,
    user: Option<String>,
    pass: Option<String>,
    engine: Option<String>,
    headless: Option<bool>,
    codes: Vec<String>,
) -> Result<Value, String> {
    site.reset_cancel();
    br.reset_cancel();
    if engine.as_deref() == Some("browser") {
        let arc = br.inner().clone();
        let user = user.unwrap_or_default();
        let pass = pass.unwrap_or_default();
        let headless = headless.unwrap_or(true);
        let out = tauri::async_runtime::spawn_blocking(move || {
            arc.ensure(headless, &user, &pass)?;
            arc.delete_codes(&codes)
        })
        .await
        .map_err(|e| e.to_string())?;
        let v = out?;
        let n = v.get("deleted").and_then(|x| x.as_u64()).unwrap_or(0);
        // نفس حقول مسار الـAPI: أسباب الفشل والأكواد اللي مش موجودة ولسه مااتحذفتش
        return Ok(json!({ "deleted": n,
            "stopped": v.get("stopped").cloned().unwrap_or(json!(false)),
            "failed": v.get("failed").cloned().unwrap_or(json!(0)),
            "missing": v.get("missing").cloned().unwrap_or(json!(0)),
            "pending": v.get("pending").cloned().unwrap_or(json!(0)),
            "rows": v.get("rows").cloned().unwrap_or(json!([])),
            "failed_rows": v.get("failed_rows").cloned().unwrap_or(json!([])),
            "errors": v.get("errors").cloned().unwrap_or(json!([])),
            "missing_codes": v.get("missing_codes").cloned().unwrap_or(json!([])),
            "pending_codes": v.get("pending_codes").cloned().unwrap_or(json!([])) }));
    }
    site.delete_codes(&codes).await
}

/// قائمة سجلات الموقع (كود + أسماء) — قراءة بس. بتتستخدم قبل «حذف الكل»
/// عشان الحذف يمشي سجل سجل وسطر لكل سجل يطلع في وقته.
#[tauri::command]
async fn site_rows(
    site: tauri::State<'_, site::SiteState>,
    br: tauri::State<'_, std::sync::Arc<browser::BrowserState>>,
    user: Option<String>,
    pass: Option<String>,
    engine: Option<String>,
    headless: Option<bool>,
) -> Result<Value, String> {
    site.reset_cancel();
    br.reset_cancel();
    if engine.as_deref() == Some("browser") {
        let arc = br.inner().clone();
        let user = user.unwrap_or_default();
        let pass = pass.unwrap_or_default();
        let headless = headless.unwrap_or(true);
        return tauri::async_runtime::spawn_blocking(move || {
            arc.ensure(headless, &user, &pass)?;
            arc.rows()
        })
        .await
        .map_err(|e| e.to_string())?;
    }
    site.list_rows().await
}

/// إيقاف: بيوقف الرفع والحذف في المسارين (API والمتصفح) بين السجلات.
#[tauri::command]
fn site_cancel(
    site: tauri::State<'_, site::SiteState>,
    br: tauri::State<'_, std::sync::Arc<browser::BrowserState>>,
    cancel: Option<bool>,
) -> Result<Value, String> {
    if cancel == Some(false) {
        site.reset_cancel();
        br.reset_cancel();
    } else {
        site.cancel();
        br.cancel();
    }
    Ok(json!({ "cancelled": cancel != Some(false) }))
}

/// إغلاق المتصفح اللي شغّله البرنامج (بيتنادى عند الإيقاف وعند الخروج).
/// أمر غير متزامن: القفل بيتاخد جوّه السجل الشغال، فلو استنيناه على الـ main
/// thread الواجهة بتتجمد لحد ما السجل يخلص. بنستناه على thread منفصل.
#[tauri::command]
async fn site_browser_stop(br: tauri::State<'_, std::sync::Arc<browser::BrowserState>>) -> Result<Value, String> {
    let arc = br.inner().clone();
    let _ = tauri::async_runtime::spawn_blocking(move || arc.stop()).await;
    Ok(json!({ "stopped": true }))
}

/// تحميل PDF: بنفتح صفحة السجلات في المتصفح الافتراضي، والطباعة من نظام
/// التشغيل هي اللي بتطلع الـ PDF. مفيش مسار تاني.
#[tauri::command]
fn site_open_today_preview() -> Result<String, String> {
    let url = format!("{}/sacrifices", site::SITE);
    open_path(&url);
    Ok(url)
}

/// تحميل ملف الطباعة من الموقع نفسه (نفس اللي زر «تحميل PDF» في السكريبت
/// القديم بيعمله): بنجيب صفحة المعاينة بكل الذبائح اللي في الصفحة، ونحفظ اللي
/// الموقع رجّعه (PDF أو HTML) في مجلد البيانات.
#[tauri::command]
async fn site_print_download(
    site: tauri::State<'_, site::SiteState>,
    br: tauri::State<'_, std::sync::Arc<browser::BrowserState>>,
    state: tauri::State<'_, AppState>,
    user: String,
    pass: String,
    headless: Option<bool>,
    codes: Option<Vec<String>>,
) -> Result<Value, String> {
    // صفحة المعاينة بتتطبع من المتصفح نفسه (Page.printToPDF) وبنحفظ PDF
    // حقيقي — مش بنحفظ نص الصفحة في ملف. `codes` = المدى المختار في تاب
    // الرفع، وفاضي = كل اليوم زي الأول.
    let codes = codes.unwrap_or_default();
    let arc = br.inner().clone();
    let arc2 = arc.clone();
    // نافذة ظاهرة زي برنامج البايثون: بيشوف المعاينة بعينه قبل الحفظ
    let _ = headless;
    // المتصفح بيفتح صفحة السجلات، بيعلّم صفوف المدى المختار (أو «تحديد الكل»
    // لذبائح اليوم لو مفيش مدى)، وبعدها بيفتح معاينة الطباعة ويطبعها PDF.
    let (url, count) = tauri::async_runtime::spawn_blocking(move || {
        arc.ensure(false, &user, &pass)?;
        arc.open_preview(&codes)
    })
    .await
    .map_err(|e| e.to_string())??;
    let bytes = tauri::async_runtime::spawn_blocking(move || arc2.print_current_pdf())
        .await
        .map_err(|e| e.to_string())??;
    let dir = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.dir().to_path_buf()
    };
    let path = dir.join(format!("ذبائح_{}.pdf", stamp_compact()));
    std::fs::write(&path, &bytes).map_err(|e| format!("تعذر حفظ ملف الطباعة: {e}"))?;
    let path_text = path.to_string_lossy().to_string();
    // زي زر «إنشاء PDF» بالظبط: بعد الحفظ بنفتح الملف في المتصفح/البرنامج الافتراضي
    open_path(&path_text);
    Ok(json!({
        "path": path_text,
        "count": count,
        "pdf": true,
        "preview_url": url,
    }))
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
    let memory = {
        let learned = state
            .gender_memory
            .lock()
            .map_err(|e| e.to_string())?
            .clone();
        donor_core::merge_memory(&learned, &state.generated_memory)
    };
    Ok(donor_core::parse_whatsapp_with_options_mem(
        &text, &options, &memory,
    ))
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
    let memory = {
        let learned = state
            .gender_memory
            .lock()
            .map_err(|e| e.to_string())?
            .clone();
        donor_core::merge_memory(&learned, &state.generated_memory)
    };
    Ok(donor_core::parse_whatsapp_report_with(&text, &options, &memory))
}

/// كتابة ذاكرة الأسماء في مجلد بيانات التطبيق (ملف مؤقت ثم استبدال، عشان لو
/// التطبيق اتقفل في النص الملف مايبقاش ناقص).
fn save_gender_memory(app_dir: &std::path::Path, value: &Value) -> Result<std::path::PathBuf, String> {
    let path = gender_memory_primary(app_dir);
    // نفس صيغة generated_gender_by_name.json: كل قايمة في سطر واحد
    let text = donor_core::dump_memory(value);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text.as_bytes())
        .map_err(|e| format!("تعذر الكتابة في {}: {}", tmp.display(), e))?;
    std::fs::rename(&tmp, &path)
        .map_err(|e| format!("تعذر استبدال {}: {}", path.display(), e))?;
    Ok(path)
}

/// حفظ نوع المتبرع في ذاكرة الأسماء: الاسم بيتنقل لقائمة males أو females
/// ويتشال من التانية، وبيرجع مفتاح الاسم عشان الواجهة تحدّث باقي الكروت.
/// لو الكتابة فشلت بترجع رسالة خطأ، لكن الذاكرة نفسها بتفضل متحدّثة.
#[tauri::command]
fn remember_gender(
    state: tauri::State<'_, AppState>,
    name: String,
    gender: String,
) -> Result<Value, String> {
    let mut mem = state.gender_memory.lock().map_err(|e| e.to_string())?;
    let key = donor_core::remember_name(&mut mem, &name, &gender);
    if key.is_empty() {
        return Err("الاسم فارغ".to_string());
    }
    let snapshot = mem.clone();
    drop(mem);
    let app_dir = state
        .store
        .lock()
        .map_err(|e| e.to_string())?
        .dir()
        .to_path_buf();
    match save_gender_memory(&app_dir, &snapshot) {
        Ok(path) => Ok(json!({ "key": key, "path": path.to_string_lossy() })),
        Err(err) => Err(err),
    }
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
                    // «معتمد» = مش مرفوع: نشيل علامة الرفع القديمة لو موجودة
                    obj.remove("uploaded");
                }
            }
        }
    }
    store.save(&records)?;
    Ok(records)
}

/// إعادة حساب سطور العرض بعد أي تغيير في السجل (زي اختيار النوع من الكارت).
#[tauri::command]
fn refresh_record_lines(mut record: Value) -> Value {
    donor_core::refresh_card_lines(&mut record);
    record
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

    let title1 = text("title");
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
            let title2 = donor.get("profession").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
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
            // ترحيل لمرة واحدة: duplicate_names.txt اللي في مجلد البيانات بيتنسخ جانب الـexe
            migrate_duplicate_log(&dir);
            app.manage(AppState {
                store: Mutex::new(Store::new(dir.clone())),
                gender_memory: Mutex::new(load_gender_memory(&dir)),
                generated_memory: load_generated_memory(&dir, app.path().resource_dir().ok().as_deref()),
            });
            app.manage(listener::Listener::new());
            app.manage(site::SiteState::new(dir.clone()));
            app.manage(std::sync::Arc::new(browser::BrowserState::new(dir)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_records,
            app_info,
            save_record,
            delete_record,
            purge_record,
            restore_record,
            export_records,
            print_pdf,
            import_records,
            archive_records,
            load_options,
            save_options,
            agent_codes,
            agent_defaults,
            save_agent_logo,
            parse_txt_text, parse_whatsapp_text, parse_whatsapp_report, remember_gender,
            set_status,
            replace_record_code,
            record_card,
            refresh_record_lines,
            site_login,
            site_begin_batch,
            site_verify_browser,
            open_data_dir,
            load_listen_feed,
            save_listen_feed,
            site_session,
            site_logout,
            site_options,
            site_upload_one,
            site_delete_codes,
            site_rows,
            site_browser_stop,
            site_cancel,
            site_open_today_preview,
            site_print_download,
            listener::listen_connect,
            listener::listen_set_group,
            listener::listen_pause,
            listener::listen_quit,
            listener::listen_groups,
            listener::listen_pair,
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
            handle.state::<std::sync::Arc<browser::BrowserState>>().stop();
        }
    });
}
