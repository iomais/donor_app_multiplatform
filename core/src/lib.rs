//! قلب التطبيق: السجلات والتخزين والتصدير/الاستيراد والأرشفة.
//! مستقل تمامًا عن الواجهة، عشان يفضل قابل للاختبار وللتوسعة.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub mod card;
pub mod codes;
pub mod lists;
pub mod parse;
pub mod site;
pub mod tables;
pub mod titles;

use serde_json::{json, Value};

pub const STATUS_APPROVED: &str = "معتمد";
pub const STATUS_REVIEW: &str = "مراجعة";
pub const STATUS_UPLOADED: &str = "مرفوع";
pub const STATUS_DELETED: &str = "محذوف";

/// مخزن السجلات: مجلد بيانات واحد فيه records.json و archive.json و options.json.
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        let _ = fs::create_dir_all(&dir);
        Store { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn records_path(&self) -> PathBuf {
        self.dir.join("records.json")
    }

    pub fn archive_path(&self) -> PathBuf {
        self.dir.join("archive.json")
    }

    /// ملف الخيارات: نفس الاسم اللي الأندرويد بيكتب فيه (`lists.json`)، عشان
    /// إعدادات الوكلاء اللي اتعملت على الموبايل تبان على الكمبيوتر والعكس.
    /// (الكمبيوتر كان بيكتب في `options.json` لوحده، فالإعدادات اللي في
    /// lists.json ماكانتش بتظهر خالص.)
    pub fn options_path(&self) -> PathBuf {
        self.dir.join("lists.json")
    }

    /// اسم الملف القديم اللي الكمبيوتر كان بيكتب فيه — بيتنقل مرة واحدة.
    pub fn legacy_options_path(&self) -> PathBuf {
        self.dir.join("options.json")
    }

    /// نظام التكويد المشترك (نفس ملف العدادات اللي الأندرويد بيقراه).
    pub fn codes(&self) -> codes::Codes {
        codes::Codes::new(&self.dir)
    }

    /// إعدادات التكويد (agent_settings / code_rules) من ملف الخيارات (lists.json).
    fn code_options(&self) -> Value {
        self.load_options().unwrap_or_else(|_| json!({}))
    }

    /// قراءة السجلات. بيقبل شكلين: قائمة مباشرة أو {"records": [...]} زي ملفات الموبايل.
    pub fn load(&self) -> Result<Vec<Value>, String> {
        let path = self.records_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(&path).map_err(|e| format!("تعذر قراءة ملف السجلات: {e}"))?;
        if raw.trim().is_empty() {
            return Ok(Vec::new());
        }
        let mut records = parse_records(&raw)?;
        // نفس الأندرويد: توحيد الأكواد عند التحميل (فاضي/مكرر/قديم/وكيل غلط).
        if codes::sync_record_codes(&self.codes(), &mut records, &self.code_options()) {
            let _ = self.save(&records);
        }
        // سطور العرض بتتحسب في الكور بس: أي سجل قديم محفوظ من غيرها بتتحسب له هنا،
        // فالواجهات (الكارت، الإضافة، الطباعة) بتلاقيها دايمًا جاهزة.
        for rec in records.iter_mut() {
            // الشكل الموحّد (title / profession / body_text) — في الذاكرة بس،
            // الملف على القرص ما بيتغيّرش غير لما يتعمل حفظ.
            migrate_record(rec);
            ensure_card_lines(rec);
        }
        Ok(records)
    }

    /// كتابة آمنة: ملف مؤقت ثم استبدال، عشان مايتلفش السجل لو حصل قطع.
    pub fn save(&self, records: &[Value]) -> Result<(), String> {
        let path = self.records_path();
        let tmp = self.dir.join("records.json.tmp");
        let mut synced = records.to_vec();
        codes::sync_record_codes(&self.codes(), &mut synced, &self.code_options());
        // أي تعديل على سجل بيعيد حساب سطور العرض، عشان ما تفضلش قديمة بعد الحفظ.
        for rec in synced.iter_mut() {
            migrate_record(rec);
            refresh_card_lines(rec);
        }
        let body = serde_json::to_string_pretty(&Value::Array(synced))
            .map_err(|e| format!("تعذر تحويل السجلات: {e}"))?;
        fs::write(&tmp, body).map_err(|e| format!("تعذر الكتابة على القرص: {e}"))?;
        fs::rename(&tmp, &path).map_err(|e| format!("تعذر حفظ ملف السجلات: {e}"))?;
        Ok(())
    }

    /// تصدير كل السجلات لملف JSON منفصل ويرجع مساره.
    pub fn export(&self, records: &[Value]) -> Result<String, String> {
        let name = format!("سجلات_{}.json", stamp_compact());
        let path = self.dir.join(name);
        let body = serde_json::to_string_pretty(&Value::Array(records.to_vec()))
            .map_err(|e| e.to_string())?;
        fs::write(&path, body).map_err(|e| format!("تعذر التصدير: {e}"))?;
        Ok(path.to_string_lossy().to_string())
    }

    /// استيراد: كود كل سجل في الملف بيتحفظ زي ما هو (وبيتقفل عشان ميتغيّرش)،
    /// وأي سجل من غير كود بياخد كود من نظام التكويد المشترك.
    pub fn import(&self, text: &str) -> Result<(Vec<Value>, usize), String> {
        let mut incoming = parse_records(text)?;
        let mut records = self.load()?;
        codes::assign_import_codes(&self.codes(), &records, &mut incoming, &self.code_options());
        let mut added = 0usize;
        for rec in incoming {
            let code = rec
                .get("code")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let exists = !code.is_empty()
                && records.iter().any(|r| {
                    r.get("code").and_then(|v| v.as_str()).map(|c| c == code).unwrap_or(false)
                });
            if !exists {
                records.push(rec);
                added += 1;
            }
        }
        self.save(&records)?;
        Ok((records, added))
    }

    /// أرشفة: بينقل **كل** السجلات لملف archive.json — بما فيها المحذوفة —
    /// وبيرجع اللي فضل في ملف السجلات (فاضي) ومسار ملف الأرشيف.
    pub fn archive(&self, records: &[Value]) -> Result<(Vec<Value>, String), String> {
        let mut archived = load_list(&self.archive_path())?;
        archived.extend(records.iter().cloned());
        let body = serde_json::to_string_pretty(&Value::Array(archived)).map_err(|e| e.to_string())?;
        write_atomic(&self.archive_path(), &body).map_err(|e| format!("تعذر الأرشفة: {e}"))?;
        let kept: Vec<Value> = Vec::new();
        self.save(&kept)?;
        Ok((kept, self.archive_path().to_string_lossy().to_string()))
    }

    /// خيارات الواجهة (أنواع، أغراض، وكلاء، متعاونين). بتتولد بقيم افتراضية أول مرة.
    /// نقل options.json القديم على lists.json مرة واحدة: لو lists.json مش موجود
    /// بيتنسخ، ولو الاتنين موجودين بيتضم اللي في القديم من غير ما يمسح حاجة في
    /// الجديد (ملف الموبايل هو الأصل)، وبعد كده القديم بيتغيّر اسمه عشان ما يتكررش.
    fn migrate_options_file(&self) {
        let new_path = self.options_path();
        let old_path = self.legacy_options_path();
        if !old_path.exists() {
            return;
        }
        let old = fs::read_to_string(&old_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok());
        let Some(old) = old else {
            let _ = fs::rename(&old_path, self.dir.join("options.json.broken"));
            return;
        };
        if !new_path.exists() {
            let _ = fs::copy(&old_path, &new_path);
            let _ = fs::rename(&old_path, self.dir.join("options.json.migrated"));
            return;
        }
        // الاتنين موجودين: بنضم الناقص بس (مفاتيح من برّه، ووكلاء من جوه)
        if let Ok(raw) = fs::read_to_string(&new_path) {
            if let Ok(mut new) = serde_json::from_str::<Value>(&raw) {
                if let (Some(src), Some(dst)) = (old.as_object(), new.as_object_mut()) {
                    for (k, v) in src.iter() {
                        if k == "agent_settings" {
                            continue;
                        }
                        if dst.get(k).map(|x| x.is_null()).unwrap_or(true) {
                            dst.insert(k.clone(), v.clone());
                        }
                    }
                    if let (Some(src_agents), Some(dst_agents)) = (
                        old.get("agent_settings").and_then(|v| v.as_object()),
                        new.get_mut("agent_settings").and_then(|v| v.as_object_mut()),
                    ) {
                        for (name, body) in src_agents.iter() {
                            if !dst_agents.contains_key(name) {
                                dst_agents.insert(name.clone(), body.clone());
                            }
                        }
                    } else if old.get("agent_settings").is_some()
                        && new.get("agent_settings").is_none()
                    {
                        let agents = old.get("agent_settings").cloned();
                        new.as_object_mut()
                            .map(|o| o.insert("agent_settings".to_string(), agents.unwrap()));
                    }
                }
                if let Ok(body) = serde_json::to_string_pretty(&new) {
                    let _ = fs::write(&new_path, body);
                }
            }
        }
        let _ = fs::rename(&old_path, self.dir.join("options.json.migrated"));
    }

    pub fn load_options(&self) -> Result<Value, String> {
        self.migrate_options_file();
        let path = self.options_path();
        if path.exists() {
            let raw = fs::read_to_string(&path).map_err(|e| format!("تعذر قراءة الخيارات: {e}"))?;
            match serde_json::from_str::<Value>(&raw) {
                Ok(v) => return Ok(merge_defaults(v)),
                // الملف تالف: بنحتفظ بنسخة منه (.corrupt) قبل ما نكتب الافتراضي
                // مكانه، عشان الوكلاء والقوائم اللي جواه ما يضيعوش بلا رجعة.
                Err(_) => {
                    let _ = backup_corrupt(&path);
                }
            }
        }
        let defaults = default_options();
        let body = serde_json::to_string_pretty(&defaults).map_err(|e| e.to_string())?;
        let _ = fs::write(&path, body);
        Ok(defaults)
    }

    pub fn save_options(&self, options: &Value) -> Result<(), String> {
        let body = serde_json::to_string_pretty(options).map_err(|e| e.to_string())?;
        // كتابة آمنة: الملف القديم ما يتلمسش لو الكتابة اتقطعت في النص.
        write_atomic(&self.options_path(), &body).map_err(|e| format!("تعذر حفظ الخيارات: {e}"))?;
        Ok(())
    }
}

/// كتابة آمنة لأي ملف: ملف مؤقت جنبه ثم استبدال — الكتابة المقطوعة ما بتلمسش
/// الملف الأصلي خالص (نفس أسلوب حفظ السجلات).
fn write_atomic(path: &Path, body: &str) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, body).map_err(|e| format!("تعذر الكتابة على القرص: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("تعذر حفظ الملف: {e}"))?;
    Ok(())
}

/// نسخة من ملف تالف جانب الملف الأصلي قبل ما نكتب مكانه (`x.json.corrupt`)،
/// ولو فيه نسخة قديمة بنفس الاسم بناخد اسم بالتاريخ عشان ما نضيّعش القديمة.
fn backup_corrupt(path: &Path) -> Option<PathBuf> {
    let base = format!("{}.corrupt", path.to_string_lossy());
    let mut target = PathBuf::from(&base);
    if target.exists() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        target = PathBuf::from(format!("{base}-{stamp}"));
    }
    fs::copy(path, &target).ok()?;
    Some(target)
}

pub fn parse_records(text: &str) -> Result<Vec<Value>, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("الملف ليس JSON صالحًا: {e}"))?;
    match value {
        Value::Array(items) => Ok(items),
        Value::Object(map) => match map.get("records") {
            Some(Value::Array(items)) => Ok(items.clone()),
            _ => Err("الملف لا يحتوي قائمة سجلات".to_string()),
        },
        _ => Err("الملف لا يحتوي قائمة سجلات".to_string()),
    }
}

fn load_list(path: &Path) -> Result<Vec<Value>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path).map_err(|e| format!("تعذر القراءة: {e}"))?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    parse_records(&raw)
}

/// حالة السجل زي الموبايل: محذوف > مرفوع > مراجعة > معتمد.
pub fn status_of(rec: &Value) -> String {
    if flag(rec, "deleted") {
        return STATUS_DELETED.to_string();
    }
    if flag(rec, "uploaded") {
        return STATUS_UPLOADED.to_string();
    }
    let raw = rec.get("status").and_then(|v| v.as_str()).unwrap_or("").trim();
    if raw.is_empty() {
        STATUS_APPROVED.to_string()
    } else {
        raw.to_string()
    }
}

fn flag(rec: &Value, key: &str) -> bool {
    rec.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

pub fn quantity_of(value: Option<&Value>) -> i64 {
    let n = match value {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    };
    // العدد أقله 1: مفيش صفر ومفيش فراغ.
    if n < 1 {
        1
    } else {
        n
    }
}

/// نص خانة العدد اللي بيتبعت للموقع: مفيش صفر ومفيش None ومفيش فراغ — الأقل 1.
pub fn count_text(value: Option<&Value>) -> String {
    let raw = match value {
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    let digits: String = raw
        .chars()
        .map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from_u32(c as u32 - 0x0660 + '0' as u32).unwrap_or(c),
            '\u{06F0}'..='\u{06F9}' => char::from_u32(c as u32 - 0x06F0 + '0' as u32).unwrap_or(c),
            _ => c,
        })
        .collect();
    let head: String = digits
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    match head.parse::<i64>() {
        Ok(n) if n >= 1 => n.to_string(),
        _ => "1".to_string(),
    }
}

/// كود جديد: أكبر كود رقمي + 1، ولو مفيش يبدأ من 1001.
/// قديم: أرقام متسلسلة بسيطة. التكويد بقى في `codes` (المشترك مع الأندرويد)،
/// والدالة دي باقية للتوافق مع أي كود قديم بيتنادى عليها.
pub fn next_code(records: &[Value]) -> String {
    let mut max = 1000i64;
    for rec in records {
        if let Some(code) = rec.get("code").and_then(|v| v.as_str()) {
            if let Ok(n) = code.trim().parse::<i64>() {
                if n > max {
                    max = n;
                }
            }
        }
    }
    (max + 1).to_string()
}

/// إجماليات الخراف والماعز والبقر (بالعدد).
pub fn totals(records: &[Value]) -> Value {
    let mut sheep = 0i64;
    let mut goat = 0i64;
    let mut cow = 0i64;
    for rec in records {
        if status_of(rec) == STATUS_DELETED {
            continue;
        }
        let animal = rec.get("animal").and_then(|v| v.as_str()).unwrap_or("").trim();
        let qty = quantity_of(rec.get("quantity"));
        match animal {
            "خروف" => sheep += qty,
            "ماعز" => goat += qty,
            "بقرة" => cow += qty,
            _ => {}
        }
    }
    json!({ "خروف": sheep, "ماعز": goat, "بقرة": cow })
}

pub fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

pub fn stamp_compact() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string()
}

/// القوائم الافتراضية — كلها من `lists` (المنقولة من السكريبت القديم).
pub fn default_options() -> Value {
    json!({
        "animals": lists::ANIMAL_TYPES,
        "purposes": lists::PURPOSE_TYPES,
        // أرقام الأنواع والأغراض على الموقع — المصدر الواحد
        "site_types": lists::site_map_json(lists::SITE_TYPES),
        "site_purposes": lists::site_map_json(lists::SITE_PURPOSES),
        "categories": lists::CATEGORIES,
        "category_options": lists::CATEGORY_OPTIONS,
        "adahi_categories": lists::ADAHI_CATEGORIES,
        "coops": lists::COOP_OPTIONS,
        "titles": lists::TITLES,
        "title2": lists::TITLE2,
        "intentions": lists::INTENTIONS,
        "professions": lists::PROFESSIONS,
        "agents": lists::AGENT_CODES
            .iter()
            .map(|(n, c)| json!({"name": n, "code": c}))
            .collect::<Vec<_>>(),
        "max_sook": 7
    })
}

/// إعدادات الوكلاء المدمجة (كود + أرقام + تعاون افتراضي) لكل وكيل معروف.
/// نفس اللي السكريبت القديم بيعرضه في نافذة إعدادات الوكيل، عشان النافذة تفتح
/// على قيم حقيقية بدل ما تبقى فاضية لما المستخدم مايكونش حفظ حاجة بنفسه.
pub fn agent_defaults() -> Value {
    lists::agent_phones()
        .into_iter()
        .map(|(name, phones, coop)| {
            json!({
                "name": name,
                "code": lists::agent_code(name).unwrap_or(""),
                "phones": phones,
                "coop": coop,
            })
        })
        .collect()
}

/// مفاتيح القوائم. القوائم دي اتكتبت مرة في options.json بقيم مؤقتة في نسخة قديمة
/// من التطبيق (مؤسسة الخير / مسجد الرحمة / الحاج)، وبعد كده بقى الناقص بس هو اللي
/// بيتكمّل — فالقوائم فضلت قصيرة على أجهزة كتير. دلوقتي أي قيمة افتراضية ناقصة
/// بتتضاف، من غير ما نمسح أي قيمة المستخدم ضافها.
const LIST_KEYS: &[&str] = &[
    "animals",
    "purposes",
    "categories",
    "category_options",
    "adahi_categories",
    "coops",
    "titles",
    "title2",
    "intentions",
    "professions",
];

/// قيم مؤقتة كتبتها نسخة قديمة من التطبيق في options.json (مش قيم المستخدم).
/// المستخدم وافق إنها تتشال — بالاسم بالظبط، ومن غير أي قيمة تانية.
const STALE_PLACEHOLDERS: &[(&str, &[&str])] = &[
    ("titles", &["الحاج", "الحاجة"]),
    ("coops", &["مؤسسة الخير"]),
    ("categories", &["مسجد الرحمة", "دار الأيتام"]),
];

/// بيكمّل أي مفتاح ناقص أو فاضي في خيارات المستخدم بالقوائم الافتراضية.
/// وللقوائم: القيم الافتراضية الناقصة بتتضاف في الآخر، وترتيب المستخدم بيفضل زي ما هو.
fn merge_defaults(mut value: Value) -> Value {
    let defaults = default_options();
    if !value.is_object() {
        return value;
    }
    let def = defaults.as_object().cloned().unwrap_or_default();
    // الأسماء اللي المستخدم شالها بنفسه من القوايم: ما ترجعش تاني مع الدمج.
    let removed: HashMap<String, Vec<String>> = value
        .get("removed_defaults")
        .and_then(|v| v.as_object())
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| {
                    let list: Vec<String> = v
                        .as_array()?
                        .iter()
                        .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                        .filter(|s| !s.is_empty())
                        .collect();
                    Some((k.clone(), list))
                })
                .collect()
        })
        .unwrap_or_default();
    if let Some(obj) = value.as_object_mut() {
        // نشيل القيم المؤقتة القديمة الأول (بالقيمة بالظبط)، وبعدها نكمّل الناقص
        for (key, stale) in STALE_PLACEHOLDERS {
            if let Some(Value::Array(items)) = obj.get_mut(*key) {
                items.retain(|v| match v.as_str() {
                    Some(s) => !stale.contains(&s),
                    None => true,
                });
            }
        }
        for (key, def_val) in def.iter() {
            let empty = match obj.get(key) {
                None | Some(Value::Null) => true,
                Some(Value::Array(items)) => items.is_empty(),
                Some(Value::String(s)) => s.trim().is_empty(),
                _ => false,
            };
            if empty {
                obj.insert(key.clone(), def_val.clone());
                continue;
            }
            if LIST_KEYS.contains(&key.as_str()) {
                let skip = removed.get(key.as_str()).cloned().unwrap_or_default();
                if let (Some(Value::Array(have)), Value::Array(want)) = (obj.get_mut(key), def_val) {
                    for item in want {
                        if let Some(s) = item.as_str() {
                            if skip.iter().any(|x| x == s) {
                                continue;
                            }
                        }
                        if !have.iter().any(|x| x == item) {
                            have.push(item.clone());
                        }
                    }
                }
            }
        }
        // الوكيل قائمة {"name","code"} — بنضمّ الناقص بالاسم
        if let Some(Value::Array(want)) = def.get("agents") {
            if let Some(Value::Array(have)) = obj.get_mut("agents") {
                for item in want {
                    let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let dup = have
                        .iter()
                        .any(|x| x.get("name").and_then(|v| v.as_str()) == Some(name));
                    if !dup {
                        have.push(item.clone());
                    }
                }
            }
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_memory_keeps_each_list_on_one_line() {
        let mem = json!({"females": ["نورا", "هدى"], "males": ["محمد"], "notes": [], "ignored": []});
        let text = dump_memory(&mem);
        assert_eq!(
            text,
            "{\n  \"males\": [\"محمد\"],\n\n\n  \"females\": [\"نورا\", \"هدى\"],\n  \"notes\": [],\n  \"ignored\": []\n}\n"
        );
        // JSON صحيح وبيرجع نفس البيانات
        let back: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(back, mem);
        // كل قايمة في سطر واحد
        for line in text.lines().filter(|l| l.contains('[')) {
            assert_eq!(line.matches('[').count(), 1);
        }
    }

    #[test]
    fn parses_both_shapes() {
        assert_eq!(parse_records("[]").unwrap().len(), 0);
        assert_eq!(parse_records(r#"{"records":[{"code":"1"}]}"#).unwrap().len(), 1);
        assert!(parse_records("nope").is_err());
    }

    #[test]
    fn status_precedence() {
        assert_eq!(status_of(&json!({"deleted": true, "uploaded": true})), STATUS_DELETED);
        assert_eq!(status_of(&json!({"uploaded": true})), STATUS_UPLOADED);
        assert_eq!(status_of(&json!({})), STATUS_APPROVED);
        assert_eq!(status_of(&json!({"status": "مراجعة"})), STATUS_REVIEW);
    }

    #[test]
    fn next_code_counts_up() {
        let recs = vec![json!({"code": "1004"}), json!({"code": "x"})];
        assert_eq!(next_code(&recs), "1005");
        assert_eq!(next_code(&[]), "1001");
    }

    #[test]
    fn short_saved_lists_get_the_missing_defaults() {
        // نفس شكل options.json القديم على أجهزة المستخدمين
        let merged = merge_defaults(json!({
            "animals": [],
            "purposes": ["صدقة"],
            "categories": ["مسجد الرحمة", "دار الأيتام"],
            "coops": ["جمعية المستخدم"],
            "titles": ["الحاج", "الحاجة"],
        }));
        let coops: Vec<&str> = merged["coops"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(coops[0], "جمعية المستخدم", "قيمة المستخدم بتفضل في مكانها");
        for want in lists::COOP_OPTIONS.iter().filter(|s| !s.is_empty()) {
            assert!(coops.contains(want), "ناقص من المتعاونين: {want}");
        }
        let titles: Vec<&str> = merged["titles"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        for want in lists::TITLES {
            assert!(titles.contains(want), "ناقص من الألقاب: {want}");
        }
        let purposes: Vec<&str> = merged["purposes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(purposes[0], "صدقة");
        assert_eq!(purposes.len(), lists::PURPOSE_TYPES.len());
        assert_eq!(
            merged["animals"].as_array().unwrap().len(),
            lists::ANIMAL_TYPES.len()
        );
        assert_eq!(
            merged["intentions"].as_array().unwrap().len(),
            lists::INTENTIONS.len()
        );
        assert_eq!(
            merged["agents"].as_array().unwrap().len(),
            lists::AGENT_CODES.len()
        );
    }

    #[test]
    fn stale_placeholders_are_dropped_and_nothing_else() {
        let merged = merge_defaults(json!({
            "titles": ["الحاج", "الحاجة", "الكابتن"],
            "coops": ["مؤسسة الخير", "جمعية كذا"],
            "categories": ["مسجد الرحمة", "دار الأيتام", "مسجد النور"],
        }));
        let strs = |key: &str| -> Vec<String> {
            merged[key]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        };
        let titles = strs("titles");
        assert!(!titles.contains(&"الحاج".to_string()));
        assert!(!titles.contains(&"الحاجة".to_string()));
        assert!(titles.contains(&"الكابتن".to_string()), "قيمة المستخدم تفضل");
        assert_eq!(titles.len(), lists::TITLES.len() + 1);

        let coops = strs("coops");
        assert!(!coops.contains(&"مؤسسة الخير".to_string()));
        assert_eq!(coops[0], "جمعية كذا");
        assert_eq!(coops.len(), lists::COOP_OPTIONS.len() + 1);

        let cats = strs("categories");
        assert!(!cats.contains(&"مسجد الرحمة".to_string()));
        assert!(!cats.contains(&"دار الأيتام".to_string()));
        assert!(cats.contains(&"مسجد النور".to_string()));
        assert_eq!(cats.len(), lists::CATEGORIES.len() + 1);
    }

    #[test]
    fn totals_skip_deleted() {
        let recs = vec![
            json!({"animal": "خروف", "quantity": "2"}),
            json!({"animal": "خروف", "quantity": 1, "deleted": true}),
            json!({"animal": "بقرة", "quantity": 1}),
        ];
        let t = totals(&recs);
        assert_eq!(t["خروف"], 2);
        assert_eq!(t["بقرة"], 1);
        assert_eq!(t["ماعز"], 0);
    }
}

// ============================================================
// استيراد ملف TXT المُصدَّر من البرنامج (نقل حرفي لـ parse_txt_file)
// ============================================================

const TXT_SEPARATOR: &str = "========================================";

fn after_colon(line: &str) -> String {
    line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string()
}

/// ينقل اللقب الأول المشترك لمستوى السجل، ويحوّل الألقاب الفردية القديمة إلى اللقب الثاني.
/// يحوّل السجل للشكل الموحّد: لقب واحد للسجل في `title`، وتمييز المتبرع في
/// `profession`، والملاحظات نص واحد في `body_text`.
///
/// - اللقب المشترك (لقب السجل، أو لقب المتبرع لو كلهم نفس اللقب) بيتكتب في `title`.
/// - لقب فردي لمتبرع واحد مختلف عن المشترك بيتحوّل لتمييز على سطره (زي القاعدة).
/// - نسخة اللقب اللي جوه المتبرع بتتشال خالص، ومفيش أي عرض بيرجع لها.
/// - `title2` بيتغيّر اسمه لـ`profession`.
/// - قايمة `notes` بتتحوّل لنص في `body_text` (ولو النص موجود بتفضل زي ما هي).
///
/// آمن لو اتنادى أكتر من مرة.
pub fn migrate_record(record: &mut Value) {
    if !record.is_object() {
        return;
    }
    let txt = |v: &Value, k: &str| -> String {
        v.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    };

    // 1) اللقب المشترك
    let mut shared = txt(record, "title");
    if shared.is_empty() {
        shared = txt(record, "title1");
    }
    let donors = record
        .get("donors")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut old_values: Vec<String> = Vec::new();
    for donor in &donors {
        let t = txt(donor, "title1");
        if !t.is_empty() && !old_values.contains(&t) {
            old_values.push(t);
        }
    }
    if shared.is_empty() && old_values.len() == 1 {
        shared = old_values[0].clone();
    }

    // 2) المتبرعون: اللقب الفردي -> التمييز، وشيل نسخة اللقب، وtitle2 -> profession
    let mut fixed: Vec<Value> = Vec::new();
    for donor in donors {
        let mut donor = donor;
        let old_title = donor
            .as_object_mut()
            .and_then(|o| o.remove("title1"))
            .and_then(|v| v.as_str().map(|s| s.trim().to_string()))
            .unwrap_or_default();
        if !old_title.is_empty() && old_title != shared {
            let current = txt(&donor, "title2");
            if !current.contains(&old_title) {
                let joined = [old_title.clone(), current]
                    .into_iter()
                    .filter(|p| !p.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ");
                if let Some(obj) = donor.as_object_mut() {
                    obj.insert("title2".into(), Value::String(joined));
                }
            }
        }
        let profession = txt(&donor, "profession");
        let t2 = txt(&donor, "title2");
        let final_prof = if profession.is_empty() { t2 } else { profession };
        if let Some(obj) = donor.as_object_mut() {
            obj.remove("title2");
            obj.insert("profession".into(), Value::String(final_prof));
        }
        fixed.push(donor);
    }

    // 3) الملاحظات: قايمة -> نص (لو النص فاضي)
    let body = txt(record, "body_text");
    if body.is_empty() {
        let joined = record
            .get("notes")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|n| n.as_str())
                    .map(|n| n.trim())
                    .filter(|n| !n.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        if !joined.is_empty() {
            if let Some(obj) = record.as_object_mut() {
                obj.insert("body_text".into(), Value::String(joined));
            }
        }
    }

    if let Some(obj) = record.as_object_mut() {
        obj.remove("title1");
        obj.remove("notes");
        obj.insert("title".into(), Value::String(shared));
        obj.insert("donors".into(), Value::Array(fixed));
    }
}

/// تحليل ملف TXT مُصدَّر من البرنامج الأصلي إلى سجلات (نفس سلوك parse_txt_file).
pub fn parse_txt_export(content: &str) -> Vec<Value> {
    let mut records: Vec<Value> = Vec::new();

    for block in content.split(TXT_SEPARATOR) {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let lines: Vec<&str> = block.lines().collect();

        let mut category = "ذبائح امه واحده".to_string();
        let mut coop = String::new();
        let mut quantity = "1".to_string();
        let mut animal = "خروف".to_string();
        let mut purpose = "صدقة".to_string();
        let mut intention = String::new();
        let mut title1 = String::new();
        let mut code = String::new();
        let mut donors: Vec<Value> = Vec::new();
        let mut notes_lines: Vec<String> = Vec::new();
        let mut review_lines: Vec<String> = Vec::new();
        let mut current: Option<Value> = None;
        let mut in_donors = false;
        let mut in_notes = false;

        let mut i = 0usize;
        while i < lines.len() {
            let line = lines[i].trim();
            if line.is_empty() {
                i += 1;
                continue;
            }

            if line.contains("للمراجعة:") || line.starts_with('⚠') {
                review_lines.push(line.to_string());
                i += 1;
                continue;
            }

            if line.starts_with("السجل رقم:") {
                i += 1;
                continue;
            } else if line.starts_with("الكود:") && !in_donors && !in_notes {
                code = after_colon(line);
                i += 1;
                if code.is_empty() {
                    while i < lines.len() && lines[i].trim().is_empty() {
                        i += 1;
                    }
                    if i < lines.len() {
                        let cand = lines[i].trim();
                        if !cand.is_empty() && !cand.chars().any(|c| c.is_whitespace()) && !cand.contains(':') {
                            code = cand.to_string();
                            i += 1;
                        }
                    }
                }
            } else if line.starts_with("الفئة:") {
                category = after_colon(line);
                i += 1;
            } else if line.starts_with("التعاون:") {
                coop = after_colon(line);
                i += 1;
            } else if line.starts_with("العدد:") {
                quantity = after_colon(line);
                i += 1;
            } else if line.starts_with("النوع:") && !in_donors {
                animal = after_colon(line);
                i += 1;
            } else if line.starts_with("الغرض:") {
                purpose = after_colon(line);
                i += 1;
            } else if line.starts_with("النية:") {
                intention = after_colon(line);
                i += 1;
            } else if line.starts_with("اللقب الأول:") && !in_donors && !in_notes {
                title1 = after_colon(line);
                i += 1;
            } else if line.starts_with("المتبرع رقم") {
                if let Some(d) = current.take() {
                    if d.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
                        donors.push(d);
                    }
                }
                current = Some(json!({
                    "sook": "", "title1": "", "title2": "", "gender": "ذكر", "name": ""
                }));
                in_donors = true;
                in_notes = false;
                i += 1;
            } else if line == "---" {
                if let Some(d) = current.take() {
                    if d.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
                        donors.push(d);
                    }
                }
                in_donors = false;
                in_notes = true;
                i += 1;
            } else if line.starts_with("الملاحظات:") {
                if let Some(d) = current.take() {
                    if d.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
                        donors.push(d);
                    }
                }
                in_donors = false;
                in_notes = true;
                i += 1;
            } else if in_donors {
                if let Some(obj) = current.as_mut().and_then(|d| d.as_object_mut()) {
                    if line.starts_with("رقم الصك:") {
                        obj.insert("sook".into(), Value::String(after_colon(line)));
                    } else if line.starts_with("اللقب الأول:") {
                        obj.insert("title1".into(), Value::String(after_colon(line)));
                    } else if line.starts_with("اللقب الثاني:") {
                        obj.insert("title2".into(), Value::String(after_colon(line)));
                    } else if line.starts_with("النوع:") {
                        obj.insert("gender".into(), Value::String(after_colon(line)));
                    } else if line.starts_with("الاسم:") {
                        obj.insert("name".into(), Value::String(after_colon(line)));
                    }
                }
                i += 1;
            } else if in_notes {
                if !line.contains("للمراجعة:") && !line.starts_with('⚠') {
                    notes_lines.push(line.to_string());
                } else {
                    review_lines.push(line.to_string());
                }
                i += 1;
            } else {
                i += 1;
            }
        }

        if let Some(d) = current.take() {
            if d.as_object().map(|o| !o.is_empty()).unwrap_or(false) && !donors.contains(&d) {
                donors.push(d);
            }
        }

        if donors.is_empty() {
            donors = vec![json!({ "title2": "", "gender": "ذكر", "name": "غير محدد" })];
        }

        let body_text = notes_lines.join("\n").trim().to_string();
        let review_text = review_lines.join("\n").trim().to_string();

        let mut record = json!({
            "code": code,
            "category": category,
            "coop": coop,
            "quantity": quantity,
            "animal": animal,
            "purpose": purpose,
            "intention": intention,
            "title1": title1,
            "donors": Value::Array(donors),
            "body_text": body_text,
            "review_text": review_text,
            "timestamp": stamp(),
            "status": STATUS_REVIEW,
        });
        migrate_record(&mut record);
        records.push(record);
    }

    records
}

#[cfg(test)]
mod txt_tests {
    use super::*;

    #[test]
    fn reads_one_block() {
        let text = "الكود:\nNB-0712-01\nالسجل رقم: 1\nالفئة: ذبائح نور البخاري\nالتعاون: \nالعدد: 2\nالنوع: خروف\nالغرض: صدقة\nالنية: \nاللقب الأول: \nالمتبرع رقم 1\nرقم الصك: 12\nاللقب الأول: الحاج\nاللقب الثاني: \nالنوع: ذكر\nالاسم: أحمد محمود\n---\nالملاحظات:\nملاحظة أولى\n========================================\n";
        let recs = parse_txt_export(text);
        assert_eq!(recs.len(), 1);
        let r = &recs[0];
        assert_eq!(r["code"], "NB-0712-01");
        assert_eq!(r["category"], "ذبائح نور البخاري");
        assert_eq!(r["quantity"], "2");
        assert_eq!(r["donors"].as_array().unwrap().len(), 1);
        assert_eq!(r["donors"][0]["name"], "أحمد محمود");
        assert_eq!(r["body_text"], "ملاحظة أولى");
        assert_eq!(r["status"], STATUS_REVIEW);
    }

    #[test]
    fn defaults_when_empty_donor() {
        let text = "الفئة: اضاحي التيسير\n========================================\n";
        let recs = parse_txt_export(text);
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0]["animal"], "خروف");
        assert_eq!(recs[0]["purpose"], "صدقة");
        assert_eq!(recs[0]["donors"][0]["name"], "غير محدد");
    }
}

/// مفتاح الاسم في ذاكرة الأسماء (gender_by_name.json) — نفس مفتاح تطبيق الموبايل.
pub fn name_key(name: &str) -> String {
    parse::record::first_name_key(name)
}

/// تسجيل نوع الاسم في ذاكرة الأسماء (`gender_by_name.json`): الاسم بيبقى في
/// قايمة واحدة بس — بيتشال من التانية وبيتضاف للأولى. بيرجّع مفتاح الاسم.
/// نفس `remember_gender` في البايثون بالحرف.
pub fn remember_name(mem: &mut Value, name: &str, gender: &str) -> String {
    // بنخزّن الاسم برسمه زي ما هو مكتوب، عشان «تقى» ما تختلطش بـ«تقي»
    let key = parse::record::first_name_raw(name);
    if key.is_empty() {
        return key;
    }
    if !mem.is_object() {
        *mem = json!({});
    }
    let strings = |value: &Value, field: &str| -> Vec<String> {
        value
            .get(field)
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default()
    };
    let (mine, other) = if gender.trim() == "أنثى" {
        ("females", "males")
    } else {
        ("males", "females")
    };
    let mut keep = strings(mem, mine);
    let mut drop = strings(mem, other);
    drop.retain(|x| x != &key);
    if !keep.iter().any(|x| x == &key) {
        keep.push(key.clone());
    }
    if let Some(obj) = mem.as_object_mut() {
        obj.insert(mine.to_string(), json!(keep));
        obj.insert(other.to_string(), json!(drop));
        obj.entry("notes".to_string()).or_insert_with(|| json!([]));
        obj.entry("ignored".to_string()).or_insert_with(|| json!([]));
    }
    key
}

/// يحلل نص واتساب كامل (اللصقات اللي المستخدم بيبعتها) ويرجّع سجلات جاهزة للعرض/الحفظ.
pub fn parse_whatsapp_text(text: &str) -> Vec<Value> {
    parse_whatsapp_with(text, &parse::settings::ParseSettings::default())
}

/// نفس التحليل بس بإعدادات المستخدم (محتوى lists.json) — نفس اللي الأندرويد بيبعته.
pub fn parse_whatsapp_with_options(text: &str, options: &Value) -> Vec<Value> {
    parse_whatsapp_with(text, &parse::settings::ParseSettings::from_options(options))
}

fn parse_whatsapp_with(text: &str, settings: &parse::settings::ParseSettings) -> Vec<Value> {
    parse_whatsapp_with_mem(text, settings, &parse::record::Memory::default())
}

fn parse_whatsapp_with_mem(
    text: &str,
    settings: &parse::settings::ParseSettings,
    mem: &parse::record::Memory,
) -> Vec<Value> {
    let out = parse::all::parse_all(text, 1, settings, mem);
    out.records.iter().map(record_value).collect()
}

/// ذاكرة الأسماء (gender_by_name.json) -> Memory بتاع المحلل.
/// نفس صيغة ملف الموبايل: { "males": [...], "females": [...], "notes": [...], "ignored": [...] }.
pub fn memory_from_json(raw: &Value) -> parse::record::Memory {
    let list = |key: &str| -> Vec<String> {
        raw.get(key)
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut mem = parse::record::Memory::default();
    mem.females = list("females");
    mem.males = list("males");
    // الاسم في قايمة واحدة بس: الإناث تغلب لو اتكرر (زي load_memory في البايثون)
    let fem: Vec<String> = mem.females.clone();
    mem.males.retain(|m| !fem.contains(m));
    mem.mem_notes = list("notes");
    mem.mem_ignored = list("ignored");
    mem
}

/// دمج ذاكرة الأسماء: الملف المولّد (جنب الـexe) + اللي البرنامج اتعلمه (مجلد
/// بيانات التطبيق). الاسم بيبقى في قايمة واحدة بس، والإناث تغلب لو اتكرر.
pub fn merge_memory(learned: &Value, generated: &Value) -> Value {
    let list = |v: &Value, key: &str| -> Vec<String> {
        v.get(key)
            .and_then(|x| x.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut females = list(learned, "females");
    for name in list(generated, "females") {
        if !females.contains(&name) {
            females.push(name);
        }
    }
    let mut males = list(learned, "males");
    for name in list(generated, "males") {
        if !males.contains(&name) {
            males.push(name);
        }
    }
    males.retain(|m| !females.contains(m));
    json!({
        "females": females,
        "males": males,
        "notes": list(learned, "notes"),
        "ignored": list(learned, "ignored"),
    })
}

/// كتابة ذاكرة الأسماء بصيغة مضغوطة: كل قايمة في سطر واحد، زي
/// `generated_gender_by_name.json` بالظبط (JSON صحيح ومقروء).
pub fn dump_memory(mem: &Value) -> String {
    const ORDER: [&str; 4] = ["males", "females", "notes", "ignored"];
    let empty = serde_json::Map::new();
    let obj = mem.as_object().unwrap_or(&empty);
    let mut keys: Vec<&str> = Vec::new();
    for key in ORDER {
        if obj.contains_key(key) {
            keys.push(key);
        }
    }
    for key in obj.keys() {
        if !ORDER.contains(&key.as_str()) {
            keys.push(key);
        }
    }
    let mut lines: Vec<(String, String)> = Vec::new();
    for key in keys {
        let Some(value) = obj.get(key) else { continue };
        let body = match value.as_array() {
            Some(items) => {
                let parts: Vec<String> = items
                    .iter()
                    .map(|v| serde_json::to_string(v).unwrap_or_else(|_| "null".to_string()))
                    .collect();
                format!("[{}]", parts.join(", "))
            }
            None => serde_json::to_string(value).unwrap_or_else(|_| "null".to_string()),
        };
        lines.push((key.to_string(), format!("  \"{}\": {}", key, body)));
    }
    if lines.is_empty() {
        return "{}\n".to_string();
    }
    // سطرين فاضيين بين قايمة الذكر وقايمة الأنثى عشان العين تلقط الفرق
    let mut out = String::from("{\n");
    for (i, (key, line)) in lines.iter().enumerate() {
        if i > 0 {
            let prev = lines[i - 1].0.as_str();
            out.push_str(if prev == "males" && key == "females" {
                ",\n\n\n"
            } else {
                ",\n"
            });
        }
        out.push_str(line);
    }
    out.push_str("\n}\n");
    out
}

/// سطور العرض: مصدر واحد في الكور. السجل اللي جاي من التحليل بيطلع ومعاه
/// السطور، والقديم المحفوظ بيتحسب له عند التحميل.
pub fn ensure_card_lines(rec: &mut Value) {
    let has = rec
        .get("card_lines")
        .and_then(|v| v.as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    if has {
        return;
    }
    let lines = crate::card::card_lines_json(rec);
    if let Some(obj) = rec.as_object_mut() {
        obj.insert("card_lines".to_string(), Value::Array(lines));
    }
}

/// إعادة حساب سطور العرض بعد أي تعديل على السجل (قبل الحفظ).
pub fn refresh_card_lines(rec: &mut Value) {
    // نص المرافق لكل متبرع بيتحسب من جديد (بيتبع نوعه أو النوع اللي المستخدم حدده)
    if let Some(ds) = rec.get_mut("donors").and_then(|v| v.as_array_mut()) {
        for d in ds.iter_mut() {
            let t = crate::card::companion_text(d);
            if let Some(o) = d.as_object_mut() {
                o.insert("companion_text".to_string(), Value::String(t));
            }
        }
    }
    let lines = crate::card::card_lines_json(rec);
    if let Some(obj) = rec.as_object_mut() {
        obj.insert("card_lines".to_string(), Value::Array(lines));
    }
}

/// سجل من المحلل -> JSON بنفس شكل اللي التطبيق بيستقبله.
fn record_value(r: &parse::all::Record) -> Value {
    let mut rec = json!({
        "no": r.no,
        "category": r.category,
        "coop": r.coop,
        "quantity": r.quantity,
        "animal": r.animal,
        "purpose": r.purpose,
        "intention": r.intention,
        "title1": "",
        "notes": r.notes,
        // الملاحظات هي نص الدعاء اللي بيتحفظ ويتعرض؛ الواجهات بتقرا body_text.
        "body_text": r.notes.join("\n"),
        "flags": r.flags,
        "slaughter": r.slaughter,
        // نص السجل من الرسالة — بيتفتح في «تعديل» وبسجل واحد بس.
        "source": r.source,
        // الترويسة اتضافت من وكيل الباتش المختار (الواجهة بتطلع عليها شيب).
        "agent_from_batch": r.agent_from_batch,
        // الترويسة (وكيل/تعاون) مكتوبة في نص الرسالة؟ «تعديل» بيعتمد عليها عشان
        // مايضيّعش الوكيل والمتعاون لما نص السجل مافيهوش ترويسة.
        "agent_from_text": r.agent_from_text,
        // هل اسم الوكيل/التعاون مكتوب في نص الرسالة نفسها؟ (مش الافتراضي)
        "agent_name_from_text": r.agent_name_from_text,
        "agent_coop_from_text": r.agent_coop_from_text,
        "donors": r.donors.iter().map(|d| json!({
            "title1": d.title1, "title2": d.title2, "name": d.name,
            "gender": d.gender, "hint": d.hint, "sook": d.sook,
            "intention": d.intention, "companion": d.companion,
            "companion_inline": d.companion_inline,
            "companion_gender": d.companion_gender,
            "companion_text": crate::card::companion_text(&json!({
                "companion": d.companion, "gender": d.gender,
                "companion_gender": d.companion_gender,
            })),
        })).collect::<Vec<_>>(),
    });
    // الشكل الموحّد: لقب السجل في `title`، وتمييز المتبرع في `profession`،
    // والملاحظات نص واحد — نسخة اللقب اللي جوه المتبرع بتتشال هنا.
    migrate_record(&mut rec);
    // سطور العرض من المصدر الوحيد (card::card_lines) — الكارت وتبويب الإضافة
    // والـPDF بيرسموا السطور دي زي ما هي، من غير أي قاعدة شكل خاصة بكل واجهة.
    ensure_card_lines(&mut rec);
    rec
}

/// نفس التحليل بس بذاكرة الأسماء اللي جاية من gender_by_name.json.
pub fn parse_whatsapp_with_options_mem(text: &str, options: &Value, memory: &Value) -> Vec<Value> {
    let settings = parse::settings::ParseSettings::from_options(options);
    parse_whatsapp_with_mem(text, &settings, &memory_from_json(memory))
}

/// تحليل + أسباب الرفض اللي المحلل رجّعها بنصه العربي، عشان شاشة الاعتماد
/// تقدر تعرض سبب فشل الرسالة الحقيقي بدل نص عام.
pub fn parse_whatsapp_report(text: &str, options: &Value) -> Value {
    parse_whatsapp_report_with(text, options, &json!({}))
}

/// نفس parse_whatsapp_report بس بذاكرة الأسماء (gender_by_name.json).
pub fn parse_whatsapp_report_with(text: &str, options: &Value, memory: &Value) -> Value {
    let settings = parse::settings::ParseSettings::from_options(options);
    let mem = memory_from_json(memory);
    let out = parse::all::parse_all(text, 1, &settings, &mem);
    let records: Vec<Value> = out.records.iter().map(record_value).collect();
    let mut reasons: Vec<String> = Vec::new();
    for r in out.excluded.iter() {
        for f in r.flags.iter() {
            if !reasons.contains(f) {
                reasons.push(f.clone());
            }
        }
    }
    if records.is_empty() && reasons.is_empty() && out.ignored > 0 {
        reasons.push("مفيش سطر بداية (عدد ونوع) في الرسالة".to_string());
    }
    json!({
        "records": records,
        "reasons": reasons,
        "ignored": out.ignored,
        // شكلها رسالة سجل؟ الواجهة بتعرض كارت فشل التحليل بدل ما ترميها
        "looks_record": looks_like_record(text),
    })
}

/// هل الرسالة شكلها سجل تبرع — ترويسة مؤسسة، أو سطر بداية (عدد/نوع)، أو سطر فيه
/// نوع حيوان مع عدد — حتى لو التحليل فشل؟ الواجهة بتستخدمها عشان تعرض كارت
/// «فشل التحليل» بسبب واضح بدل ما ترمي الرسالة بصمت.
pub fn looks_like_record(text: &str) -> bool {
    let cleaned = parse::message::clean_text(text);
    for blk in parse::message::split_messages(&cleaned) {
        for line in blk.split('\n') {
            let l = line.trim();
            if l.is_empty() {
                continue;
            }
            if parse::message::is_start_line(l) {
                return true;
            }
            let nl = parse::text::norm(l);
            if parse::regexes::org_re().is_match(&nl).unwrap_or(false) {
                return true;
            }
            // سطر بيبدأ باسم مؤسسة/جمعية (حتى بالشرطات زي «مؤسسة سفراء-خير-أمة»)
            for word in ["مؤسسه", "مؤسسة", "جمعيه", "جمعية", "فريق"] {
                if nl.starts_with(word) {
                    return true;
                }
            }
            if parse::regexes::animal_re().is_match(&nl).unwrap_or(false)
                && (parse::regexes::keycap_re().is_match(l).unwrap_or(false)
                    || parse::regexes::int_re().is_match(&nl).unwrap_or(false))
            {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod count_text_tests {
    use super::count_text;
    use serde_json::json;

    #[test]
    fn count_never_zero() {
        assert_eq!(count_text(None), "1");
        assert_eq!(count_text(Some(&json!(""))), "1");
        assert_eq!(count_text(Some(&json!("  "))), "1");
        assert_eq!(count_text(Some(&json!("0"))), "1");
        assert_eq!(count_text(Some(&json!(0))), "1");
        assert_eq!(count_text(Some(&json!("-3"))), "1");
        assert_eq!(count_text(Some(&json!("abc"))), "1");
        assert_eq!(count_text(Some(&json!("١٢"))), "12");
        assert_eq!(count_text(Some(&json!("3"))), "3");
        assert_eq!(count_text(Some(&json!(7))), "7");
    }
}

#[cfg(test)]
mod merge_defaults_tests {
    use super::merge_defaults;
    use serde_json::json;

    fn coops_of(v: &serde_json::Value) -> Vec<String> {
        v["coops"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn adds_new_default_coop_without_touching_order() {
        let out = merge_defaults(json!({ "coops": ["مؤسسة النبيلة", "جمعية كذا"] }));
        let coops = coops_of(&out);
        assert_eq!(coops[0], "مؤسسة النبيلة");
        assert_eq!(coops[1], "جمعية كذا");
        assert!(coops.iter().any(|c| c == "مدرسة البيان"), "{coops:?}");
    }

    #[test]
    fn removed_default_does_not_come_back() {
        let out = merge_defaults(json!({
            "coops": ["مؤسسة النبيلة"],
            "removed_defaults": { "coops": ["فريق \"قطار الخير\"", "مدرسة البيان"] }
        }));
        let coops = coops_of(&out);
        assert!(!coops.iter().any(|c| c == "فريق \"قطار الخير\""), "{coops:?}");
        assert!(!coops.iter().any(|c| c == "مدرسة البيان"), "{coops:?}");
        assert!(coops.iter().any(|c| c == "جروب \"قوافل الخير\""), "{coops:?}");
    }
}
