//! عميل الموقع (API) — نسخة واحدة بيستخدمها سطح المكتب وأندرويد.
//!
//! كل الحقول والقيم هنا منقولة حرفيًا من عميل البايثون اللي بيرفع فعلاً
//! (نفس أسماء حقول الفورم، نفس `quota`، نفس `_method=DELETE`)، من غير أي
//! بيانات دخول: الحساب بيجي من إعدادات التطبيق.

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

pub const SITE: &str = "https://app.ommah-waheda.org";
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

/// مقدمة سبب الفشل لما الموقع يرفض الاتصال من الشبكة (403/429).
/// سطح المكتب بيحوّلها لعلامة `blocked` في الواجهة عشان يوقف الدفعة.
pub const NET_BLOCKED: &str = "NET_BLOCKED:";

/// مقدمة سبب الحالة «مش متأكد»: الموقع رجّع 200 بس تعذر التأكد إن السجل ظهر
/// في صفحة السجلات (شبكة/جلسة/صفحة مش مفهومة). دي مش فشل حفظ، ومش نجاح.
pub const UNCONFIRMED: &str = "UNCONFIRMED:";

/// خريطة الفئة اللي في البايثون.
const CATEGORY_MAP: &[(&str, &str)] = &[("مؤسسة أمة_واحدة", "ذبائح امه واحده")];

/// رد الموقع بعد متابعة التحويلات.
#[derive(Clone, Debug, Default)]
pub struct Resp {
    pub status: u16,
    pub final_url: String,
    pub body: Vec<u8>,
    pub content_type: String,
    pub disposition: String,
    /// هيدر `server` — بيظهر في لوج الفشل عشان نعرف مين اللي رد (الاستضافة/فايروول).
    pub server: String,
}

impl Resp {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }
    pub fn is_login(&self) -> bool {
        self.final_url.contains("/login")
    }
    pub fn is_create(&self) -> bool {
        self.final_url.contains("/sacrifices/create")
    }

    /// وصف قصير للفشل: الحالة + السيرفر + أول 300 حرف من الرد.
    pub fn failure_detail(&self) -> String {
        let body = self.text();
        let flat: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
        let snippet: String = flat.chars().take(300).collect();
        let who = if self.server.is_empty() {
            String::new()
        } else {
            format!(" · server: {}", self.server)
        };
        format!("HTTP {}{} — {}", self.status, who, snippet)
    }
}

/// صف من صفحة السجلات على الموقع.
#[derive(Clone, Debug)]
pub struct SiteRow {
    pub id: i64,
    pub code: String,
    pub names: String,
}

/// نتيجة الحذف.
#[derive(Clone, Debug, Default)]
pub struct DeleteOutcome {
    pub deleted: usize,
    pub failed: usize,
    pub stopped: bool,
    /// أكواد مطلوب حذفها ومالقيناهاش على الموقع.
    pub missing: usize,
    /// أكواد الصفوف اللي اتحذفت فعلاً.
    pub deleted_codes: Vec<String>,
    /// الصفوف اللي اتحذفت فعلاً (كود + أسماء المتبرعين) بترتيب الحذف.
    pub deleted_rows: Vec<SiteRow>,
    /// الصفوف اللي فشل حذفها.
    pub failed_rows: Vec<SiteRow>,
}

/// نتيجة رفع سجل واحد.
#[derive(Clone, Debug)]
pub struct UploadOutcome {
    pub ok: bool,
    pub code: String,
    pub site_code: Option<String>,
    pub reason: String,
}

/// عميل الموقع: كوكيز + توكن + خرايط الأرقام + الإيقاف.
pub struct SiteClient {
    user: String,
    pass: String,
    cookies: BTreeMap<String, String>,
    xsrf: String,
    csrf: String,
    create_url: String,
    category_ids: BTreeMap<String, String>,
    animal_ids: BTreeMap<String, String>,
    purpose_ids: BTreeMap<String, String>,
    /// أرقام الأنواع من lists.json (اسم -> رقم أو None لو مش متسجل على الموقع).
    type_map: BTreeMap<String, Option<String>>,
    /// أرقام الأغراض من lists.json.
    purpose_map: BTreeMap<String, Option<String>>,
    pub default_code: String,
    pub logged_in: bool,
    /// آخر خطأ دخول. موجود = محاولة الدخول اتجرّبت في الدفعة دي وفضلت تفشل،
    /// فمفيش داعي نكررها مع كل سجل (ده اللي بيغذي حجب الـIP على الاستضافة).
    login_error: Option<String>,
    /// آخر خطأ شبكة كان «الجهاز مش متصل أصلًا» (DNS/الاتصال فشل) — يعني الطلب
    /// ماراحش للسيرفر خالص، مش إنه راح وردّه اتقطع.
    last_offline: bool,
    /// مولّد الكود لو السجل جاي من غير كود (نفس make_code بتاع البايثون).
    code_gen: Option<Arc<dyn Fn(&Value) -> String + Send + Sync>>,
    cancel: Arc<AtomicBool>,
    agent: ureq::Agent,
}

impl SiteClient {
    pub fn new(user: &str, pass: &str) -> SiteClient {
        SiteClient {
            user: user.to_string(),
            pass: pass.to_string(),
            cookies: BTreeMap::new(),
            xsrf: String::new(),
            csrf: String::new(),
            create_url: format!("{SITE}/sacrifices"),
            category_ids: BTreeMap::new(),
            animal_ids: BTreeMap::new(),
            purpose_ids: BTreeMap::new(),
            type_map: crate::lists::site_map_defaults(crate::lists::SITE_TYPES),
            purpose_map: crate::lists::site_map_defaults(crate::lists::SITE_PURPOSES),
            default_code: String::new(),
            logged_in: false,
            login_error: None,
            last_offline: false,
            code_gen: None,
            cancel: Arc::new(AtomicBool::new(false)),
            agent: ureq::AgentBuilder::new().redirects(0).build(),
        }
    }

    // ------------------------------------------------ إيقاف
    /// ضبط أرقام الأنواع والأغراض من محتوى lists.json.
    pub fn set_site_maps(
        &mut self,
        types: BTreeMap<String, Option<String>>,
        purposes: BTreeMap<String, Option<String>>,
    ) {
        self.type_map = types;
        self.purpose_map = purposes;
    }

    /// نفس الحاجة من محتوى lists.json مباشرة.
    pub fn set_site_maps_from_options(&mut self, options: &Value) {
        self.type_map =
            crate::lists::site_map_from_options(options, "site_types", crate::lists::SITE_TYPES);
        self.purpose_map = crate::lists::site_map_from_options(
            options,
            "site_purposes",
            crate::lists::SITE_PURPOSES,
        );
    }

    /// خريطة الأنواع الحالية (اسم -> رقم) زي ما هي شغالة دلوقتي.
    pub fn type_map(&self) -> &BTreeMap<String, Option<String>> {
        &self.type_map
    }

    /// خريطة الأغراض الحالية.
    pub fn purpose_map(&self) -> &BTreeMap<String, Option<String>> {
        &self.purpose_map
    }

    /// ربط مولّد الكود (بيستخدم عدادات التطبيق زي البايثون).
    pub fn set_code_generator(&mut self, f: Arc<dyn Fn(&Value) -> String + Send + Sync>) {
        self.code_gen = Some(f);
    }

    /// ربط علم الإيقاف بعلم خارجي (الواجهة تقدر توقّف من غير ما تستنى العميل).
    pub fn set_cancel_flag(&mut self, flag: Arc<AtomicBool>) {
        self.cancel = flag;
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
    pub fn reset_cancel(&self) {
        self.cancel.store(false, Ordering::SeqCst);
    }
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    pub fn cookies(&self) -> Vec<(String, String)> {
        self.cookies.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    /// لقطة من الجلسة تتحفظ على الجهاز عشان التطبيق يفتح وهو داخل
    /// (كوكيز + توكن، ومن غير كلمة السر).
    pub fn session_snapshot(&self) -> Value {
        json!({
            "user": self.user,
            "xsrf": self.xsrf,
            "csrf": self.csrf,
            "cookies": self.cookies.iter().map(|(k, v)| json!([k, v])).collect::<Vec<Value>>(),
        })
    }

    /// استرجاع جلسة محفوظة بدل الدخول من الأول.
    pub fn restore_session(&mut self, snap: &Value) -> bool {
        let mut cookies: BTreeMap<String, String> = BTreeMap::new();
        if let Some(arr) = snap.get("cookies").and_then(|c| c.as_array()) {
            for pair in arr {
                if let Some(p) = pair.as_array() {
                    if p.len() == 2 {
                        if let (Some(k), Some(v)) = (p[0].as_str(), p[1].as_str()) {
                            if !k.is_empty() && !v.is_empty() {
                                cookies.insert(k.to_string(), v.to_string());
                            }
                        }
                    }
                }
            }
        }
        if cookies.is_empty() {
            return false;
        }
        self.cookies = cookies;
        self.xsrf = snap.get("xsrf").and_then(|x| x.as_str()).unwrap_or("").to_string();
        self.csrf = snap.get("csrf").and_then(|x| x.as_str()).unwrap_or("").to_string();
        self.logged_in = true;
        true
    }

    /// الجلسة المحفوظة لسه مقبولة من الموقع؟ (طلب خفيف على صفحة السجلات)
    /// ملاحظة: خطأ شبكة أو رفض 403/429 مش معناه إن الجلسة بطلت — بنسيبها زي ما هي
    /// عشان ما نمسحش جلسة المستخدم بسبب حجب مؤقت.
    pub fn session_alive(&mut self) -> bool {
        match self.get(&format!("{SITE}/sacrifices")) {
            Ok(r) => !r.is_login() && (r.status < 400 || matches!(r.status, 403 | 429)),
            Err(_) => true,
        }
    }

    /// تركيب كوكيز جاهزة (جاية من بروفايل المتصفح بعد ما المستخدم يعدّي التحقق).
    /// بيحدّث XSRF كمان، فالدخول بالـAPI يبقى شغال من غير متصفح.
    pub fn set_cookies(&mut self, pairs: Vec<(String, String)>) {
        for (k, v) in pairs {
            if k.trim().is_empty() || v.is_empty() {
                continue;
            }
            self.cookies.insert(k, v);
        }
        if let Some(v) = self.cookies.get("XSRF-TOKEN").cloned() {
            let tok = url_decode(&v).trim().to_string();
            if !tok.is_empty() {
                self.xsrf = tok;
            }
        }
        self.logged_in = true;
        self.login_error = None;
    }

    /// بداية دفعة جديدة: بنسمح بمحاولة دخول واحدة تانية.
    pub fn reset_login(&mut self) {
        self.login_error = None;
    }

    /// مسح الجلسة من الذاكرة (إلغاء الاتصال).
    pub fn forget_session(&mut self) {
        self.cookies.clear();
        self.xsrf.clear();
        self.csrf.clear();
        self.logged_in = false;
    }

    fn cookie_header(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for (k, v) in self.cookies.iter() {
            parts.push(format!("{k}={v}"));
        }
        parts.join("; ")
    }

    fn store_set_cookie(&mut self, raw: &str) {
        let first = raw.split(';').next().unwrap_or("").trim();
        if let Some(eq) = first.find('=') {
            let name = first[..eq].trim().to_string();
            let value = first[eq + 1..].trim().to_string();
            if name.is_empty() {
                return;
            }
            if value.is_empty() {
                self.cookies.remove(&name);
            } else {
                self.cookies.insert(name, value);
            }
        }
        // زي _sync_xsrf_header في البايثون
        if let Some(v) = self.cookies.get("XSRF-TOKEN").cloned() {
            let tok = url_decode(&v).trim().to_string();
            if !tok.is_empty() {
                self.xsrf = tok;
            }
        }
    }

    /// التوكن من الصفحة، ولو مش موجود نستخدم كوكي XSRF-TOKEN
    /// (نفس احتياطي `_extract_token` في البايثون).
    fn page_token(&self, html: &str) -> String {
        let tok = token_from_html(html);
        if !tok.is_empty() {
            return tok;
        }
        self.xsrf.trim().to_string()
    }

    // ------------------------------------------------ HTTP
    fn call(
        &mut self,
        method: &str,
        url: &str,
        body: Option<(String, String)>,
        referer: Option<&str>,
        ajax: bool,
        timeout_secs: u64,
    ) -> Result<Resp, String> {
        let mut current = url.to_string();
        let mut verb = method.to_string();
        let mut payload = body;
        self.last_offline = false;
        for _hop in 0..10 {
            let mut req = self
                .agent
                .request(&verb, &current)
                .timeout(Duration::from_secs(timeout_secs))
                .set("User-Agent", UA)
                .set("Accept", "application/json, text/html, application/pdf, */*")
                .set("Accept-Language", "ar,en;q=0.9")
                .set("Origin", SITE);
            let cookie = self.cookie_header();
            if !cookie.is_empty() {
                req = req.set("Cookie", &cookie);
            }
            if let Some(r) = referer {
                req = req.set("Referer", r);
            }
            if ajax {
                req = req.set("X-Requested-With", "XMLHttpRequest");
            }
            if !self.xsrf.is_empty() {
                req = req.set("X-XSRF-TOKEN", &self.xsrf);
            }
            if !self.csrf.is_empty() {
                req = req.set("X-CSRF-TOKEN", &self.csrf);
            }
            let result = match payload.take() {
                Some((ctype, text)) => req.set("Content-Type", &ctype).send_string(&text),
                None => req.call(),
            };
            let (status, location, ctype, disposition, server, cookies, body_bytes) = match result {
                Ok(r) => {
                    let status = r.status();
                    let location = r.header("location").map(|s| s.to_string());
                    let ctype = r.header("content-type").unwrap_or("").to_string();
                    let disposition = r.header("content-disposition").unwrap_or("").to_string();
                    let server = r.header("server").unwrap_or("").to_string();
                    let cookies: Vec<String> =
                        r.all("set-cookie").iter().map(|s| s.to_string()).collect();
                    let mut buf: Vec<u8> = Vec::new();
                    r.into_reader()
                        .read_to_end(&mut buf)
                        .map_err(|e| format!("تعذر قراءة رد الموقع: {e}"))?;
                    (status, location, ctype, disposition, server, cookies, buf)
                }
                Err(ureq::Error::Status(status, r)) => {
                    let location = r.header("location").map(|s| s.to_string());
                    let ctype = r.header("content-type").unwrap_or("").to_string();
                    let disposition = r.header("content-disposition").unwrap_or("").to_string();
                    let server = r.header("server").unwrap_or("").to_string();
                    let cookies: Vec<String> =
                        r.all("set-cookie").iter().map(|s| s.to_string()).collect();
                    let mut buf: Vec<u8> = Vec::new();
                    let _ = r.into_reader().read_to_end(&mut buf);
                    (status, location, ctype, disposition, server, cookies, buf)
                }
                Err(e) => {
                // DNS فشل أو الاتصال مااتفتحش أصلًا: الطلب ماراحش للسيرفر.
                self.last_offline = is_offline_kind(e.kind());
                return Err(format!("تعذر الاتصال بالموقع: {e}"));
            }
            };
            for c in cookies.iter() {
                self.store_set_cookie(c);
            }
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                if let Some(loc) = location {
                    current = absolute_url(&current, &loc);
                    if status != 307 && status != 308 {
                        verb = "GET".to_string();
                        payload = None;
                    }
                    continue;
                }
            }
            return Ok(Resp {
                status,
                final_url: current,
                body: body_bytes,
                content_type: ctype,
                disposition,
                server,
            });
        }
        Err("أعاد الموقع تحويلات كثيرة.".to_string())
    }

    fn get(&mut self, url: &str) -> Result<Resp, String> {
        self.call("GET", url, None, None, false, 15)
    }

    fn get_slow(&mut self, url: &str) -> Result<Resp, String> {
        self.call("GET", url, None, None, false, 25)
    }

    /// POST بترميز الفورم مع نفس هيدرات البايثون (`_post_headers`).
    fn post_form(
        &mut self,
        url: &str,
        fields: &[(String, String)],
        referer: &str,
        token: &str,
        timeout_secs: u64,
    ) -> Result<Resp, String> {
        let mut body = String::new();
        for (k, v) in fields.iter() {
            if !body.is_empty() {
                body.push('&');
            }
            body.push_str(&pct(k));
            body.push('=');
            body.push_str(&pct(v));
        }
        if !token.is_empty() {
            self.csrf = token.to_string();
        }
        self.call(
            "POST",
            url,
            Some(("application/x-www-form-urlencoded".to_string(), body)),
            Some(referer),
            true,
            timeout_secs,
        )
    }

    // ------------------------------------------------ صفحة الإنشاء
    /// قراءة توكن الفورم + خرايط الاسم→الرقم زي `_load_form_metadata`.
    pub fn load_create_page(&mut self) -> Result<Value, String> {
        let mut res = self.get(&format!("{SITE}/sacrifices/create"))?;
        if res.is_login() || res.status == 419 {
            // زي _load_form_metadata: يعيد الدخول ويجرب مرة تانية
            self.logged_in = false;
            self.ensure_login()?;
            res = self.get(&format!("{SITE}/sacrifices/create"))?;
            if res.is_login() {
                self.logged_in = false;
                return Err("انتهت الجلسة، سجّل الدخول إلى الموقع مرة أخرى.".to_string());
            }
        }
        if res.status >= 400 {
            return Err(self.http_fail("صفحة الإنشاء", &res));
        }
        let html = res.text();
        let token = self.page_token(&html);
        if !token.is_empty() {
            self.csrf = token;
        }
        if let Some(action) = create_action(&html) {
            self.create_url = if action.starts_with("http") {
                action
            } else {
                format!("{SITE}{action}")
            };
        } else {
            self.create_url = format!("{SITE}/sacrifices");
        }
        let props = inertia_props(&html).unwrap_or_else(|| json!({}));
        self.map_options(&props);
        Ok(json!({
            "categories": self.category_ids,
            "purposes": self.purpose_ids,
            "animals": self.animal_ids,
        }))
    }

    /// قراءة أسماء الأنواع والأغراض وأرقامها من فورم الموقع (قراءة بس، مفيش أي كتابة).
    /// بترجع {"types": {اسم: رقم}, "purposes": {اسم: رقم}} زي ما الموقع بيعرضها دلوقتي.
    pub fn fetch_site_options(&mut self) -> Result<Value, String> {
        if !self.logged_in {
            self.ensure_login()?;
        }
        let mut res = self.get(&format!("{SITE}/sacrifices/create"))?;
        if res.is_login() || res.status == 419 {
            self.logged_in = false;
            self.ensure_login()?;
            res = self.get(&format!("{SITE}/sacrifices/create"))?;
            if res.is_login() {
                self.logged_in = false;
                return Err("انتهت الجلسة، سجّل الدخول إلى الموقع مرة أخرى.".to_string());
            }
        }
        if res.status >= 400 {
            return Err(self.http_fail("صفحة الإنشاء", &res));
        }
        let html = res.text();
        let types = select_options(&html, "type");
        let mut purposes = select_options(&html, "purpose");
        // «أخرى» في الموقع = الخيار الفاضي في قائمة الغرض
        if !purposes.iter().any(|(n, _)| n == "أخرى") {
            purposes.push(("أخرى".to_string(), String::new()));
        }
        if types.is_empty() {
            return Err("مفيش قائمة أنواع في صفحة الموقع.".to_string());
        }
        let to_map = |items: Vec<(String, String)>| {
            let mut m = serde_json::Map::new();
            for (name, value) in items {
                m.insert(name, Value::String(value));
            }
            Value::Object(m)
        };
        Ok(json!({
            "types": to_map(types),
            "purposes": to_map(purposes),
        }))
    }

    /// نفس `_map_options_from_props` في البايثون.
    fn map_options(&mut self, page: &Value) {
        let props = match page.get("props") {
            Some(p) if p.is_object() => p,
            _ => page,
        };
        if let Some(cats) = props.get("categories") {
            match cats {
                Value::Array(items) => {
                    for item in items {
                        let name = str_of(item, "name");
                        let id = num_of(item, "id");
                        if !name.is_empty() && !id.is_empty() {
                            self.category_ids.insert(name, id);
                        }
                    }
                }
                Value::Object(map) => {
                    for (k, v) in map.iter() {
                        let name = str_of(v, "name");
                        if !name.is_empty() {
                            let id = num_of(v, "id");
                            let id = if id.is_empty() { k.clone() } else { id };
                            self.category_ids.insert(name, id);
                        }
                    }
                }
                _ => {}
            }
        }
        // {"1": "udhiyah", "2": "sadaqah", ...}
        if let Some(Value::Object(opts)) = props.get("purposeOptions") {
            for (k, v) in opts.iter() {
                let kid = k.trim().to_string();
                let vstr = v.as_str().unwrap_or("").trim().to_string();
                if !kid.is_empty() {
                    self.purpose_ids.insert(kid.clone(), kid.clone());
                    if !vstr.is_empty() {
                        self.purpose_ids.insert(vstr, kid);
                    }
                }
            }
        }
        if let Some(sac) = props.get("sacrifice") {
            let code = str_of(sac, "code");
            if !code.is_empty() {
                self.default_code = code;
            }
        }
        if let Some(map) = props.as_object() {
            for (k, val) in map.iter() {
                let kl = k.to_lowercase();
                if !["type", "animal", "نوع", "حيوان"].iter().any(|w| kl.contains(w)) {
                    continue;
                }
                let items: Vec<&Value> = match val {
                    Value::Array(a) => a.iter().collect(),
                    Value::Object(o) => o.values().collect(),
                    _ => continue,
                };
                for item in items {
                    let name = str_of(item, "name");
                    let id = num_of(item, "id");
                    if !name.is_empty() && !id.is_empty() {
                        self.animal_ids.insert(name, id);
                    }
                }
            }
        }
    }

    /// نفس `_resolve_category_id`.
    pub fn resolve_category_id(&self, cat_name: &str) -> String {
        let mapped = CATEGORY_MAP
            .iter()
            .find(|(k, _)| *k == cat_name)
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| cat_name.to_string());
        if let Some(v) = self.category_ids.get(&mapped) {
            return v.clone();
        }
        for (k, v) in self.category_ids.iter() {
            if !mapped.is_empty() && (k.contains(&mapped) || mapped.contains(k.as_str())) {
                return v.clone();
            }
        }
        "11".to_string()
    }

    /// رقم النوع على الموقع. `None` = النوع مش متسجل (مفيش تخمين).
    pub fn resolve_type_id(&self, animal: &str) -> Option<String> {
        let a = animal.trim();
        if let Some(v) = self.animal_ids.get(a) {
            return Some(v.clone());
        }
        match self.type_map.get(a) {
            Some(Some(v)) => Some(v.clone()),
            _ => None,
        }
    }

    pub fn resolve_purpose_id(&self, purpose: &str) -> Option<String> {
        let p = purpose.trim();
        if let Some(v) = self.purpose_ids.get(p) {
            return Some(v.clone());
        }
        if let Some(v) = self.purpose_map.get(p) {
            return v.clone();
        }
        if let Some(v) = crate::lists::purpose_id(p) {
            return Some(v.to_string());
        }
        None
    }

    // ------------------------------------------------ دخول
    /// نفس `login`: بيجرب email/username/login، ونجاح = 200/204.
    pub fn login(&mut self) -> Result<(), String> {
        let page = self.get(&format!("{SITE}/login"))?;
        if page.status >= 400 {
            let msg = self.http_fail("صفحة الدخول", &page);
            self.login_error = Some(msg.clone());
            return Err(msg);
        }
        let token = self.page_token(&page.text());
        if !token.is_empty() {
            self.csrf = token;
        }
        let mut saw_password_error = false;
        // اسم الحقل واحد بس: الموقع بيقرا `email` (اتأكد من رد الموقع نفسه).
        // تجربة أسماء حقول تانية كانت بتزوّد محاولات الدخول الفاشلة
        // (ورا حجب الـIP على الاستضافة).
        for field in ["email"] {
            if self.cancelled() {
                return Err("توقف.".to_string());
            }
            let mut obj = serde_json::Map::new();
            obj.insert(field.to_string(), Value::String(self.user.clone()));
            obj.insert("password".to_string(), Value::String(self.pass.clone()));
            let body = Value::Object(obj).to_string();
            let res = self.call(
                "POST",
                &format!("{SITE}/login"),
                Some(("application/json".to_string(), body)),
                Some(&format!("{SITE}/login")),
                false,
                15,
            )?;
            let tok = self.page_token(&res.text());
            if !tok.is_empty() {
                self.csrf = tok;
            }
            if res.status == 419 {
                let _ = self.get(&format!("{SITE}/login"));
                continue;
            }
            if res.status == 200 || res.status == 204 {
                let low = res.text().to_lowercase();
                if low.contains("errors") && low.contains("password") && field != "login" {
                    saw_password_error = true;
                    continue;
                }
                self.logged_in = true;
                self.login_error = None;
                // زي البايثون: الدخول بينجح من غير قراءة صفحة الإنشاء.
                // قراءة الخرايط هنا للراحة بس، وفشلها مش فشل دخول.
                let _ = self.load_create_page();
                return Ok(());
            }
        }
        if saw_password_error {
            let msg = "كلمة المرور غير مقبولة، راجع بيانات الدخول في الإعدادات.".to_string();
            self.login_error = Some(msg.clone());
            Err(msg)
        } else {
            let msg = "تعذر تسجيل الدخول: تحقق من اسم المستخدم وكلمة المرور.".to_string();
            self.login_error = Some(msg.clone());
            Err(msg)
        }
    }

    fn ensure_login(&mut self) -> Result<(), String> {
        if self.logged_in {
            return Ok(());
        }
        // محاولة دخول واحدة لكل دفعة: لو فشلت مرة، بنرجع نفس السبب
        // بدل ما نعيد الطلب مع كل سجل.
        if let Some(e) = self.login_error.clone() {
            return Err(e);
        }
        self.login()
    }

    /// سبب فشل طلب: بيميّز رفض الشبكة (403/429) عشان الواجهة توقف الدفعة.
    fn http_fail(&self, what: &str, res: &Resp) -> String {
        let detail = res.failure_detail();
        if matches!(res.status, 403 | 429) {
            format!(
                "{NET_BLOCKED}{what} رجّعت {} — الموقع رافض الاتصال من الشبكة دي. عدّي التحقق من «حساب الموقع» في الإعدادات، أو جرّب شبكة تانية، أو كلّم مسؤول الموقع. ({detail})",
                res.status
            )
        } else {
            format!("{what} رجّعت {}. ({detail})", res.status)
        }
    }

    /// الخرايط اللي اتقرت من صفحة الإنشاء (للعرض في الواجهة).
    pub fn maps(&self) -> Value {
        json!({
            "categories": self.category_ids,
            "purposes": self.purpose_ids,
            "animals": self.animal_ids,
            "default_code": self.default_code,
        })
    }

    // ------------------------------------------------ رفع
    /// رفع سجل واحد بنفس تسلسل البايثون (`upload_record`).
    pub fn upload(&mut self, record: &Value) -> UploadOutcome {
        // زي البايثون: لو السجل من غير كود، بنولّد كود من عدادات التطبيق.
        let mut rec = record.clone();
        let mut code = str_of(&rec, "code");
        if code.trim().is_empty() {
            if let Some(gen) = self.code_gen.clone() {
                let made = gen(&rec).trim().to_string();
                if !made.is_empty() {
                    rec["code"] = Value::String(made.clone());
                    code = made;
                }
            }
        }
        let fail = |reason: String| UploadOutcome {
            ok: false,
            code: code.clone(),
            site_code: None,
            reason,
        };
        if code.is_empty() {
            return fail("السجل بلا كود وتعذر توليد كود.".to_string());
        }
        let record = &rec;
        if let Err(e) = self.ensure_login() {
            return fail(e);
        }
        let mut last = String::new();
        // تجاوز فحص التكرار بيتفعّل بس في المحاولة التانية بعد رفض «مكرر» صريح.
        let mut allow_duplicate = false;
        // المحاولة اللي فاتت اتقطعت بعد ما اتبعتت (مش offline).
        let mut dropped = false;
        for attempt in 1..=2 {
            if self.cancelled() {
                return fail("توقف.".to_string());
            }
            if let Err(e) = self.load_create_page() {
                return fail(e);
            }
            let token = self.csrf.clone();
            let payload = match build_payload(record, &token, self, allow_duplicate) {
                Ok(p) => p,
                Err(e) => return fail(e),
            };
            let referer = format!("{SITE}/sacrifices/create");
            let url = self.create_url.clone();
            let res = match self.post_form(&url, &payload, &referer, &token, 20) {
                Ok(r) => r,
                Err(e) => {
                    // الجهاز مش متصل أصلًا: الطلب ماراحش للسيرفر، فمفيش محاولة
                    // تانية ولا معنى لـ«مش متأكد».
                    if self.last_offline {
                        return fail(e);
                    }
                    // الاتصال اتقطع بعد ما الطلب اتبعت: ممكن يكون السجل اتحفظ
                    // فعلًا. محاولة واحدة تانية، وبعدها «مش متأكد» مش «فشل».
                    if attempt == 1 {
                        last = e;
                        dropped = true;
                        continue;
                    }
                    return fail(format!(
                        "{UNCONFIRMED}الاتصال بالموقع اتقطع أثناء الرفع ({e}) ومش قادر أتأكد إن السجل اتحفظ — راجع السجل على الموقع قبل ما تعيد الرفع."
                    ));
                }
            };
            if res.status == 419 {
                self.logged_in = false;
                last = "الموقع يرفض قبول الجلسة (419).".to_string();
                let _ = self.ensure_login();
                continue;
            }
            if res.status == 422 {
                let msg = create_errors(&res.text());
                // الموقع رفض السجل لأنه مكرر: بنعيد المحاولة مرة واحدة بتجاوز
                // فحص التكرار (بدل ما نبعته دايمًا ونفتح باب التكرار).
                if attempt == 1 && is_duplicate_error(&msg) {
                    last = msg;
                    allow_duplicate = true;
                    continue;
                }
                // المحاولة اللي اتقطعت وصلت للسيرفر: «مكرر» هنا معناه إن السجل
                // اتحفظ فعلًا — بنأكده ونعتبره ناجح، مش فشل.
                if dropped && is_duplicate_error(&msg) {
                    if let Confirm::Found(site_code) = self.confirm_uploaded(&code) {
                        return UploadOutcome {
                            ok: true,
                            code: site_code.clone(),
                            site_code: Some(site_code),
                            reason: String::new(),
                        };
                    }
                }
                return fail(if msg.is_empty() {
                    "الموقع رفض السجل (422).".to_string()
                } else {
                    msg
                });
            }
            if res.is_login() {
                self.logged_in = false;
                last = "الجلسة انتهت أثناء الرفع.".to_string();
                let _ = self.ensure_login();
                continue;
            }
            let body = res.text();
            let errors = create_errors(&body);
            if !errors.is_empty() {
                return fail(errors);
            }
            if matches!(res.status, 200 | 201) {
                // 200/201 لوحدهم مش دليل على إن السجل اتحفظ: لازم الكود يظهر
                // في صفحة السجلات على الموقع. مش ظاهر = مش نجاح.
                return match self.confirm_uploaded(&code) {
                    Confirm::Found(site_code) => UploadOutcome {
                        ok: true,
                        code: site_code.clone(),
                        site_code: Some(site_code),
                        reason: String::new(),
                    },
                    Confirm::Missing(reason) => fail(reason),
                    // الحفظ اتبعت والموقع رجّع 200، بس التحقق مش قادر يأكد:
                    // بنقولها صريحة بدل ما نعتبرها فشل أو نجاح.
                    Confirm::Unconfirmed(reason) => fail(format!("{UNCONFIRMED}{reason}")),
                };
            }
            return fail(self.http_fail("الرفع", &res));
        }
        if last.is_empty() {
            fail("الموقع يرفض قبول الجلسة (419).".to_string())
        } else {
            fail(last)
        }
    }

    // ------------------------------------------------ البحث والحذف
    /// أكواد الصفحة (id) زي `_extract_sacrifice_ids` + الصفوف نفسها.
    pub fn page_rows(&mut self) -> Result<(Vec<SiteRow>, String), String> {
        let (rows, token, _last) = self.records_page(1)?;
        Ok((rows, token))
    }

    /// صفحة من صفحة السجلات من غير أي فلتر — نفس الصفحة اللي الطباعة والحذف
    /// بيقروا منها. بترجّع (الصفوف، توكن الصفحة، آخر رقم صفحة).
    fn records_page(&mut self, page: usize) -> Result<(Vec<SiteRow>, String, usize), String> {
        self.ensure_login()?;
        let url = if page <= 1 {
            format!("{SITE}/sacrifices")
        } else {
            format!("{SITE}/sacrifices?page={page}")
        };
        let res = self.get(&url)?;
        if res.is_login() {
            self.logged_in = false;
            return Err("انتهت الجلسة، سجّل الدخول إلى الموقع مرة أخرى.".to_string());
        }
        if res.status != 200 {
            return Err(format!("صفحة السجلات رجّعت الحالة {}.", res.status));
        }
        let html = res.text();
        let token = self.page_token(&html);
        if !token.is_empty() {
            self.csrf = token.clone();
        }
        let last_page = sacrifice_last_page(&html);
        Ok((sacrifice_rows(&html), token, last_page))
    }

    /// كل صفوف صفحة السجلات (كل صفحاتها، بحد أقصى) من غير أي فلتر.
    fn all_rows(&mut self, max_pages: usize) -> Result<Vec<SiteRow>, String> {
        let mut fetch = |page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            let (rows, _token, last_page) = self.records_page(page)?;
            Ok((rows, last_page))
        };
        collect_rows_pages(max_pages, &mut fetch)
    }

    /// صفوف السجلات اللي كودها في `codes` — بقراءة صفحة السجلات ومطابقة محلية،
    /// بدل فلتر `search` على الموقع (غير مجرّب وبيرجع فاضي).
    pub fn rows_for_codes(&mut self, codes: &[String]) -> Result<Vec<SiteRow>, String> {
        let rows = self.all_rows(ROWS_MAX_PAGES)?;
        Ok(filter_rows_by_codes(&rows, codes))
    }

    /// بحث بالكود على الموقع (زي شاشة البحث في السجلات).
    pub fn search_rows(&mut self, codes: &[String]) -> Result<Vec<SiteRow>, String> {
        self.ensure_login()?;
        let mut out: Vec<SiteRow> = Vec::new();
        for code in codes.iter() {
            let c = code.trim();
            if c.is_empty() {
                continue;
            }
            let url = format!(
                "{SITE}/sacrifices?date_from=2000-01-01&date_to=2099-12-31&search={}",
                pct(c)
            );
            let res = self.get(&url)?;
            if res.is_login() {
                self.logged_in = false;
                return Err("انتهت الجلسة، سجّل الدخول إلى الموقع مرة أخرى.".to_string());
            }
            let wanted = norm_code(c);
            for row in sacrifice_rows(&res.text()) {
                if norm_code(&row.code) == wanted && !out.iter().any(|r: &SiteRow| r.id == row.id) {
                    out.push(row);
                }
            }
        }
        Ok(out)
    }

    /// حذف صفوف بالـ id — نفس طلب البايثون بالحرف.
    /// بيرجّع (الصفوف اللي اتحذفت، الصفوف اللي فشلت).
    pub fn delete_rows(&mut self, rows: &[SiteRow], token: &str) -> (Vec<SiteRow>, Vec<SiteRow>) {
        let mut deleted: Vec<SiteRow> = Vec::new();
        let mut failed: Vec<SiteRow> = Vec::new();
        for row in rows.iter() {
            if self.cancelled() {
                break;
            }
            let fields = vec![
                ("_token".to_string(), token.to_string()),
                ("_method".to_string(), "DELETE".to_string()),
            ];
            let res = self.post_form(
                &format!("{SITE}/sacrifices/{}", row.id),
                &fields,
                &format!("{SITE}/sacrifices"),
                token,
                15,
            );
            // 200/204/302 لوحدهم مش دليل: بنتأكد إن الرد مش صفحة دخول،
            // وبعدها بنتأكد إن الصف اختفى فعلاً من صفحة السجلات.
            let accepted = match res {
                Ok(r) => !r.is_login() && matches!(r.status, 200 | 204 | 302),
                Err(_) => false,
            };
            if accepted && self.row_gone(row.id) {
                deleted.push(row.clone());
            } else {
                failed.push(row.clone());
            }
        }
        (deleted, failed)
    }

    /// بيتأكد إن صف بالـid مش موجود في صفحة السجلات (بعد طلب الحذف).
    fn row_gone(&mut self, id: i64) -> bool {
        for attempt in 0..2u64 {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(600 * attempt));
            }
            if let Ok((rows, _)) = self.page_rows() {
                return !rows.iter().any(|r| r.id == id);
            }
        }
        false
    }

    /// تأكيد إن الكود بقى ظاهر في صفحة السجلات بعد الحفظ. بيقرا نفس الصفحة
    /// اللي الطباعة والحذف بيقروا منها (من غير فلتر بحث: فلتر `search` على
    /// الموقع مش مجرّب وبيرجع فاضي)، ويمشي على الصفحات لو فيه أكتر من صفحة،
    /// وبعيدها بيكرر المحاولة قبل ما يحكم.
    fn confirm_uploaded(&mut self, code: &str) -> Confirm {
        let mut last = Confirm::Unconfirmed("لم تُقرأ صفحة السجلات.".to_string());
        for attempt in 0..CONFIRM_TRIES {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(CONFIRM_WAIT_MS));
            }
            let out = {
                let mut fetch = |page: usize| -> Result<(Vec<SiteRow>, usize), String> {
                    let (rows, _token, last_page) = self.records_page(page)?;
                    Ok((rows, last_page))
                };
                find_code_in_pages(code, CONFIRM_MAX_PAGES, &mut fetch)
            };
            match out {
                Confirm::Found(site_code) => return Confirm::Found(site_code),
                other => last = other,
            }
        }
        last
    }

    /// حذف بالأكواد (فاضي = كل اللي في الصفحة) زي `delete_all_sacrifices`.
    pub fn delete_by_codes(&mut self, codes: &[String]) -> Result<DeleteOutcome, String> {
        let wanted: Vec<String> = codes
            .iter()
            .map(|c| norm_code(c))
            .filter(|c| !c.is_empty())
            .collect();
        let all = wanted.is_empty();
        // حماية من مسح صف مش بتاعنا: لو كود مختار ظاهر أكتر من مرة على الموقع
        // (نفس الكود ممكن يتولد على جهازين)، الحذف بيتوقف كله بدل ما يمسح
        // كل الصفوف المطابقة — نفس حماية الأندرويد.
        if !all {
            let mut counts: std::collections::HashMap<String, usize> =
                std::collections::HashMap::new();
            let (page, _) = self.page_rows()?;
            for r in page.iter() {
                let c = norm_code(&r.code);
                if wanted.contains(&c) {
                    *counts.entry(c).or_insert(0) += 1;
                }
            }
            let missing: Vec<String> = wanted
                .iter()
                .filter(|c| !counts.contains_key(*c))
                .cloned()
                .collect();
            if !missing.is_empty() {
                for r in self.rows_for_codes(&missing)? {
                    let c = norm_code(&r.code);
                    if wanted.contains(&c) {
                        *counts.entry(c).or_insert(0) += 1;
                    }
                }
            }
            let mut dup: Vec<String> = counts
                .iter()
                .filter(|(_, n)| **n > 1)
                .map(|(c, _)| c.clone())
                .collect();
            if !dup.is_empty() {
                dup.sort();
                return Err(format!(
                    "اتوقف الحذف: الأكواد دي ظاهرة أكتر من مرة على الموقع — {} — راجعها واحذف الصف الصح من الموقع بنفسك.",
                    dup.join(" ، ")
                ));
            }
        }
        let mut out = DeleteOutcome::default();
        let mut matched: Vec<String> = Vec::new();
        let mut finish = |out: DeleteOutcome, matched: &[String]| -> DeleteOutcome {
            let mut out = out;
            out.missing = if all {
                0
            } else {
                wanted.len().saturating_sub(matched.len())
            };
            out
        };
        for _round in 0..200 {
            if self.cancelled() {
                out.stopped = true;
                return Ok(finish(out, &matched));
            }
            let (rows, token) = self.page_rows()?;
            let targets: Vec<SiteRow> = rows
                .into_iter()
                .filter(|r| all || wanted.contains(&norm_code(&r.code)))
                .collect();
            for t in targets.iter() {
                let c = norm_code(&t.code);
                if !c.is_empty() && !matched.contains(&c) {
                    matched.push(c);
                }
            }
            if targets.is_empty() {
                if all {
                    return Ok(finish(out, &matched));
                }
                // مفيش مطابق في الصفحة الأولى: ندور بالكود في صفحات السجلات
                let found = self.rows_for_codes(codes)?;
                if found.is_empty() {
                    return Ok(finish(out, &matched));
                }
                let before = out.deleted;
                for t in found.iter() {
                    let c = norm_code(&t.code);
                    if !c.is_empty() && !matched.contains(&c) {
                        matched.push(c);
                    }
                }
                let (d, f) = self.delete_rows(&found, &token);
                out.deleted += d.len();
                for r in d {
                    if !r.code.trim().is_empty() {
                        out.deleted_codes.push(r.code.clone());
                    }
                    out.deleted_rows.push(r);
                }
                out.failed += f.len();
                out.failed_rows.extend(f);
                if out.deleted == before {
                    return Ok(finish(out, &matched));
                }
                continue;
            }
            let before = out.deleted;
            let (d, f) = self.delete_rows(&targets, &token);
            out.deleted += d.len();
            for r in d {
                if !r.code.trim().is_empty() {
                    out.deleted_codes.push(r.code.clone());
                }
                out.deleted_rows.push(r);
            }
            out.failed += f.len();
            out.failed_rows.extend(f);
            if out.deleted == before && !self.cancelled() {
                // زي البايثون: لو جولة كاملة محذفتش حاجة، نقف
                return Ok(finish(out, &matched));
            }
        }
        Ok(finish(out, &matched))
    }

    // ------------------------------------------------ ملف الطباعة
    /// لينك صفحة المعاينة اللي بتتطبع + عدد الصفوف (للطباعة من المتصفح).
    /// `codes` فاضية = كل اللي في صفحة السجلات (سلوك اليوم كله)، وغير كده
    /// بيطبع السجلات المختارة بس بالكود.
    pub fn print_preview_url_for(&mut self, codes: &[String]) -> Result<(String, usize), String> {
        let rows: Vec<SiteRow> = if codes.is_empty() {
            self.page_rows()?.0
        } else {
            self.rows_for_codes(codes)?
        };
        if rows.is_empty() {
            return Err(if codes.is_empty() {
                "لا توجد ذبائح في الصفحة لتحميلها.".to_string()
            } else {
                "لا توجد سجلات من المدى المختار على الموقع.".to_string()
            });
        }
        let query: Vec<String> = rows.iter().map(|r| format!("ids[]={}", r.id)).collect();
        Ok((format!("{SITE}/sacrifices/preview?{}", query.join("&")), rows.len()))
    }

    /// نفس اللي فوق من غير تحديد (كل اليوم).
    pub fn print_preview_url(&mut self) -> Result<(String, usize), String> {
        self.print_preview_url_for(&[])
    }

    /// تحميل المعاينة بنفس لينك البايثون: `ids[]` بس.
    pub fn print_download(&mut self) -> Result<(Vec<u8>, bool, usize), String> {
        let (rows, _token) = self.page_rows()?;
        if rows.is_empty() {
            return Err("لا توجد ذبائح في الصفحة لتحميلها.".to_string());
        }
        let query: Vec<String> = rows.iter().map(|r| format!("ids[]={}", r.id)).collect();
        let url = format!("{SITE}/sacrifices/preview?{}", query.join("&"));
        let res = self.get_slow(&url)?;
        if res.status != 200 || res.body.len() <= 200 || res.is_login() {
            return Err(format!("تعذر تحميل المعاينة (الحالة {}).", res.status));
        }
        let is_pdf = res.body.starts_with(b"%PDF")
            || res.content_type.to_lowercase().contains("pdf")
            || res.disposition.to_lowercase().contains(".pdf");
        Ok((res.body, is_pdf, rows.len()))
    }
}

// ------------------------------------------------------------- مساعدات

fn seeded(items: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (k, v) in items.iter() {
        m.insert(k.to_string(), v.to_string());
    }
    m
}

fn str_of(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn num_of(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

fn raw_str(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn absolute_url(base: &str, location: &str) -> String {
    if location.starts_with("http") {
        return location.to_string();
    }
    if location.starts_with('/') {
        return format!("{SITE}{location}");
    }
    let cut = base.rfind('/').map(|i| i + 1).unwrap_or(0);
    format!("{}{}", &base[..cut], location)
}

/// ترميز قيمة للفورم (UTF-8).
pub fn pct(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        let c = *b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn html_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn attr_value(text: &str, needle: &str) -> Option<String> {
    let start = text.find(needle)? + needle.len();
    let rest = &text[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// JSON بتاع صفحة Inertia (`data-page` على العنصر #app).
pub fn inertia_props(html: &str) -> Option<Value> {
    let mut raw = attr_value(html, "data-page=\"")?;
    if raw.is_empty() {
        raw = attr_value(html, "data-page='")?;
    }
    let decoded = html_unescape(&raw);
    serde_json::from_str::<Value>(&decoded).ok()
}

/// التوكن: props.csrf_token ثم input _token ثم meta csrf-token.
pub fn token_from_html(html: &str) -> String {
    if let Some(page) = inertia_props(html) {
        if let Some(Value::String(s)) = page.get("props").and_then(|p| p.get("csrf_token")) {
            if !s.trim().is_empty() {
                return s.trim().to_string();
            }
        }
    }
    if let Some(v) = attr_value(html, "name=\"_token\" value=\"") {
        if !v.trim().is_empty() {
            return v.trim().to_string();
        }
    }
    if let Some(v) = attr_value(html, "name=\"csrf-token\" content=\"") {
        if !v.trim().is_empty() {
            return v.trim().to_string();
        }
    }
    String::new()
}

/// رابط POST فورم الإنشاء (زي البايثون: فورم الـid بتاعه فيه sacrifice/create، وإلا أول فورم).
pub fn create_action(html: &str) -> Option<String> {
    let mut rest = html;
    let mut first: Option<String> = None;
    loop {
        let at = match rest.find("<form") {
            Some(i) => i,
            None => break,
        };
        let tail = &rest[at..];
        let close = tail.find('>').unwrap_or(tail.len());
        let tag = &tail[..close];
        let id = attr_value(tag, "id=\"").unwrap_or_default().to_lowercase();
        let action = attr_value(tag, "action=\"");
        if let Some(a) = action.clone() {
            if id.contains("sacrifice") || id.contains("create") {
                return Some(a);
            }
            if first.is_none() {
                first = Some(a);
            }
        }
        rest = &tail[close..];
        if rest.is_empty() {
            break;
        }
    }
    first
}

/// رسائل التحقق من props.errors.
pub fn create_errors(body: &str) -> String {
    let page = match inertia_props(body) {
        Some(p) => p,
        None => return String::new(),
    };
    let errors = match page.get("props").and_then(|p| p.get("errors")) {
        Some(Value::Object(m)) => m.clone(),
        _ => return String::new(),
    };
    let mut out: Vec<String> = Vec::new();
    for (_k, v) in errors.iter() {
        match v {
            Value::String(s) if !s.trim().is_empty() => out.push(s.trim().to_string()),
            Value::Array(items) => {
                for it in items {
                    if let Some(s) = it.as_str() {
                        if !s.trim().is_empty() {
                            out.push(s.trim().to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out.join(" · ")
}

/// نص الكود زي `site_code_text`: عزل LTR و LRM حوالين الشرطات.
pub fn site_code_text(code: &str) -> String {
    let code = code.trim();
    if code.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = code.split('-').collect();
    let joined = parts.join("\u{200E}-\u{200E}");
    format!("\u{2066}{joined}\u{2069}")
}

/// كود منظّف من غير تحويل حالة الأحرف: نفس تنظيف `norm_code` بالظبط،
/// بس الحروف بتفضل زي ما هي — ده اللي بيتحفظ وبيتعرض (كود الموقع بهيئته).
pub fn clean_code(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '\u{0660}'..='\u{0669}' => out.push(char::from(b'0' + (ch as u32 - 0x0660) as u8)),
            '\u{06F0}'..='\u{06F9}' => out.push(char::from(b'0' + (ch as u32 - 0x06F0) as u8)),
            '\u{200B}'..='\u{200F}' | '\u{2066}'..='\u{2069}' | '\u{061C}' => {}
            c if c.is_whitespace() => {}
            c => out.push(c),
        }
    }
    out
}

/// كود للمقارنة بس: من غير مسافات ولا محارف اتجاه، والأرقام العربية إنجليزية،
/// وحروف صغيرة — ممنوع يستخدم للحفظ أو العرض (بيغيّر هيئة الكود).
pub fn norm_code(s: &str) -> String {
    clean_code(s).to_lowercase()
}

/// اللقب الأول المشترك زي `_record_title1`.
pub fn record_title1(record: &Value) -> String {
    // اللقب مصدره واحد: `title` على مستوى السجل (نسخة المتبرع اتشالت).
    raw_str(record, "title").trim().to_string()
}

/// نص «عن كلا من» زي البايثون بالحرف.
pub fn on_behalf_text(record: &Value) -> String {
    let purpose = raw_str(record, "purpose").trim().to_string();
    let intention = raw_str(record, "intention").trim().to_string();
    let body_text = raw_str(record, "body_text").trim().to_string();
    let _ = body_text;
    let donors = record
        .get("donors")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let base = if purpose == "أضحية" {
        "أضحية".to_string()
    } else if ["عقيقة", "نذر", "صدقة"].contains(&purpose.as_str()) {
        format!("{purpose} بالإطعام")
    } else if purpose.is_empty() {
        "أضحية".to_string()
    } else {
        purpose.clone()
    };
    let mut parts: Vec<String> = vec![base];
    if !intention.is_empty() {
        parts.push(format!("بنية {intention}"));
    }
    parts.push(if donors.len() > 1 { "عن كلا من".to_string() } else { "عن".to_string() });
    if !donors.is_empty() {
        let mut t1 = record_title1(record);
        t1 = crate::titles::with_bidn(&t1);
        if !t1.is_empty() {
            parts.push(t1);
        }
    }
    parts.join(" ")
}

/// نوع المتبرع بنفس ترتيب الواجهة: `hint` الأول (نوع الاسم من اللقب أو من
/// ذاكرة الأسماء)، وبعده `gender`، وأخيرًا الفاضي = ذكر (default).
/// نفس قاعدة `genderValue` في مسار المتصفح (`browser_fill.js`).
fn gender_code(donor: &Value) -> String {
    let hint = donor
        .get("hint")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if hint == "أنثى" {
        return "2".to_string();
    }
    if hint == "ذكر" {
        return "1".to_string();
    }
    match donor.get("gender") {
        None | Some(Value::Null) => "1".to_string(),
        Some(v) => {
            let g = v.as_str().unwrap_or("").trim();
            // الفاضي = ذكر زي البايثون (default)، ونفس قاعدة مسار المتصفح
            if g.is_empty() || g == "ذكر" || g == "m" || g == "male" {
                "1".to_string()
            } else {
                "2".to_string()
            }
        }
    }
}


/// خيارات `<select name="...">` من HTML الموقع: (النص، الرقم) بالترتيب.
/// الخيار الفاضي («إختر نوع») بيتشال.
pub fn select_options(html: &str, name: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let dq = format!("name=\"{name}\"");
    let sq = format!("name='{name}'");
    let mut pos = 0usize;
    while let Some(rel) = html[pos..].find("<select") {
        let start = pos + rel;
        let end = match html[start..].find("</select>") {
            Some(e) => start + e,
            None => break,
        };
        let block = &html[start..end];
        if block.contains(&dq) || block.contains(&sq) {
            for part in block.split("<option").skip(1) {
                let close = part.find("</option>").unwrap_or(part.len());
                let opt = &part[..close];
                let value = tag_attr(opt, "value").unwrap_or_default();
                // نص الخيار بعد نهاية التاج
                let body = match opt.find('>') {
                    Some(i) => &opt[i + 1..],
                    None => "",
                };
                let text = strip_tags(body);
                let text = text.trim().to_string();
                let value = value.trim().to_string();
                if !text.is_empty() && !value.is_empty() {
                    out.push((text, value));
                }
            }
            break;
        }
        pos = end;
    }
    out
}

/// قيمة خاصية في تاج HTML (أول تطابق).
fn tag_attr(tag: &str, name: &str) -> Option<String> {
    let dq = format!("{name}=\"");
    if let Some(i) = tag.find(&dq) {
        let rest = &tag[i + dq.len()..];
        if let Some(j) = rest.find('"') {
            return Some(rest[..j].to_string());
        }
    }
    let sq = format!("{name}='");
    if let Some(i) = tag.find(&sq) {
        let rest = &tag[i + sq.len()..];
        if let Some(j) = rest.find('\'') {
            return Some(rest[..j].to_string());
        }
    }
    None
}

/// نص من غير تاجات.
fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for ch in s.chars() {
        match ch {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&").replace("&nbsp;", " ")
}

/// هل رسالة الموقع معناها إن السجل مكرر؟ (فحص التكرار هو اللي رفض)
fn is_duplicate_error(msg: &str) -> bool {
    let m = msg.to_lowercase();
    m.contains("مكرر") || m.contains("تكرار") || m.contains("duplicate")
}

/// حقول الفورم بالحرف زي `payload` في البايثون.
pub fn build_payload(
    record: &Value,
    token: &str,
    client: &SiteClient,
    allow_duplicate: bool,
) -> Result<Vec<(String, String)>, String> {
    let cat_name = raw_str(record, "category");
    let cat_id = client.resolve_category_id(&cat_name);
    let animal = raw_str(record, "animal");
    let animal = animal.trim();
    let type_id = client.resolve_type_id(animal).ok_or_else(|| {
        format!(
            "النوع «{animal}» مش متسجل على الموقع — راجع أرقام الأنواع."
        )
    })?;
    let purpose = raw_str(record, "purpose");
    let purpose = purpose.trim();
    let purpose_id = client.resolve_purpose_id(purpose).ok_or_else(|| {
        format!(
            "الغرض «{purpose}» مش متسجل على الموقع — راجع أرقام الأغراض."
        )
    })?;
    // مفيش صفر ومفيش None: العدد أقله 1 (نفس قاعدة الشاشتين).
    let quantity = crate::count_text(record.get("quantity"));
    let body_text = raw_str(record, "body_text").trim().to_string();
    let mut p: Vec<(String, String)> = Vec::new();
    p.push(("_token".to_string(), token.to_string()));
    p.push(("code".to_string(), site_code_text(&raw_str(record, "code"))));
    p.push(("category".to_string(), cat_id.clone()));
    p.push(("category_id".to_string(), cat_id));
    p.push(("type".to_string(), type_id.clone()));
    p.push(("type_id".to_string(), type_id));
    p.push(("purpose".to_string(), purpose_id.clone()));
    p.push(("purpose_id".to_string(), purpose_id));
    p.push(("coop".to_string(), raw_str(record, "coop")));
    p.push(("count".to_string(), quantity));
    p.push(("on_behalf".to_string(), on_behalf_text(record)));
    p.push((
        "prayer".to_string(),
        if body_text == "??" { String::new() } else { body_text },
    ));
    // فحص التكرار على الموقع بيفضل شغال في المحاولة العادية. التجاوز
    // (confirm_duplicate + force) بيتبعت بس لما نعيد المحاولة بعد ما الموقع
    // يرفض السجل كمكرر — مش على طول، عشان مايتعملش تكرار لو الرد ضاع.
    if allow_duplicate {
        p.push(("confirm_duplicate".to_string(), "1".to_string()));
        p.push(("force".to_string(), "1".to_string()));
    }
    // صفوف المتبرعين على الموقع بنفس شكل الكارت (نفس قرار الكور):
    // المرافق اللي مع الاسم بيتزق في خانة الاسم، واللي في سطر لوحده بيتبعت
    // صف متبرع مستقل بنوعه. اللقب (التمييز) بيفضل في خانته زي الأول.
    // صفوف المتبرعين من نفس مصدر الكارت والرفع من المتصفح (card::site_rows)،
    // عشان المسارين ما يختلفوش تاني: المرافق اللي على نفس السطر بيتزق في الاسم،
    // واللي في سطر لوحده بيبقى صف متبرع مستقل، والتمييز من `profession`.
    // (كان بيقرا `title2` — اسم قديم اتشال من السجل، فكان بيتبعت فاضي دايمًا.)
    for (row, r) in crate::card::site_rows(record).iter().enumerate() {
        let field = |k: &str| {
            r.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string()
        };
        p.push((format!("donors[{row}][discrimination]"), field("title2")));
        p.push((format!("donors[{row}][name]"), field("name")));
        p.push((format!("donors[{row}][gender]"), gender_code(r)));
        // زي البايثون: `if d.get("sook")` — الصفر والفراغ ما بيتبعتوش
        let sook = field("sook");
        if !sook.is_empty() && sook != "0" {
            // اسم الحقل على الموقع quota مش sook
            p.push((format!("donors[{row}][quota]"), sook));
        }
    }
    Ok(p)
}

/// الجهاز مش متصل أصلًا؟ (DNS فشل أو الاتصال مااتفتحش) — غير انقطاع وسط الرد.
pub fn is_offline_kind(kind: ureq::ErrorKind) -> bool {
    matches!(
        kind,
        ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed
    )
}

/// عدد محاولات التحقق من ظهور السجل في صفحة السجلات بعد رد الحفظ.
const CONFIRM_TRIES: usize = 3;
/// أقصى عدد صفحات بنقراها من صفحة السجلات أثناء التحقق.
const CONFIRM_MAX_PAGES: usize = 10;
/// أقصى عدد صفحات بنقراها لما نجمع صفوف السجلات (حذف بالكود / طباعة المحدد).
const ROWS_MAX_PAGES: usize = 10;
/// انتظار بين محاولات التحقق (الموقع ممكن يعرض السجل بعد لحظة).
const CONFIRM_WAIT_MS: u64 = 1000;

/// نتيجة التحقق من ظهور السجل في صفحة السجلات بعد رد الحفظ.
#[derive(Clone, Debug, PartialEq)]
pub enum Confirm {
    /// الكود ظاهر — القيمة بهيئته على الموقع.
    Found(String),
    /// الصفحة اتقرأت كاملة والكود مش فيها: الرد مش دليل حفظ.
    Missing(String),
    /// تعذر التأكد (شبكة/جلسة/صفحة مش مفهومة) — مش معناه إن الحفظ فشل.
    Unconfirmed(String),
}

/// البحث عن الكود في صفحات السجلات. `fetch(page)` بيرجّع (صفوف الصفحة، آخر
/// رقم صفحة). الفصل ده بيخلي القاعدة قابلة للاختبار من غير شبكة.
pub fn find_code_in_pages<F>(code: &str, max_pages: usize, fetch: &mut F) -> Confirm
where
    F: FnMut(usize) -> Result<(Vec<SiteRow>, usize), String>,
{
    let want = norm_code(code);
    let mut page = 1usize;
    let mut rows_seen = 0usize;
    while page <= max_pages {
        let (rows, last_page) = match fetch(page) {
            Ok(v) => v,
            Err(e) => return Confirm::Unconfirmed(e),
        };
        rows_seen += rows.len();
        if let Some(r) = rows.iter().find(|r| norm_code(&r.code) == want) {
            return Confirm::Found(r.code.trim().to_string());
        }
        let last_page = last_page.max(1);
        if page >= last_page {
            return Confirm::Missing(format!(
                "الموقع رجّع 200 لكن السجل مش موجود في صفحة السجلات (اتقرأ {rows_seen} صف في {page} صفحة) — راجع السجل على الموقع قبل ما تعيد الرفع."
            ));
        }
        page += 1;
    }
    Confirm::Unconfirmed(format!(
        "الموقع رجّع 200 لكن السجل مش ظاهر في أول {max_pages} صفحة من السجلات (اتقرأ {rows_seen} صف) — راجع السجل على الموقع قبل ما تعيد الرفع."
    ))
}

/// بيجمع صفوف صفحات السجلات لحد آخر صفحة (بحد أقصى max_pages)، من غير تكرار
/// لنفس الـid. `fetch(page)` بيرجّع (صفوف الصفحة، آخر رقم صفحة).
pub fn collect_rows_pages<F>(max_pages: usize, fetch: &mut F) -> Result<Vec<SiteRow>, String>
where
    F: FnMut(usize) -> Result<(Vec<SiteRow>, usize), String>,
{
    let mut out: Vec<SiteRow> = Vec::new();
    let mut page = 1usize;
    while page <= max_pages {
        let (rows, last_page) = fetch(page)?;
        for r in rows {
            if !out.iter().any(|x| x.id == r.id) {
                out.push(r);
            }
        }
        if page >= last_page.max(1) {
            break;
        }
        page += 1;
    }
    Ok(out)
}

/// صفوف من قائمة السجلات اللي كودها في `codes` (مطابقة بعد norm_code).
pub fn filter_rows_by_codes(rows: &[SiteRow], codes: &[String]) -> Vec<SiteRow> {
    let wanted: Vec<String> = codes
        .iter()
        .map(|c| norm_code(c))
        .filter(|c| !c.is_empty())
        .collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    rows.iter()
        .filter(|r| wanted.contains(&norm_code(&r.code)))
        .cloned()
        .collect()
}

/// آخر رقم صفحة في قائمة السجلات من props بتاعة Inertia، والافتراضي 1.
pub fn sacrifice_last_page(html: &str) -> usize {
    let page = match inertia_props(html) {
        Some(p) => p,
        None => return 1,
    };
    let sac = match page.get("props").and_then(|p| p.get("sacrifices")) {
        Some(s) => s,
        None => return 1,
    };
    let direct = sac
        .get("last_page")
        .or_else(|| sac.get("meta").and_then(|m| m.get("last_page")))
        .and_then(|v| v.as_u64());
    if let Some(n) = direct {
        return (n as usize).max(1);
    }
    let mut last = 1usize;
    let links = sac
        .get("links")
        .or_else(|| sac.get("meta").and_then(|m| m.get("links")));
    if let Some(arr) = links.and_then(|l| l.as_array()) {
        for link in arr {
            let url = link.get("url").and_then(|u| u.as_str()).unwrap_or("");
            for part in url.split(['&', '?']) {
                if let Some(v) = part.strip_prefix("page=") {
                    if let Ok(n) = v.parse::<usize>() {
                        last = last.max(n);
                    }
                }
            }
        }
    }
    last
}

/// صفوف صفحة السجلات من props.sacrifices، وإلا من أزرار الحذف في HTML.
pub fn sacrifice_rows(html: &str) -> Vec<SiteRow> {
    let mut rows: Vec<SiteRow> = Vec::new();
    if let Some(page) = inertia_props(html) {
        if let Some(sac) = page.get("props").and_then(|p| p.get("sacrifices")) {
            let list: Vec<Value> = if let Some(arr) = sac.as_array() {
                arr.clone()
            } else {
                sac.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default()
            };
            for row in list {
                let id = match row.get("id") {
                    Some(Value::Number(n)) => n.as_i64(),
                    Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
                    _ => None,
                };
                if let Some(id) = id {
                    let code = match row.get("code") {
                        Some(Value::String(s)) => s.clone(),
                        Some(Value::Null) | None => String::new(),
                        Some(other) => other.to_string(),
                    };
                    let names = match row.get("donors_names") {
                        Some(Value::String(s)) => s.clone(),
                        Some(Value::Null) | None => String::new(),
                        Some(other) => other.to_string(),
                    };
                    if !rows.iter().any(|r| r.id == id) {
                        rows.push(SiteRow { id, code, names });
                    }
                }
            }
        }
    }
    if rows.is_empty() {
        // احتياطي: /sacrifices/<رقم> في أزرار الحذف
        let mut rest = html;
        while let Some(at) = rest.find("/sacrifices/") {
            let tail = &rest[at + "/sacrifices/".len()..];
            let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<i64>() {
                if !rows.iter().any(|r| r.id == id) {
                    rows.push(SiteRow { id, code: String::new(), names: String::new() });
                }
            }
            rest = &tail[digits.len().min(tail.len())..];
            if rest.is_empty() {
                break;
            }
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record() -> Value {
        json!({
            "code": "AG-0912-07",
            "category": "ذبائح امه واحده",
            "coop": " coop1 ",
            "quantity": 2,
            "animal": "خروف",
            "purpose": "أضحية",
            "intention": "الوالد",
            "title": "الحاج محمد المغفور",
            "body_text": "??",
            "donors": [
                {"profession": "د.", "name": "أحمد", "gender": "ذكر", "sook": 3},
                {"profession": "أ.", "name": "سارة", "gender": "أنثى", "sook": ""}
            ]
        })
    }

    fn keys(p: &[(String, String)]) -> Vec<String> {
        p.iter().map(|(k, _)| k.clone()).collect()
    }

    #[test]
    fn payload_keys_match_python() {
        let c = SiteClient::new("u", "p");
        let p = build_payload(&record(), "TOK", &c, false).expect("payload");
        assert_eq!(
            keys(&p),
            vec![
                "_token", "code", "category", "category_id", "type", "type_id", "purpose",
                "purpose_id", "coop", "count", "on_behalf", "prayer",
                "donors[0][discrimination]", "donors[0][name]", "donors[0][gender]",
                "donors[0][quota]", "donors[1][discrimination]", "donors[1][name]",
                "donors[1][gender]"
            ]
        );
        let get = |k: &str| {
            p.iter()
                .find(|(kk, _)| kk == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        assert_eq!(get("_token"), "TOK");
        assert_eq!(get("category"), "11");
        assert_eq!(get("type"), "1");
        assert_eq!(get("purpose"), "1");
        assert_eq!(get("count"), "2");
        assert_eq!(get("coop"), " coop1 ");
        assert_eq!(get("prayer"), "");
        // المحاولة العادية من غير تجاوز فحص التكرار
        assert_eq!(get("confirm_duplicate"), "");
        assert_eq!(get("force"), "");
        assert_eq!(get("donors[0][quota]"), "3");
        assert_eq!(get("donors[0][gender]"), "1");
        assert_eq!(get("donors[1][gender]"), "2");
        // التمييز لازم يوصل بقيمته: كان بيتبعت فاضي لأن الكود بيقرا `title2`
        // والسجل بيخزن التمييز في `profession`.
        assert_eq!(get("donors[0][discrimination]"), "د.");
        assert_eq!(get("donors[1][discrimination]"), "أ.");
        assert_eq!(
            get("on_behalf"),
            "أضحية بنية الوالد عن كلا من الحاج محمد المغفور بإذن الله"
        );
    }

    #[test]
    fn duplicate_override_only_on_retry() {
        let c = SiteClient::new("u", "p");
        let p = build_payload(&record(), "TOK", &c, true).expect("payload");
        let get = |k: &str| {
            p.iter()
                .find(|(kk, _)| kk == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        assert_eq!(get("confirm_duplicate"), "1");
        assert_eq!(get("force"), "1");
        // رسالة الموقع اللي معناها «مكرر» هي اللي بتفعّل التجاوز
        assert!(is_duplicate_error("هذا السجل مكرر"));
        assert!(is_duplicate_error("Duplicate record"));
        assert!(!is_duplicate_error("الإسم مطلوب"));
    }

    #[test]
    fn old_records_with_title2_still_send_the_discrimination() {
        let c = SiteClient::new("u", "p");
        let rec = json!({
            "category": "ذبائح امه واحده",
            "animal": "خروف",
            "purpose": "عقيقة",
            "donors": [{"title2": "الحاجة", "name": "نادية", "gender": "أنثى"}]
        });
        let p = build_payload(&rec, "TOK", &c, false).expect("payload");
        let get = |k: &str| p.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone()).unwrap_or_default();
        assert_eq!(get("donors[0][discrimination]"), "الحاجة");
        assert_eq!(get("donors[0][name]"), "نادية");
    }

    #[test]
    fn a_companion_row_goes_up_with_an_empty_discrimination() {
        let c = SiteClient::new("u", "p");
        let rec = json!({
            "category": "ذبائح امه واحده",
            "animal": "خروف",
            "purpose": "عقيقة",
            "donors": [{"profession": "د.", "name": "محمد", "gender": "ذكر", "companion": "و ال بيته"}]
        });
        let p = build_payload(&rec, "TOK", &c, false).expect("payload");
        let get = |k: &str| p.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone()).unwrap_or_default();
        assert_eq!(get("donors[0][discrimination]"), "د.");
        assert_eq!(get("donors[0][name]"), "محمد");
        assert_eq!(get("donors[1][discrimination]"), "");
        assert_eq!(get("donors[1][name]"), "و ال بيته");
    }

    #[test]
    fn site_maps_come_from_options() {
        let mut c = SiteClient::new("u", "p");
        // الافتراضي: نفس أرقام الموقع النهارده
        assert_eq!(c.resolve_type_id("ماعز").as_deref(), Some("3"));
        assert_eq!(c.resolve_type_id("بقرة").as_deref(), Some("2"));
        // جدي وجمل اتشالوا من القايمة خلاص
        assert_eq!(c.resolve_type_id("جدي"), None);
        assert_eq!(c.resolve_type_id("جمل"), None);
        assert_eq!(c.resolve_purpose_id("نذر").as_deref(), Some("4"));
        // لو المستخدم عدّل الأرقام في lists.json بتوصل للعميل
        let opts = json!({
            "site_types": {"ماعز": 7, "جمل": "5", "جدي": "9"},
            "site_purposes": {"نذر": 9}
        });
        c.set_site_maps_from_options(&opts);
        assert_eq!(c.resolve_type_id("ماعز").as_deref(), Some("7"));
        // أسماء قديمة اتشالت: حتى لو موجودة في الملف بتتجاهل
        assert_eq!(c.resolve_type_id("جمل"), None);
        assert_eq!(c.resolve_type_id("جدي"), None);
        assert_eq!(c.resolve_type_id("خروف").as_deref(), Some("1")); // الناقص ياخد الافتراضي
        assert_eq!(c.resolve_purpose_id("نذر").as_deref(), Some("9"));
    }

    #[test]
    fn unmapped_animal_stops_the_upload() {
        let c = SiteClient::new("u", "p");
        let rec = json!({
            "category": "ذبائح امه واحده",
            "animal": "جمل",
            "purpose": "صدقة",
            "donors": [{"name": "أحمد", "gender": "ذكر"}]
        });
        let err = build_payload(&rec, "TOK", &c, false).expect_err("جمل مش متسجل");
        assert!(err.contains("جمل"), "{err}");
        assert!(err.contains("مش متسجل على الموقع"), "{err}");
    }

    #[test]
    fn select_options_reads_the_site_form() {
        let html = r#"<form><select name="category"><option value="11">ذبائح امه واحده</option></select>
        <select class="x" name="type"><option value="">إختر نوع</option>
        <option value="1">خروف</option><option value="2">بقرة</option><option value="3">ماعز</option></select>
        <select name="purpose"><option value="">أخرى</option><option value="2">صدقة</option></select></form>"#;
        assert_eq!(
            select_options(html, "type"),
            vec![
                ("خروف".to_string(), "1".to_string()),
                ("بقرة".to_string(), "2".to_string()),
                ("ماعز".to_string(), "3".to_string()),
            ]
        );
        assert_eq!(
            select_options(html, "purpose"),
            vec![("صدقة".to_string(), "2".to_string())]
        );
        assert!(select_options(html, "nope").is_empty());
    }

    #[test]
    fn gender_follows_hint_first() {
        let c = SiteClient::new("u", "p");
        let rec = json!({
            "category": "ذبائح امه واحده",
            "animal": "خروف",
            "purpose": "صدقة",
            "donors": [
                {"name": "زينب محمد", "gender": "", "hint": "أنثى"},
                {"name": "أحمد عبدالله", "gender": "", "hint": ""},
                {"name": "منى", "gender": "أنثى", "hint": ""}
            ]
        });
        let p = build_payload(&rec, "TOK", &c, false).expect("payload");
        let get = |k: &str| {
            p.iter()
                .find(|(kk, _)| kk == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        assert_eq!(get("donors[0][gender]"), "2");
        assert_eq!(get("donors[1][gender]"), "1");
        assert_eq!(get("donors[2][gender]"), "2");
    }

    #[test]
    fn quota_never_sent_as_sook() {
        let c = SiteClient::new("u", "p");
        let p = build_payload(&record(), "TOK", &c, false).expect("payload");
        assert!(!keys(&p).iter().any(|k| k.contains("sook")));
    }

    #[test]
    fn code_has_ltr_isolate() {
        let t = site_code_text("AG-0912-07");
        assert!(t.starts_with('\u{2066}'));
        assert!(t.ends_with('\u{2069}'));
        assert!(t.contains("\u{200E}-\u{200E}"));
        assert_eq!(norm_code(&t), "ag-0912-07");
        // الكود اللي بيتحفظ وبيتعرض بيفضل بهيئة الموقع (من غير تصغير حروف)
        assert_eq!(clean_code(&t), "AG-0912-07");
    }

    #[test]
    fn clean_code_keeps_case() {
        assert_eq!(clean_code(" AG-0912-07 "), "AG-0912-07");
        assert_eq!(clean_code("ag-0912-07"), "ag-0912-07");
        assert_eq!(clean_code("\u{2066}AG\u{200E}-\u{200E}0912\u{200E}-\u{200E}07\u{2069}"), "AG-0912-07");
        // الأرقام العربية بتتحول إنجليزي في الحالتين
        assert_eq!(clean_code("AG-٠٩١٢-٠٧"), "AG-0912-07");
        assert_eq!(norm_code("AG-0912-07"), clean_code("AG-0912-07").to_lowercase());
    }

    #[test]
    fn numbers_maps_match_python() {
        let c = SiteClient::new("u", "p");
        // أرقام الموقع النهارده: 1 خروف، 2 بقرة، 3 ماعز (جدي بتروح ماعز، جمل مش متسجل).
        assert_eq!(c.resolve_type_id("خروف").as_deref(), Some("1"));
        assert_eq!(c.resolve_type_id("بقرة").as_deref(), Some("2"));
        assert_eq!(c.resolve_type_id("ماعز").as_deref(), Some("3"));
        assert_eq!(c.resolve_type_id("جدي"), None);
        assert_eq!(c.resolve_type_id("جمل"), None);
        assert_eq!(c.resolve_type_id("حاجة غريبة"), None);
        assert_eq!(c.resolve_purpose_id("نذر").as_deref(), Some("4"));
        assert_eq!(c.resolve_purpose_id("nazr").as_deref(), Some("4"));
        assert_eq!(c.resolve_purpose_id("عقيقة").as_deref(), Some("3"));
        assert_eq!(c.resolve_category_id("مؤسسة أمة_واحدة"), "11");
    }

    #[test]
    fn rows_from_inertia_page() {
        let page = json!({
            "component": "Sacrifices/Index",
            "props": {
                "csrf_token": "ABC123",
                "sacrifices": {"data": [
                    {"id": 91, "code": "AG-0912-07", "donors_names": "أحمد، سارة"},
                    {"id": 92, "code": "AG-0912-08", "donors_names": "منى"}
                ]}
            }
        });
        let html = format!(
            "<html><div id=\"app\" data-page=\"{}\"></div></html>",
            page.to_string().replace('"', "&quot;")
        );
        assert_eq!(token_from_html(&html), "ABC123");
        let rows = sacrifice_rows(&html);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, 91);
        assert_eq!(rows[1].code, "AG-0912-08");
        assert_eq!(rows[0].names, "أحمد، سارة");
    }

    #[test]
    fn token_falls_back_to_xsrf_cookie() {
        let mut c = SiteClient::new("u", "p");
        c.store_set_cookie("XSRF-TOKEN=abc%3Ddef; path=/; secure");
        assert_eq!(c.page_token("<html></html>"), "abc=def");
        assert_eq!(
            c.page_token("<meta name=\"csrf-token\" content=\"PAGE\">"),
            "PAGE"
        );
    }

    #[test]
    fn errors_from_props() {
        let page = json!({"props": {"errors": {"code": ["الكود مكرر"], "purpose": ["مطلوب"]}}});
        let html = format!(
            "<div id=\"app\" data-page=\"{}\"></div>",
            page.to_string().replace('"', "&quot;")
        );
        let e = create_errors(&html);
        assert!(e.contains("الكود مكرر"));
        assert!(e.contains("مطلوب"));
    }

    #[test]
    fn create_action_prefers_sacrifice_form() {
        let html = r#"<form id="search" action="/search"></form><form id="create-sacrifice" action="/sacrifices"></form>"#;
        assert_eq!(create_action(html).unwrap(), "/sacrifices");
        assert_eq!(create_action(r#"<form action="/x"></form>"#).unwrap(), "/x");
    }

    #[test]
    fn row_fallback_from_delete_forms() {
        let html = r#"<form action="https://app.ommah-waheda.org/sacrifices/12" method="post"></form>"#;
        let rows = sacrifice_rows(html);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, 12);
    }

    #[test]
    fn empty_code_is_rejected_before_network() {
        let mut c = SiteClient::new("u", "p");
        let out = c.upload(&json!({"code": ""}));
        assert!(!out.ok);
        assert!(out.reason.contains("كود"));
    }
}

#[cfg(test)]
mod confirm_tests {
    use super::*;
    use serde_json::json;

    fn rows(codes: &[&str]) -> Vec<SiteRow> {
        codes
            .iter()
            .enumerate()
            .map(|(i, c)| SiteRow {
                id: i as i64 + 1,
                code: c.to_string(),
                names: String::new(),
            })
            .collect()
    }

    #[test]
    fn finds_code_on_first_page() {
        let mut fetch = |page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            assert_eq!(page, 1);
            Ok((rows(&["UW-3112-01", "UW-3112-02"]), 1))
        };
        assert_eq!(
            find_code_in_pages("UW-3112-02", 10, &mut fetch),
            Confirm::Found("UW-3112-02".to_string())
        );
    }

    /// الكود على الموقع متخزّن بعلامات اتجاه وحروف صغيرة؛ المقارنة لازم تتخطى ده.
    #[test]
    fn finds_code_whatever_the_marks_and_case() {
        let stored = "\u{2066}uw\u{200e}-\u{200e}3112\u{200e}-\u{200e}02\u{2069}";
        let mut fetch = |_page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            Ok((rows(&[stored]), 1))
        };
        assert_eq!(
            find_code_in_pages("UW-3112-02", 10, &mut fetch),
            Confirm::Found(stored.trim().to_string())
        );
    }

    #[test]
    fn walks_to_the_next_page() {
        let mut seen: Vec<usize> = Vec::new();
        let mut fetch = |page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            seen.push(page);
            Ok(match page {
                1 => (rows(&["UW-3112-01"]), 2),
                _ => (rows(&["UW-3112-02"]), 2),
            })
        };
        assert_eq!(
            find_code_in_pages("UW-3112-02", 10, &mut fetch),
            Confirm::Found("UW-3112-02".to_string())
        );
        assert_eq!(seen, vec![1, 2]);
    }

    #[test]
    fn missing_when_every_page_was_read() {
        let mut fetch = |_page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            Ok((rows(&["UW-3112-01", "UW-3112-03"]), 1))
        };
        match find_code_in_pages("UW-3112-02", 10, &mut fetch) {
            Confirm::Missing(msg) => {
                assert!(msg.contains("اتقرأ 2 صف"), "الرسالة لازم تقول عدد الصفوف: {msg}");
            }
            other => panic!("المفروض Missing مش {other:?}"),
        }
    }

    /// الجلسة وقعت أو الشبكة قطعت: مش فشل حفظ ومش نجاح.
    #[test]
    fn unconfirmed_when_the_page_cannot_be_read() {
        let mut fetch = |_page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            Err("انتهت الجلسة، سجّل الدخول إلى الموقع مرة أخرى.".to_string())
        };
        match find_code_in_pages("UW-3112-02", 10, &mut fetch) {
            Confirm::Unconfirmed(msg) => assert!(msg.contains("انتهت الجلسة")),
            other => panic!("المفروض Unconfirmed مش {other:?}"),
        }
    }

    /// صفحات أكتر من الحد: مينفعش نحكم إن السجل مش موجود.
    #[test]
    fn unconfirmed_when_there_are_more_pages_than_we_read() {
        let mut fetch = |page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            Ok((rows(&["UW-0000-01"]), page + 50))
        };
        match find_code_in_pages("UW-3112-02", 2, &mut fetch) {
            Confirm::Unconfirmed(msg) => assert!(msg.contains("أول 2 صفحة")),
            other => panic!("المفروض Unconfirmed مش {other:?}"),
        }
    }

    /// نفس شكل الصفحة الحقيقية: JSON جوه data-page="..." بعلامات &quot;
    fn page_html(props: Value) -> String {
        let page = json!({ "component": "Sacrifices/Index", "props": props });
        let attr = page.to_string().replace('"', "&quot;");
        format!("<div id=\"app\" data-page=\"{attr}\"></div>")
    }

    #[test]
    fn last_page_from_links() {
        let html = page_html(json!({
            "sacrifices": {
                "data": [],
                "meta": { "links": [
                    {"url": null, "label": "السابق", "active": false},
                    {"url": "https://app.ommah-waheda.org/sacrifices?page=1", "label": "1", "active": true},
                    {"url": "https://app.ommah-waheda.org/sacrifices?page=3", "label": "3", "active": false}
                ]}
            }
        }));
        assert_eq!(sacrifice_last_page(&html), 3);
    }

    #[test]
    fn last_page_defaults_to_one() {
        assert_eq!(sacrifice_last_page("<html><body>لا يوجد props</body></html>"), 1);
        let html = page_html(json!({ "sacrifices": { "data": [{"id": 1, "code": "UW-3112-01"}] } }));
        assert_eq!(sacrifice_last_page(&html), 1);
    }

    #[test]
    fn offline_only_when_the_request_never_left() {
        // الجهاز مش متصل / DNS فشل: الطلب ماراحش للسيرفر
        assert!(is_offline_kind(ureq::ErrorKind::Dns));
        assert!(is_offline_kind(ureq::ErrorKind::ConnectionFailed));
        // انقطاع وسط الرد (زي Unexpected EOF): ممكن يكون السجل اتحفظ
        assert!(!is_offline_kind(ureq::ErrorKind::Io));
        assert!(!is_offline_kind(ureq::ErrorKind::BadStatus));
        assert!(!is_offline_kind(ureq::ErrorKind::TooManyRedirects));
    }

    #[test]
    fn collects_every_page_once() {
        let mut seen: Vec<usize> = Vec::new();
        let mut fetch = |page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            seen.push(page);
            Ok(match page {
                1 => (rows(&["UW-3112-01", "UW-3112-02"]), 2),
                _ => (rows(&["UW-3112-02", "UW-3112-03"]), 2),
            })
        };
        let all = collect_rows_pages(10, &mut fetch).expect("pages");
        assert_eq!(seen, vec![1, 2]);
        let codes: Vec<&str> = all.iter().map(|r| r.code.as_str()).collect();
        // الصفوف بتتكرر بنفس الـid في الصفحتين، فبتتسجل مرة واحدة
        assert_eq!(codes, vec!["UW-3112-01", "UW-3112-02"]);
    }

    #[test]
    fn stops_at_the_page_limit() {
        let mut seen: Vec<usize> = Vec::new();
        let mut fetch = |page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            seen.push(page);
            Ok((rows(&["UW-3112-01"]), 50))
        };
        collect_rows_pages(3, &mut fetch).expect("pages");
        assert_eq!(seen, vec![1, 2, 3]);
    }

    #[test]
    fn filters_rows_by_code_whatever_the_marks() {
        let stored = "\u{2066}uw\u{200e}-\u{200e}3112\u{200e}-\u{200e}02\u{2069}";
        let all = rows(&[stored, "UW-3112-03"]);
        let got = filter_rows_by_codes(&all, &["UW-3112-02".to_string()]);
        assert_eq!(got.len(), 1);
        assert_eq!(norm_code(&got[0].code), norm_code("UW-3112-02"));
        assert!(filter_rows_by_codes(&all, &["UW-9999-99".to_string()]).is_empty());
        assert!(filter_rows_by_codes(&all, &[]).is_empty());
    }

    /// المسار كامل: صفحة السجلات زي ما الموقع بيرجّعها → الكود بيتلاقى.
    #[test]
    fn reads_code_from_the_records_page_props() {
        let html = page_html(json!({
            "csrf_token": "TOK",
            "sacrifices": { "data": [
                {"id": 41, "code": "\u{2066}UW\u{200e}-\u{200e}3112\u{200e}-\u{200e}02\u{2069}", "donors_names": "أحمد"}
            ]}
        }));
        let parsed = sacrifice_rows(&html);
        let mut fetch = |_page: usize| -> Result<(Vec<SiteRow>, usize), String> {
            Ok((parsed.clone(), sacrifice_last_page(&html)))
        };
        match find_code_in_pages("UW-3112-02", 10, &mut fetch) {
            // الموقع بيرجّع الكود بهيئته (بعلامات الاتجاه) — المقارنة بالنص المنضّف
            Confirm::Found(site_code) => assert_eq!(norm_code(&site_code), norm_code("UW-3112-02")),
            other => panic!("المفروض Found مش {other:?}"),
        }
    }
}
