//! نظام التكويد — منقول بالحرف من تطبيق الأندرويد (lib/engine/codes.dart
//! وlib/engine/store.dart) عشان الديسكتوب والموبايل يطلعوا نفس الأكواد.
//!
//! شكل الكود: `كود الوكيل-يومشهر-رقم` مثال `UW-0412-07` (وكيل يوم عرفة: `عرفة-0412-07`).
//! - كود الوكيل: من إعدادات الوكيل (code_letter) وإلا المدمج، وإلا "XX".
//! - يومشهر: يوم وشهر اليوم (DDMM).
//! - الرقم: تسلسلي شهري لكل وكيل — أول رقم فاضي في الشهر (من أي يوم)،
//!   وبيبدأ من الرقم اللي ظبطه المستخدم لو أكبر، وبيتخطى المحجوز (اللي اترفع).
//!
//! العدادات في ملف `code_counters.json` جنب السجلات:
//!   "C|<سنة>|<بادئة>": آخر رقم اتثبت (بيتحفظ وقت الحفظ/الرفع)
//!   "reserved": أكواد اتحجزت بعد التأكد إنها على الموقع
//!   "reserved_ym": الشهر اللي اتحجز فيه كل كود
//!   "serial_floor": {"ym": "YYYYMM", "agents": {كود: رقم}} — بيصفّر لوحده الشهر الجاي

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub const ARAFA_AGENT_CODE: &str = "عرفة";
pub const CODE_LINE_LABEL: &str = "الكود:";
const NOOR_KEYWORD: &str = "نور البخاري";

/// أكواد الوكلاء — من `lists::AGENT_CODES` (منقولة من AGENT_CODES في السكريبت).
pub const AGENT_DEFAULTS: &[(&str, &str)] = crate::lists::AGENT_CODES;

/// قواعد الكود الافتراضية (نفس CODE_RULES_DEFAULT) — وتتعدل من code_rules في الإعدادات.
pub fn default_rules() -> Value {
    json!({
        "months": ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"],
        "animal_letter": {"خروف":"k","جدي":"m","ماعز":"m","بقرة":"n","عجل":"n"},
        "animal_default": "k",
        "purpose_digit": {"أضحية":"1","صدقة":"2","عقيقة":"3","نذر":"4"},
        "purpose_default": "0",
        "arafa_animal": {"خروف":"خ","ماعز":"م","جدي":"م","بقرة":"ب","عجل":"ب"},
        "arafa_animal_default": "خ",
        "arafa_purpose": {"صدقة":"ص","عقيقة":"ع","نذر":"ن"},
        "arafa_purpose_default": "ص",
        "unknown_agent": "XX",
    })
}

/// تطبيع عربي للمقارنة (نفس _normAr): شيل التشكيل والمسافات وتوحيد الحروف.
pub fn norm_ar(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        let c = ch as u32;
        if (0x064B..=0x065F).contains(&c)
            || c == 0x0670
            || (0x06D6..=0x06ED).contains(&c)
            || c == 0x0640
            || (0x200B..=0x200F).contains(&c)
            || c == 0xFEFF
            || c <= 0x1F
            || ch.is_whitespace()
        {
            continue;
        }
        let mapped = match ch {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' | 'ی' | 'ئ' => 'ي',
            'ة' => 'ه',
            'ک' => 'ك',
            other => other,
        };
        out.push(mapped);
    }
    out
}

pub fn is_arafa_agent(record: &Value) -> bool {
    let cat = record.get("category").and_then(|v| v.as_str()).unwrap_or("");
    norm_ar(cat).contains(&norm_ar("يوم عرفه"))
}

/// كود الوكيل المدمج لاسم فئة (مع مرادف نور البخاري).
pub fn agent_default_for(category: &str) -> Option<&'static str> {
    let name = category.trim();
    if name.is_empty() {
        return None;
    }
    if let Some((_, code)) = AGENT_DEFAULTS.iter().find(|(n, _)| *n == name) {
        return Some(code);
    }
    let key = norm_ar(name);
    if key.contains(&norm_ar(NOOR_KEYWORD)) {
        return Some("NB");
    }
    AGENT_DEFAULTS
        .iter()
        .find(|(n, _)| norm_ar(n) == key)
        .map(|(_, code)| *code)
}

/// كود الوكيل لسجل: إعدادات الوكيل (code_letter) ثم المدمج ثم "XX".
pub fn agent_code_for(record: &Value, options: &Value) -> String {
    let category = record.get("category").and_then(|v| v.as_str()).unwrap_or("").trim();
    if let Some(saved) = options
        .get("agent_settings")
        .and_then(|a| a.get(category))
        .and_then(|s| s.get("code_letter"))
        .and_then(|v| v.as_str())
    {
        let saved = saved.trim();
        if saved.chars().count() >= 2 {
            return saved.to_uppercase();
        }
    }
    if is_arafa_agent(record) {
        return ARAFA_AGENT_CODE.to_string();
    }
    if let Some(code) = agent_default_for(category) {
        return code.to_string();
    }
    let rules = rules(options);
    rules
        .get("unknown_agent")
        .and_then(|v| v.as_str())
        .unwrap_or("XX")
        .to_string()
}

/// القواعد الفعلية: الافتراضي، وأي مفتاح في options.code_rules بيغلب.
pub fn rules(options: &Value) -> Value {
    let mut out = default_rules();
    if let (Some(base), Some(over)) = (out.as_object_mut(), options.get("code_rules").and_then(|v| v.as_object())) {
        for (k, v) in over {
            base.insert(k.clone(), v.clone());
        }
    }
    out
}

fn rule(rules: &Value, key: &str, name: &str, def_key: &str) -> String {
    if let Some(m) = rules.get(key).and_then(|v| v.as_object()) {
        if let Some(v) = m.get(name) {
            return v.as_str().map(|s| s.to_string()).unwrap_or_else(|| v.to_string());
        }
    }
    rules
        .get(def_key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

pub fn animal_letter(record: &Value, options: &Value) -> String {
    let r = rules(options);
    let animal = record.get("animal").and_then(|v| v.as_str()).unwrap_or("").trim();
    rule(&r, "animal_letter", animal, "animal_default")
}

pub fn purpose_digit(record: &Value, options: &Value) -> String {
    let r = rules(options);
    let purpose = record.get("purpose").and_then(|v| v.as_str()).unwrap_or("").trim();
    rule(&r, "purpose_digit", purpose, "purpose_default")
}

pub fn arafa_animal(record: &Value, options: &Value) -> String {
    let r = rules(options);
    let animal = record.get("animal").and_then(|v| v.as_str()).unwrap_or("").trim();
    rule(&r, "arafa_animal", animal, "arafa_animal_default")
}

pub fn arafa_purpose(record: &Value, options: &Value) -> String {
    let r = rules(options);
    let purpose = record.get("purpose").and_then(|v| v.as_str()).unwrap_or("").trim();
    rule(&r, "arafa_purpose", purpose, "arafa_purpose_default")
}

// ------------------------------------------------------------------ العدادات

/// ملف العدادات (code_counters.json) — بيفضل بعد الأرشفة والمسح زي الموبايل.
pub struct Codes {
    path: PathBuf,
}

impl Codes {
    pub fn new(dir: impl AsRef<Path>) -> Self {
        Codes {
            path: dir.as_ref().join("code_counters.json"),
        }
    }

    pub fn read(&self) -> Value {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .filter(|v| v.is_object())
            .unwrap_or_else(|| json!({}))
    }

    fn write(&self, data: &Value) {
        let tmp = self.path.with_extension("json.tmp");
        if let Ok(body) = serde_json::to_string_pretty(data) {
            if fs::write(&tmp, body).is_ok() {
                let _ = fs::rename(&tmp, &self.path);
            }
        }
    }

    pub fn peek_counter(&self, key: &str) -> i64 {
        match self.read().get(key) {
            Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
            Some(Value::String(s)) => s.parse().unwrap_or(0),
            _ => 0,
        }
    }

    pub fn set_counter(&self, key: &str, value: i64) {
        let mut data = self.read();
        if let Some(obj) = data.as_object_mut() {
            obj.insert(key.to_string(), json!(value));
        }
        self.write(&data);
    }

    pub fn reserved(&self) -> HashSet<String> {
        self.read()
            .get("reserved")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
            .unwrap_or_default()
    }

    /// حجز كود (بعد التأكد إنه على الموقع فعلًا).
    pub fn reserve(&self, code: &str) {
        if code.trim().is_empty() {
            return;
        }
        let mut data = self.read();
        let mut reserved = self.reserved();
        reserved.insert(code.trim().to_string());
        let mut meta = data
            .get("reserved_ym")
            .and_then(|v| v.as_object())
            .cloned()
            .unwrap_or_default();
        meta.insert(code.trim().to_string(), json!(cur_ym()));
        if let Some(obj) = data.as_object_mut() {
            obj.insert("reserved".into(), json!(reserved.into_iter().collect::<Vec<_>>()));
            obj.insert("reserved_ym".into(), Value::Object(meta));
        }
        self.write(&data);
    }

    /// الرقم اللي ظبطه المستخدم لوكيل في الشهر الحالي (بيتصفّر الشهر الجاي).
    pub fn serial_floor(&self, agent: &str) -> i64 {
        let data = self.read();
        if let Some(v) = data.get("serial_floor") {
            if v.get("ym").and_then(|y| y.as_str()) == Some(cur_ym().as_str()) {
                if let Some(n) = v.get("agents").and_then(|a| a.get(agent)) {
                    return n.as_i64().unwrap_or(0);
                }
            }
        }
        0
    }

    pub fn set_serial_floor(&self, agent: &str, n: i64) {
        let mut data = self.read();
        let ym = cur_ym();
        let mut agents = data
            .get("serial_floor")
            .filter(|v| v.get("ym").and_then(|y| y.as_str()) == Some(ym.as_str()))
            .and_then(|v| v.get("agents"))
            .and_then(|v| v.as_object())
            .cloned()
            .unwrap_or_default();
        agents.insert(agent.to_string(), json!(if n < 0 { 0 } else { n }));
        if let Some(obj) = data.as_object_mut() {
            obj.insert("serial_floor".into(), json!({ "ym": ym, "agents": agents }));
        }
        self.write(&data);
    }

    /// الأكواد المحجوزة اللي رقمها في شهر معين (mm = "MM").
    pub fn reserved_for_month(&self, mm: &str) -> HashSet<String> {
        let data = self.read();
        let meta = data.get("reserved_ym").and_then(|v| v.as_object());
        let cur = cur_ym();
        let cur_mm = &cur[4..];
        let mut out = HashSet::new();
        for code in self.reserved() {
            let parsed = parse_new_code(&code);
            let Some((_, _, code_mm, _)) = parsed else { continue };
            if code_mm != mm {
                continue;
            }
            let ym = meta
                .and_then(|m| m.get(&code))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            match ym {
                None => {
                    out.insert(code);
                }
                Some(y) if mm != cur_mm || y == cur => {
                    out.insert(code);
                }
                _ => {}
            }
        }
        out
    }
}

fn cur_ym() -> String {
    chrono::Local::now().format("%Y%m").to_string()
}

/// "DDMM" لليوم الحالي.
pub fn today_ddmm() -> String {
    chrono::Local::now().format("%d%m").to_string()
}

// ------------------------------------------------------------------ الأكواد

/// كود جديد: "UW-0412-07". بترجع (الكود، مفتاح العداد).
fn code_prefix(codes: &Codes, record: &Value, options: &Value, ddmm: Option<&str>) -> (String, String) {
    let dd = ddmm.map(|s| s.to_string()).unwrap_or_else(today_ddmm);
    let agent = agent_code_for(record, options);
    let pre = format!("{agent}-{dd}");
    let year = chrono::Local::now().format("%Y").to_string();
    let key = format!("C|{year}|{pre}");
    let _ = codes;
    (pre, key)
}

/// "UW-0412-7" بأقل رقمين للرقم التسلسلي.
pub fn code_with_serial(pre: &str, n: i64) -> String {
    format!("{pre}-{n:02}")
}

/// تحليل الكود الجديد: (البادئة، السنة، الشهر، الرقم).
pub fn parse_new_code(code: &str) -> Option<(String, String, String, i64)> {
    let parts: Vec<&str> = code.trim().rsplitn(3, '-').collect();
    if parts.len() != 3 {
        return None;
    }
    let serial = parts[0];
    let mmdd = parts[1];
    let pre = parts[2];
    if serial.is_empty() || mmdd.len() != 4 || pre.is_empty() {
        return None;
    }
    let n: i64 = serial.parse().ok()?;
    let dd = &mmdd[0..2];
    let mm = &mmdd[2..4];
    if dd.parse::<u32>().is_err() || mm.parse::<u32>().is_err() {
        return None;
    }
    Some((pre.to_string(), dd.to_string(), mm.to_string(), n))
}

/// الصيغ القديمة (Dec-UW/k2-1 و عرفة-خ،ص-1) — بتتحوّل للصيغة الجديدة لو مش مرفوعة.
pub fn is_legacy_code(code: &str) -> bool {
    let c = code.trim();
    if c.starts_with(ARAFA_AGENT_CODE) && c.matches('-').count() == 2 {
        return true;
    }
    // "Dec-UW/k2-1"
    let mut parts = c.splitn(2, '-');
    let month = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("");
    month.len() == 3
        && month.chars().all(|ch| ch.is_ascii_alphabetic())
        && rest.contains('/')
        && rest.rsplit('-').next().map(|s| s.parse::<i64>().is_ok()).unwrap_or(false)
}

/// الأرقام المستخدمة لوكيل في شهر معين من أي يوم.
pub fn used_serials<'a>(
    agent: &str,
    mm: &str,
    codes: impl IntoIterator<Item = &'a str>,
) -> HashSet<i64> {
    let mut out = HashSet::new();
    for code in codes {
        if let Some((pre, _, code_mm, n)) = parse_new_code(code) {
            if pre.eq_ignore_ascii_case(agent) && code_mm == mm {
                out.insert(n);
            }
        }
    }
    out
}

/// أعلى رقم مستخدم للوكيل الشهر ده، أو الرقم اللي ظبطه المستخدم.
pub fn current_serial(codes: &Codes, agent: &str, all_codes: impl IntoIterator<Item = String>) -> i64 {
    let mm = &today_ddmm()[2..];
    let mut pool: Vec<String> = all_codes.into_iter().collect();
    pool.extend(codes.reserved_for_month(mm));
    let used = used_serials(agent, mm, pool.iter().map(|s| s.as_str()));
    let max = used.iter().copied().max().unwrap_or(0);
    let floor = codes.serial_floor(agent);
    max.max(floor)
}

/// توليد كود. `commit=false` = كود مبدئي من غير ما يحرق رقم،
/// و`commit=true` بيثبت العداد (وقت الحفظ).
pub fn make_code(
    codes: &Codes,
    record: &Value,
    taken: &HashSet<String>,
    ddmm: Option<&str>,
    commit: bool,
    options: &Value,
) -> String {
    let (pre, key) = code_prefix(codes, record, options, ddmm);
    let agent = agent_code_for(record, options);
    let dd = ddmm.map(|s| s.to_string()).unwrap_or_else(today_ddmm);
    let mm = dd[2..].to_string();
    let mut pool: HashSet<String> = taken.clone();
    pool.extend(codes.reserved_for_month(&mm));
    let used = used_serials(&agent, &mm, pool.iter().map(|s| s.as_str()));
    let mut n: i64 = 1;
    if mm == today_ddmm()[2..] {
        let floor = codes.serial_floor(&agent);
        if floor + 1 > n {
            n = floor + 1;
        }
    }
    while used.contains(&n) {
        n += 1;
    }
    if commit {
        codes.set_counter(&key, n);
    }
    code_with_serial(&pre, n)
}

/// بيحجز رقم الكود بعد التأكد إنه على الموقع.
pub fn commit_code_serial(codes: &Codes, code: &str) {
    if parse_new_code(code).is_none() && !is_legacy_code(code) {
        return;
    }
    codes.reserve(code);
}

fn code_of(record: &Value) -> String {
    record
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn put_code_first(record: &mut Value, code: &str) {
    let Some(obj) = record.as_object_mut() else { return };
    let mut rest = obj.clone();
    rest.remove("code");
    obj.clear();
    obj.insert("code".into(), Value::String(code.to_string()));
    for (k, v) in rest {
        obj.insert(k, v);
    }
}

/// أكواد مبدئية للسجلات اللي لسه ملها كود (وقت التحضير/التحليل).
pub fn assign_prepared_codes(codes: &Codes, records: &mut [Value], options: &Value, stored: &HashSet<String>) {
    let mut taken: HashSet<String> = records.iter().map(code_of).filter(|c| !c.is_empty()).collect();
    taken.extend(stored.iter().cloned());
    for rec in records.iter_mut() {
        if !code_of(rec).is_empty() {
            continue;
        }
        let c = make_code(codes, rec, &taken, None, false, options);
        put_code_first(rec, &c);
        taken.insert(c);
    }
}

/// تصحيح/توحيد الأكواد (بتتنادى عند التحميل والحفظ زي الأندرويد):
/// - كود فاضي أو مكرر → كود جديد
/// - كود قديم أو كود وكيل تاني (لو مش مرفوع) → كود جديد
pub fn sync_record_codes(codes: &Codes, records: &mut [Value], options: &Value) -> bool {
    let mut taken: HashSet<String> = records.iter().map(code_of).filter(|c| !c.is_empty()).collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut changed = false;
    for rec in records.iter_mut() {
        let old = code_of(rec);
        let mut new_code = old.clone();
        if old.is_empty() || seen.contains(&old) {
            new_code = make_code(codes, rec, &taken, None, true, options);
        } else {
            let uploaded = rec.get("uploaded").and_then(|v| v.as_bool()).unwrap_or(false);
            // سجل مستورد بكوده: الكود بيتساب زي ما هو حتى لو البادئة مش بادئة الوكيل
            let locked = rec.get("code_locked").and_then(|v| v.as_bool()).unwrap_or(false);
            if !uploaded && !locked {
                if is_legacy_code(&old) {
                    new_code = make_code(codes, rec, &taken, None, true, options);
                } else if let Some((pre, dd, _, _)) = parse_new_code(&old) {
                    let agent = agent_code_for(rec, options);
                    if pre != agent {
                        new_code = make_code(codes, rec, &taken, Some(&dd), true, options);
                    }
                }
            }
        }
        if new_code != old {
            put_code_first(rec, &new_code);
            changed = true;
        }
        taken.insert(new_code.clone());
        seen.insert(new_code);
    }
    changed
}

/// الاستيراد: كود الملف بيتحفظ زي ما هو (وبيتقفل `code_locked` عشان ميتغيّرش
/// بعد كده)، وأي سجل من غير كود بياخد كود جديد بيكمل من أول رقم فاضي.
pub fn assign_import_codes(
    codes: &Codes,
    existing: &[Value],
    fresh: &mut [Value],
    options: &Value,
) {
    let mut taken: HashSet<String> = existing.iter().map(code_of).filter(|c| !c.is_empty()).collect();
    let mm = today_ddmm()[2..].to_string();
    for rec in fresh.iter_mut() {
        // كود الملف موجود ومش مكرر؟ بيتحفظ بالحرف وبيتقفل، مش بيتولّد غيره
        let own = code_of(rec);
        if !own.is_empty() && !taken.contains(&own) {
            taken.insert(own);
            if let Some(obj) = rec.as_object_mut() {
                obj.insert("code_locked".into(), Value::Bool(true));
            }
            continue;
        }
        let (pre, key) = code_prefix(codes, rec, options, None);
        let agent = agent_code_for(rec, options);
        let mut pool = taken.clone();
        pool.extend(codes.reserved_for_month(&mm));
        let used = used_serials(&agent, &mm, pool.iter().map(|s| s.as_str()));
        let mut n = codes.serial_floor(&agent) + 1;
        while used.contains(&n) {
            n += 1;
        }
        let code = code_with_serial(&pre, n);
        put_code_first(rec, &code);
        taken.insert(code);
        codes.set_counter(&key, n);
    }
}

/// سطور الكود في ملف TXT.
pub fn code_lines(record: &Value) -> Vec<String> {
    let code = code_of(record);
    if code.is_empty() {
        Vec::new()
    } else {
        vec![format!("{CODE_LINE_LABEL} {code}")]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_codes(tag: &str) -> Codes {
        let dir = std::env::temp_dir().join(format!("donor-codes-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Codes::new(dir)
    }

    #[test]
    fn format_is_agent_ddmm_serial() {
        let codes = tmp_codes("fmt");
        let rec = json!({"category": "ذبائح امه واحده"});
        let code = make_code(&codes, &rec, &HashSet::new(), Some("0412"), false, &json!({}));
        assert_eq!(code, format!("UW-0412-01"));
    }

    #[test]
    fn serials_are_monthly_per_agent_across_days() {
        let codes = tmp_codes("month");
        let rec = json!({"category": "ذبائح امه واحده"});
        let mut taken = HashSet::new();
        let a = make_code(&codes, &rec, &taken, Some("0412"), true, &json!({}));
        taken.insert(a.clone());
        // نفس الشهر لكن يوم تاني: الرقم بيكمل
        let b = make_code(&codes, &rec, &taken, Some("0512"), true, &json!({}));
        assert_eq!(a, "UW-0412-01");
        assert_eq!(b, "UW-0512-02");
        // وكيل تاني بيبدأ من 01
        let other = json!({"category": "أضاحي عمر"});
        let c = make_code(&codes, &other, &taken, Some("0512"), true, &json!({}));
        assert_eq!(c, "OR-0512-01");
    }

    #[test]
    fn reserved_codes_are_skipped() {
        let codes = tmp_codes("reserved");
        let rec = json!({"category": "ذبائح امه واحده"});
        codes.reserve("UW-0412-01");
        codes.reserve("UW-0412-02");
        let c = make_code(&codes, &rec, &HashSet::new(), Some("0412"), true, &json!({}));
        assert_eq!(c, "UW-0412-03");
    }

    #[test]
    fn serial_floor_sets_start() {
        let codes = tmp_codes("floor");
        let rec = json!({"category": "ذبائح امه واحده"});
        let today = today_ddmm();
        codes.set_serial_floor("UW", 40);
        let c = make_code(&codes, &rec, &HashSet::new(), Some(&today), true, &json!({}));
        assert_eq!(c, format!("UW-{today}-41"));
    }

    #[test]
    fn arafa_and_noor_and_unknown() {
        let options = json!({});
        assert_eq!(agent_code_for(&json!({"category": "ذبائح يوم عرفه"}), &options), "عرفة");
        assert_eq!(agent_code_for(&json!({"category": "ذبائح نور البخاري"}), &options), "NB");
        assert_eq!(agent_code_for(&json!({"category": "حاجة مش معروفة"}), &options), "XX");
        // إعدادات الوكيل بتغلب
        let with_letter = json!({"agent_settings": {"ذبائح امه واحده": {"code_letter": "zz"}}});
        assert_eq!(agent_code_for(&json!({"category": "ذبائح امه واحده"}), &with_letter), "ZZ");
    }

    #[test]
    fn sync_fixes_empty_duplicate_and_wrong_agent() {
        let codes = tmp_codes("sync");
        let options = json!({});
        let mut records = vec![
            json!({"category": "ذبائح امه واحده", "code": ""}),
            json!({"category": "ذبائح امه واحده", "code": "UW-0412-05"}),
            json!({"category": "ذبائح امه واحده", "code": "UW-0412-05"}),
            json!({"category": "أضاحي عمر", "code": "UW-0412-09"}),
            json!({"category": "ذبائح امه واحده", "code": "UW-0412-07", "uploaded": true}),
        ];
        let changed = sync_record_codes(&codes, &mut records, &options);
        assert!(changed);
        let codes_now: Vec<String> = records
            .iter()
            .map(|r| r["code"].as_str().unwrap().to_string())
            .collect();
        assert!(!codes_now[0].is_empty());
        assert_ne!(codes_now[1], codes_now[2]);
        assert!(codes_now[3].starts_with("OR-"));
        assert_eq!(codes_now[4], "UW-0412-07"); // المرفوع بيتساب زي ما هو
        // الكود موجود في السجل
        assert!(records[0].get("code").is_some());
    }

    #[test]
    fn import_keeps_file_codes_and_locks_them() {
        let codes = tmp_codes("import");
        let options = json!({});
        let existing = vec![json!({"category": "ذبائح امه واحده", "code": "EH-0412-01"})];
        let mut fresh = vec![
            json!({"category": "ذبائح امه واحده", "code": "EH-0412-07"}),
            json!({"category": "ذبائح امه واحده", "code": ""}),
            json!({"category": "ذبائح امه واحده", "code": "EH-0412-07"}),
        ];
        assign_import_codes(&codes, &existing, &mut fresh, &options);
        // كود الملف بيتحفظ بالحرف وبيتقفل
        assert_eq!(fresh[0]["code"], "EH-0412-07");
        assert_eq!(fresh[0]["code_locked"].as_bool(), Some(true));
        // اللي من غير كود بياخد كود جديد
        assert!(!fresh[1]["code"].as_str().unwrap().is_empty());
        // المكرر جوه نفس الملف مابيتسابش مكرر
        assert_ne!(fresh[2]["code"], "EH-0412-07");
        // والـsync مابيغيّرش الكود المقفول حتى لو البادئة مش بادئة الوكيل
        let mut all = vec![json!({"category": "ذبائح امه واحده", "code": "OR-0412-09", "code_locked": true})];
        sync_record_codes(&codes, &mut all, &options);
        assert_eq!(all[0]["code"], "OR-0412-09");
    }
}

// ------------------------------------------------------------------ واجهة JSON
//
// واجهة واحدة بيستخدمها سطح المكتب والأندرويد (عن طريق الـFFI)، عشان
// التكويد يبقى نسخة واحدة بس: {"op": "...", ...} -> {"ok": true, ...}

fn as_records(value: &Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items.clone(),
        Value::Object(map) => map
            .get("records")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn as_codes(value: &Value) -> HashSet<String> {
    match value {
        Value::Array(items) => items
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        _ => HashSet::new(),
    }
}

/// نقطة واحدة للتكويد: كل العمليات من هنا (سطح المكتب والأندرويد).
pub fn api(request_json: &str) -> String {
    let req: Value = match serde_json::from_str::<Value>(request_json.trim()) {
        Ok(v) if v.is_object() => v,
        // طلب مكسور (مثلاً مسار ويندوز بعلامات \ مش مهربة) مايتحولش لطلب فاضي
        // بصمت — بنرجع خطأ عشان الطرف التاني يشوف المشكلة.
        _ => return json!({ "ok": false, "error": "طلب غير صالح (JSON)" }).to_string(),
    };
    let dir = req.get("dir").and_then(|v| v.as_str()).unwrap_or(".").to_string();
    let codes = Codes::new(&dir);
    let options = req.get("options").cloned().unwrap_or_else(|| json!({}));
    let op = req.get("op").and_then(|v| v.as_str()).unwrap_or("");

    let out = match op {
        "make" => {
            let record = req.get("record").cloned().unwrap_or_else(|| json!({}));
            let taken = as_codes(req.get("taken").unwrap_or(&Value::Null));
            let ddmm = req.get("ddmm").and_then(|v| v.as_str()).map(|s| s.to_string());
            let commit = req.get("commit").and_then(|v| v.as_bool()).unwrap_or(false);
            let code = make_code(&codes, &record, &taken, ddmm.as_deref(), commit, &options);
            json!({ "ok": true, "code": code })
        }
        "sync" => {
            let mut records = as_records(req.get("records").unwrap_or(&Value::Null));
            let changed = sync_record_codes(&codes, &mut records, &options);
            json!({ "ok": true, "changed": changed, "records": records })
        }
        "prepared" => {
            let mut records = as_records(req.get("records").unwrap_or(&Value::Null));
            let stored = as_codes(req.get("stored").unwrap_or(&Value::Null));
            assign_prepared_codes(&codes, &mut records, &options, &stored);
            json!({ "ok": true, "records": records })
        }
        "import" => {
            let existing = as_records(req.get("existing").unwrap_or(&Value::Null));
            let mut fresh = as_records(req.get("fresh").unwrap_or(&Value::Null));
            assign_import_codes(&codes, &existing, &mut fresh, &options);
            json!({ "ok": true, "records": fresh })
        }
        "commit" => {
            let code = req.get("code").and_then(|v| v.as_str()).unwrap_or("");
            commit_code_serial(&codes, code);
            json!({ "ok": true })
        }
        "current_serial" => {
            let agent = req.get("agent").and_then(|v| v.as_str()).unwrap_or("");
            let all = as_codes(req.get("codes").unwrap_or(&Value::Null));
            json!({ "ok": true, "serial": current_serial(&codes, agent, all.into_iter()) })
        }
        "agent_code" => {
            let record = req.get("record").cloned().unwrap_or_else(|| json!({}));
            json!({ "ok": true, "agent": agent_code_for(&record, &options) })
        }
        "code_lines" => {
            let record = req.get("record").cloned().unwrap_or_else(|| json!({}));
            json!({ "ok": true, "lines": code_lines(&record) })
        }
        "format" => {
            let pre = req.get("pre").and_then(|v| v.as_str()).unwrap_or("");
            let n = req.get("n").and_then(|v| v.as_i64()).unwrap_or(0);
            json!({ "ok": true, "code": code_with_serial(pre, n) })
        }
        "counter" => {
            let key = req.get("key").and_then(|v| v.as_str()).unwrap_or("");
            json!({ "ok": true, "value": codes.peek_counter(key) })
        }
        "reserved" => {
            let mut list: Vec<String> = codes.reserved().into_iter().collect();
            list.sort();
            json!({ "ok": true, "codes": list })
        }
        "floor" => {
            let agent = req.get("agent").and_then(|v| v.as_str()).unwrap_or("");
            json!({ "ok": true, "floor": codes.serial_floor(agent) })
        }
        "set_floor" => {
            let agent = req.get("agent").and_then(|v| v.as_str()).unwrap_or("");
            let n = req.get("n").and_then(|v| v.as_i64()).unwrap_or(0);
            codes.set_serial_floor(agent, n);
            json!({ "ok": true })
        }
        other => json!({ "ok": false, "error": format!("عملية غير معروفة: {other}") }),
    };
    serde_json::to_string(&out).unwrap_or_else(|_| "{\"ok\":false}".to_string())
}

#[cfg(test)]
mod api_tests {
    use super::*;

    #[test]
    fn api_counter_ops_round_trip() {
        let dir = std::env::temp_dir().join(format!("donor-codes-ops-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let d = dir.to_string_lossy().to_string();

        let fmt = api(r#"{"op":"format","pre":"UW-0412","n":7}"#);
        let v: Value = serde_json::from_str(&fmt).unwrap();
        assert_eq!(v["code"], "UW-0412-07");

        api(&json!({"op":"set_floor","dir":d,"agent":"UW","n":12}).to_string());
        let floor = api(&json!({"op":"floor","dir":d,"agent":"UW"}).to_string());
        let v: Value = serde_json::from_str(&floor).unwrap();
        assert_eq!(v["floor"], 12);

        api(&json!({"op":"commit","dir":d,"code":"UW-0412-03"}).to_string());
        let res = api(&json!({"op":"reserved","dir":d}).to_string());
        let v: Value = serde_json::from_str(&res).unwrap();
        assert!(v["codes"].as_array().unwrap().iter().any(|c| c == "UW-0412-03"));

        let cnt = api(&json!({"op":"counter","dir":d,"key":"C|2026|UW-0412"}).to_string());
        let v: Value = serde_json::from_str(&cnt).unwrap();
        assert!(v["value"].is_number());

        // طلب مكسور بيرجع خطأ واضح مش نتيجة فاضية
        let bad = api(r#"{"op":"floor","dir":"C:\temp\x","agent":"UW"}"#);
        let v: Value = serde_json::from_str(&bad).unwrap();
        assert_eq!(v["ok"], false);
        assert!(v["error"].as_str().unwrap().contains("JSON"));
    }

    #[test]
    fn api_make_and_sync_share_one_counter_file() {
        let dir = std::env::temp_dir().join(format!("donor-codes-api-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let d = dir.to_string_lossy().to_string();
        let make = api(&json!({
            "op":"make","dir":d,
            "record":{"category":"ذبائح امه واحده"},"ddmm":"0412","commit":true
        }).to_string());
        let v: Value = serde_json::from_str(&make).unwrap();
        assert_eq!(v["code"], "UW-0412-01");

        let sync = api(&json!({
            "op":"sync","dir":d,
            "records":[{"category":"ذبائح امه واحده","code":""}]
        }).to_string());
        let v: Value = serde_json::from_str(&sync).unwrap();
        assert_eq!(v["changed"], true);
        assert!(v["records"][0]["code"].as_str().unwrap().starts_with("UW-"));
    }
}
