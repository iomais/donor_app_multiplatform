// عميل موقع أمة واحدة للرفع — نفس تسلسل السكريبت القديم (login → صفحة الإنشاء
// → رفع كل سجل → حذف)، من غير أي بيانات دخول مكتوبة جوه الكود: الحساب بيجي
// من إعدادات التطبيق.
//
// الملف ده منطق خالص من غير Tauri، عشان يتحمّل اختباره لوحده.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde_json::{json, Value};

pub const SITE: &str = "https://app.ommah-waheda.org";

/// جلسة الموقع: كوكيز + توكن + رابط الإنشاء.
pub struct SiteState {
    client: reqwest::Client,
    csrf: Mutex<String>,
    xsrf: Mutex<String>,
    create_url: Mutex<String>,
    /// خرايط «الاسم → الرقم» من صفحة الإنشاء (فئات/أغراض/أنواع)
    maps: Mutex<Value>,
    pub logged_in: Mutex<bool>,
    cancel: AtomicBool,
}

impl Default for SiteState {
    fn default() -> Self {
        Self::new()
    }
}

impl SiteState {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .cookie_store(true)
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) DonorsDesktop")
            .build()
            .expect("عميل HTTP");
        Self {
            client,
            csrf: Mutex::new(String::new()),
            maps: Mutex::new(json!({})),
            xsrf: Mutex::new(String::new()),
            create_url: Mutex::new(format!("{SITE}/sacrifices")),
            logged_in: Mutex::new(false),
            cancel: AtomicBool::new(false),
        }
    }

    /// إيقاف: بيتقري بين الصفوف، فالحذف بيقف على طول مش بعد آخر صف.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    pub fn reset_cancel(&self) {
        self.cancel.store(false, Ordering::SeqCst);
    }

    fn token(&self) -> String {
        self.csrf.lock().map(|t| t.clone()).unwrap_or_default()
    }

    fn set_token(&self, t: String) {
        if let Ok(mut g) = self.csrf.lock() {
            *g = t;
        }
    }

    fn xsrf(&self) -> String {
        self.xsrf.lock().map(|t| t.clone()).unwrap_or_default()
    }

    fn set_maps(&self, m: Value) {
        if let Ok(mut g) = self.maps.lock() {
            *g = m;
        }
    }

    fn maps(&self) -> Value {
        self.maps
            .lock()
            .map(|m| m.clone())
            .unwrap_or_else(|_| json!({}))
    }

    /// بيحفظ كوكي XSRF من ردّ الموقع (لازم يتبعت في الهيدر مع كل POST).
    fn capture_cookies(&self, res: &reqwest::Response) {
        for c in res.cookies() {
            if c.name() == "XSRF-TOKEN" {
                if let Ok(mut g) = self.xsrf.lock() {
                    *g = c.value().to_string();
                }
            }
        }
    }

    fn create_url(&self) -> String {
        self.create_url
            .lock()
            .map(|u| u.clone())
            .unwrap_or_else(|_| format!("{SITE}/sacrifices"))
    }

    /// قراءة التوكن من صفحة: من props بتاعة Inertia أو من input/meta كاحتياطي.
    ///
    /// الـJSON اللي في data-page جذره الصفحة كلها (component/props/url/...)،
    /// والتوكن جوه props، فبنبص في props الأول وبعدها في الجذر — الأول كان
    /// بيبص في الجذر بس، وكان بيرجع فاضي على صفحة الدخول الحالية.
    fn token_from_html(html: &str) -> String {
        if let Some(page) = inertia_props(html) {
            let holders = [page.get("props"), Some(&page)];
            for holder in holders {
                if let Some(obj) = holder {
                    for key in ["csrf_token", "csrfToken", "_token"] {
                        if let Some(Value::String(s)) = obj.get(key) {
                            if !s.is_empty() {
                                return s.clone();
                            }
                        }
                    }
                }
            }
        }
        // احتياطي: فورم عادي أو ميتا، وكمان قراءة خام من الـHTML لو الـJSON مش مفهوم
        for pattern in [
            r#"name="_token"[^>]*value="([^"]+)""#,
            r#"value="([^"]+)"[^>]*name="_token""#,
            r#"name="csrf-token"\s+content="([^"]+)""#,
            r#"csrf_token&quot;:&quot;([^"&]+)"#,
        ] {
            if let Some(c) = first_group(html, pattern) {
                if !c.is_empty() {
                    return c;
                }
            }
        }
        String::new()
    }

    /// دخول الموقع وتجهيز التوكن ورابط الإنشاء.
    pub async fn login(&self, user: &str, pass: &str) -> Result<(), String> {
        let res = self
            .client
            .get(format!("{SITE}/login"))
            .send()
            .await
            .map_err(|e| format!("تعذر فتح صفحة الدخول: {e}"))?;
        self.capture_cookies(&res);
        let page_status = res.status().as_u16();
        let page = res.text().await.map_err(|e| e.to_string())?;
        if page_status >= 400 {
            return Err(format!("صفحة الدخول رجّعت {page_status}."));
        }
        let mut token = Self::token_from_html(&page);
        if token.is_empty() {
            return Err(format!(
                "مفيش توكن في صفحة الدخول (الحالة {page_status}، الصفحة {} حرف).",
                page.len()
            ));
        }
        self.set_token(token.clone());
        let mut last = String::new();
        // الموقع بيستقبل بيانات الدخول في خانة email (اسم المستخدم أو البريد).
        // محاولة واحدة بس، ومحاولة تانية بس لو الجلسة انتهت (419).
        for attempt in 1..=2 {
            let mut req = self
                .client
                .post(format!("{SITE}/login"))
                .header("X-Requested-With", "XMLHttpRequest")
                .header("Accept", "application/json, text/html")
                .header("Referer", format!("{SITE}/login"))
                .header("Origin", SITE);
            let xsrf = self.xsrf();
            if !xsrf.is_empty() {
                req = req.header("X-XSRF-TOKEN", url_decode(&xsrf));
            }
            let res = req
                .json(&json!({ "email": user, "password": pass, "_token": token }))
                .send()
                .await
                .map_err(|e| format!("تعذر إرسال بيانات الدخول: {e}"))?;
            self.capture_cookies(&res);
            let status = res.status().as_u16();
            let body = res.text().await.unwrap_or_default();
            if status == 419 && attempt == 1 {
                // الجلسة انتهت: نقرأ التوكن من جديد ونحاول مرة واحدة
                if let Ok(r) = self.client.get(format!("{SITE}/login")).send().await {
                    if let Ok(h) = r.text().await {
                        let t = Self::token_from_html(&h);
                        if !t.is_empty() {
                            token = t.clone();
                            self.set_token(t);
                        }
                    }
                }
                continue;
            }
            if status < 400 {
                if let Ok(mut g) = self.logged_in.lock() {
                    *g = true;
                }
                self.load_create_page().await?;
                return Ok(());
            }
            last = site_message(&body).unwrap_or_else(|| format!("الموقع رفض الدخول ({status})."));
            break;
        }
        Err(if last.is_empty() {
            "الموقع رفض الدخول.".to_string()
        } else {
            last
        })
    }

    /// قراءة صفحة الإنشاء: التوكن، رابط الفورم، والخيارات.
    pub async fn load_create_page(&self) -> Result<Value, String> {
        let res = self
            .client
            .get(format!("{SITE}/sacrifices/create"))
            .send()
            .await
            .map_err(|e| format!("تعذر فتح صفحة الإنشاء: {e}"))?;
        self.capture_cookies(&res);
        let status = res.status().as_u16();
        let html = res.text().await.map_err(|e| e.to_string())?;
        if status >= 400 {
            return Err(format!("صفحة الإنشاء رجّعت {status}."));
        }
        let token = Self::token_from_html(&html);
        if !token.is_empty() {
            self.set_token(token);
        }
        if let Some(action) = create_action(&html) {
            if let Ok(mut g) = self.create_url.lock() {
                *g = if action.starts_with("http") {
                    action
                } else {
                    format!("{SITE}{action}")
                };
            }
        }
        let props = inertia_props(&html).unwrap_or_else(|| json!({}));
        // خرايط الاسم → الرقم: الموقع بياخد الأرقام مش الأسامي
        self.set_maps(name_id_maps(&props));
        Ok(json!({
            "categories": pick_list(&props, &["categor"]),
            "purposes": pick_list(&props, &["purpose"]),
            "animals": pick_list(&props, &["animal", "type", "نوع", "حيوان"]),
        }))
    }

    /// رفع سجل واحد. بيرجّع Ok(code) أو Err(سبب).
    ///
    /// نفس تسلسل عميل البايثون اللي بيرفع فعلاً: قبل كل سجل بنقرا صفحة الإنشاء
    /// (توكن جديد + خرايط الأرقام)، والتوكن بيتبعت في الهيدر X-CSRF-TOKEN كمان،
    /// والنجاح مش أي حالة تحت 400 — لازم الموقع مايرجعناش لصفحة الإنشاء تاني.
    pub async fn upload_one(&self, record: &Value, user: &str, pass: &str) -> Result<String, String> {
        let mut attempt = 0;
        loop {
            attempt += 1;
            if let Err(e) = self.load_create_page().await {
                if attempt >= 2 {
                    return Err(format!("تعذر تجهيز صفحة الإنشاء: {e}"));
                }
                self.login(user, pass).await?;
                continue;
            }
            let token = self.token();
            let payload = build_payload(record, &token, &self.maps());
            let xsrf = self.xsrf();
            let mut req = self
                .client
                .post(self.create_url())
                .header("Referer", format!("{SITE}/sacrifices/create"))
                .header("Origin", SITE)
                .header("X-Requested-With", "XMLHttpRequest")
                .header("Accept", "application/json, text/html, */*")
                .header("X-CSRF-TOKEN", token.clone());
            if !xsrf.is_empty() {
                req = req.header("X-XSRF-TOKEN", url_decode(&xsrf));
            }
            let res = req
                .form(&payload)
                .send()
                .await
                .map_err(|e| format!("net_error: {e}"))?;
            self.capture_cookies(&res);
            let status = res.status().as_u16();
            let final_url = res.url().to_string();
            let body = res.text().await.unwrap_or_default();
            match status {
                419 if attempt <= 2 => {
                    self.login(user, pass).await?;
                    continue;
                }
                422 => return Err(format!("http_422: {}", trim_body(&body))),
                200..=302 => {
                    // الموقع لما يرفض بيرجعنا لصفحة الإنشاء أو للدخول — ده مش نجاح
                    if final_url.contains("/sacrifices/create") {
                        let why = create_errors(&body);
                        return Err(if why.is_empty() {
                            "الموقع رجّع صفحة الإنشاء تاني (السجل ماتسجلش).".to_string()
                        } else {
                            format!("الموقع رفض السجل: {why}")
                        });
                    }
                    if final_url.contains("/login") {
                        return Err("الجلسة انتهت والموقع رجّع صفحة الدخول.".to_string());
                    }
                    let why = create_errors(&body);
                    if !why.is_empty() {
                        return Err(format!("الموقع رفض السجل: {why}"));
                    }
                    if body.contains("مكرر") {
                        return Err("duplicate".into());
                    }
                    return Ok(code_of(record));
                }
                other => return Err(format!("http_{other}: {}", trim_body(&body))),
            }
        }
    }

    /// حذف الذبائح المختارة بس: بنقارن كود كل صف على الموقع بالكود اللي في
    /// التطبيق، وبعدها بنحذف الصفوف المطابقة بالـ id (زي ما الموقع نفسه بيعمل).
    /// بيلف على الصفحات (pagination) ويقف لو الدورة ماحذفتش حاجة أو اتطلب إيقاف.
    /// بيرجّع (عدد اللي اتحذف، هل اتوقف، عدد الأكواد اللي مالقاهاش على الموقع).
    pub async fn delete_codes(&self, codes: &[String]) -> Result<(usize, bool, usize), String> {
        let wanted: Vec<String> = codes.iter().map(|c| norm_code(c)).filter(|c| !c.is_empty()).collect();
        // مفيش تحديد؟ يبقى بيحذف كل اللي على الموقع، صف ورا صف (زي البايثون).
        let all = wanted.is_empty();
        let mut deleted = 0usize;
        let mut stopped = false;
        let mut done_ids: Vec<i64> = Vec::new();
        let mut done_codes: Vec<String> = Vec::new();
        for _round in 0..200 {
            if self.cancelled() {
                stopped = true;
                break;
            }
            let mut round_deleted = 0usize;
            let mut pages: Vec<String> = vec![format!("{SITE}/sacrifices")];
            let mut seen: Vec<String> = Vec::new();
            let mut idx = 0usize;
            while idx < pages.len() {
                if self.cancelled() {
                    stopped = true;
                    break;
                }
                let url = pages[idx].clone();
                idx += 1;
                if seen.contains(&url) {
                    continue;
                }
                seen.push(url.clone());
                let res = self
                    .client
                    .get(&url)
                    .send()
                    .await
                    .map_err(|e| format!("تعذر فتح صفحة السجلات: {e}"))?;
                self.capture_cookies(&res);
                if res.url().as_str().contains("/login") {
                    return Err("الجلسة انتهت، ادخل الموقع الأول من الإعدادات.".into());
                }
                let html = res.text().await.map_err(|e| e.to_string())?;
                let token = Self::token_from_html(&html);
                if !token.is_empty() {
                    self.set_token(token.clone());
                }
                let (rows, links) = sacrifice_rows(&html);
                for l in links {
                    if !seen.contains(&l) && !pages.contains(&l) {
                        pages.push(l);
                    }
                }
                for (id, code) in rows {
                    if done_ids.contains(&id) {
                        continue;
                    }
                    let key = norm_code(&code);
                    if !all && !wanted.iter().any(|w| *w == key) {
                        continue;
                    }
                    if self.cancelled() {
                        stopped = true;
                        break;
                    }
                    let res = self
                        .client
                        .post(format!("{SITE}/sacrifices/{id}"))
                        .header("Referer", format!("{SITE}/sacrifices"))
                        .header("Origin", SITE)
                        .header("X-Requested-With", "XMLHttpRequest")
                        .header("Accept", "application/json, text/html, */*")
                        .header("X-CSRF-TOKEN", token.clone())
                        .form(&[
                            ("_token", token.clone()),
                            ("_method", "DELETE".to_string()),
                        ])
                        .send()
                        .await
                        .map_err(|e| format!("تعذر حذف الصف {id}: {e}"))?;
                    if res.status().as_u16() < 400 {
                        deleted += 1;
                        round_deleted += 1;
                        done_ids.push(id);
                        if !done_codes.contains(&key) {
                            done_codes.push(key);
                        }
                    }
                }
            }
            if stopped || round_deleted == 0 {
                break;
            }
        }
        let missing = if all {
            0
        } else {
            wanted.iter().filter(|w| !done_codes.contains(*w)).count()
        };
        Ok((deleted, stopped, missing))
    }

    /// ملف الطباعة بتاع الموقع نفسه: بيفتح صفحة المعاينة بكل الذبائح اللي في الصفحة
    /// ويرجّع اللي الموقع رجّعه (PDF أو HTML) + عدد الذبائح.
    pub async fn print_preview(&self) -> Result<(Vec<u8>, bool, usize), String> {
        let res = self
            .client
            .get(format!("{SITE}/sacrifices"))
            .send()
            .await
            .map_err(|e| format!("تعذر فتح صفحة السجلات: {e}"))?;
        self.capture_cookies(&res);
        if res.url().as_str().contains("/login") {
            return Err("الجلسة انتهت، ادخل الموقع الأول من الإعدادات.".into());
        }
        let html = res.text().await.map_err(|e| e.to_string())?;
        // الموقع نفسه بيبعت أكواد السجلات (codes)، وبنسيب ids كمان للاحتياط.
        let (rows, _links) = sacrifice_rows(&html);
        let ids: Vec<i64> = if rows.is_empty() {
            collect_ids(&html)
        } else {
            rows.iter().map(|(i, _)| *i).collect()
        };
        if ids.is_empty() {
            return Err("مفيش ذبائح في الصفحة عشان تتحمّل.".into());
        }
        let mut query: Vec<String> = Vec::new();
        for (_, code) in &rows {
            if !code.trim().is_empty() {
                query.push(format!("codes[]={}", pct(code)));
            }
        }
        for i in &ids {
            query.push(format!("ids[]={i}"));
        }
        let url = format!("{SITE}/sacrifices/preview?{}", query.join("&"));
        let res = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("تعذر تحميل المعاينة: {e}"))?;
        self.capture_cookies(&res);
        let status = res.status().as_u16();
        let final_url = res.url().to_string();
        let ctype = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();
        let bytes = res.bytes().await.map_err(|e| e.to_string())?.to_vec();
        if status >= 400 || final_url.contains("/login") || bytes.len() < 200 {
            return Err(format!("تعذر تحميل المعاينة (الحالة {status})."));
        }
        let is_pdf = bytes.starts_with(b"%PDF") || ctype.contains("pdf");
        Ok((bytes, is_pdf, ids.len()))
    }
}

// ------------------------------------------------------------------ مساعدات

fn code_of(record: &Value) -> String {
    record
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

/// رسالة الخطأ اللي الموقع رجّعها في الرد (JSON) لو موجودة، عشان تتعرض للمستخدم زي ما هي.
fn site_message(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    let m = v.get("message").and_then(|x| x.as_str())?.trim().to_string();
    if m.is_empty() {
        None
    } else {
        Some(m)
    }
}

fn trim_body(body: &str) -> String {
    let flat: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.chars().take(300).collect()
}

/// نص الكود زي ما الموقع بيستقبله: معزول باتجاه صريح عشان الشرطات متتقلبش.
pub fn site_code_text(code: &str) -> String {
    let mut out = String::from("\u{2066}");
    for (i, ch) in code.chars().enumerate() {
        if i > 0 && ch == '-' {
            out.push('\u{200E}');
            out.push('-');
            out.push('\u{200E}');
        } else {
            out.push(ch);
        }
    }
    out.push('\u{2069}');
    out
}

/// نص "عن كلا من" زي السكريبت القديم.
pub fn on_behalf_text(record: &Value) -> String {
    let s = |k: &str| {
        record
            .get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let purpose = s("purpose");
    let intention = s("intention");
    let title1 = s("title1");
    let donors = record
        .get("donors")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let mut parts: Vec<String> = Vec::new();
    if purpose == "أضحية" {
        parts.push("أضحية".into());
    } else if !purpose.is_empty() {
        parts.push(format!("{purpose} بالاطعام"));
    }
    if !intention.is_empty() {
        parts.push(format!("بنية {intention}"));
    }
    parts.push(if donors > 1 { "عن كلا من".into() } else { "عن".into() });
    if !title1.is_empty() {
        parts.push(title1.clone());
    }
    let mut text = parts.join(" ");
    if title1.contains("المغفور") {
        text.push_str(" بإذن الله");
    }
    text
}

fn gender_code(g: &str) -> String {
    if g.trim() == "ذكر" || g.trim() == "m" || g.trim() == "male" {
        "1".to_string()
    } else {
        "2".to_string()
    }
}

/// بناء الحقول اللي بتتبعت للموقع (نفس ترتيب السكريبت القديم).
/// الفئة والغرض والنوع بيتبعتوا **أرقام** زي عميل البايثون، مش أسامي.
pub fn build_payload(record: &Value, token: &str, maps: &Value) -> Vec<(String, String)> {
    let s = |k: &str| {
        record
            .get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let id_of = |kind: &str, name: &str| -> String {
        maps.get(kind)
            .and_then(|v| v.get(name))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let mut p: Vec<(String, String)> = Vec::new();
    let cat = s("category");
    let purpose = s("purpose");
    let animal = s("animal");
    let body = s("body_text");
    // الرقم من صفحة الإنشاء، ولو مش موجود نرجع لخرايط البايثون
    // اسم الفئة القديم بيتحول لاسم الفئة الحالي زي عميل البايثون
    let cat_key = if cat == "مؤسسة أمة_واحدة" {
        "ذبائح امه واحده".to_string()
    } else {
        cat.clone()
    };
    let mut cat_id = id_of("categories", &cat_key);
    if cat_id.is_empty() {
        // مطابقة تقريبية: الاسم جوه اسم أو العكس
        if let Some(m) = maps.get("categories").and_then(|v| v.as_object()) {
            for (k, v) in m.iter() {
                if let Some(id) = v.as_str() {
                    if !cat_key.is_empty() && (k.contains(&cat_key) || cat_key.contains(k.as_str())) {
                        cat_id = id.to_string();
                        break;
                    }
                }
            }
        }
    }
    if cat_id.is_empty() {
        cat_id = "11".to_string();
    }
    let mut type_id = id_of("animals", &animal);
    if type_id.is_empty() {
        type_id = animal_id_fallback(&animal).to_string();
    }
    let mut purpose_id = id_of("purposes", &purpose);
    if purpose_id.is_empty() {
        purpose_id = purpose_id_fallback(&purpose).to_string();
    }
    p.push(("_token".into(), token.into()));
    p.push(("code".into(), site_code_text(&s("code"))));
    p.push(("category".into(), cat_id.clone()));
    p.push(("category_id".into(), cat_id));
    p.push(("type".into(), type_id.clone()));
    p.push(("type_id".into(), type_id));
    p.push(("purpose".into(), purpose_id.clone()));
    p.push(("purpose_id".into(), purpose_id));
    p.push(("coop".into(), s("coop")));
    p.push(("count".into(), s("quantity")));
    p.push(("on_behalf".into(), on_behalf_text(record)));
    p.push((
        "prayer".into(),
        if body == "??" { String::new() } else { body },
    ));
    p.push(("confirm_duplicate".into(), "1".into()));
    p.push(("force".into(), "1".into()));
    if let Some(donors) = record.get("donors").and_then(|v| v.as_array()) {
        for (i, d) in donors.iter().enumerate() {
            let g = |k: &str| {
                d.get(k)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string()
            };
            p.push((format!("donors[{i}][discrimination]"), g("title2")));
            p.push((format!("donors[{i}][name]"), g("name")));
            p.push((format!("donors[{i}][gender]"), gender_code(&g("gender"))));
            let sook = g("sook");
            if !sook.is_empty() {
                p.push((format!("donors[{i}][quota]"), sook));
            }
        }
    }
    p
}

/// رابط الـPOST بتاع الفورم: بنفضّل فورم الإنشاء، ولو مالوش action نرجع للمسار الافتراضي.
fn create_action(html: &str) -> Option<String> {
    let re = regex::Regex::new(r"<form([^>]*)>").ok()?;
    let mut first: Option<String> = None;
    for c in re.captures_iter(html) {
        let attrs = c.get(1).map(|m| m.as_str()).unwrap_or("");
        let action = match first_group(attrs, r#"action="([^"]+)""#) {
            Some(a) => a,
            None => continue,
        };
        let low = attrs.to_lowercase();
        if low.contains("sacrifice") || low.contains("create") {
            return Some(action);
        }
        if first.is_none() {
            first = Some(action);
        }
    }
    first
}

/// رقم النوع من غير صفحة الموقع (نفس خرايط عميل البايثون).
fn animal_id_fallback(name: &str) -> &'static str {
    match name.trim() {
        "خروف" => "1",
        "جدي" | "ماعز" => "2",
        "بقرة" => "3",
        "جمل" => "4",
        _ => "1",
    }
}

/// رقم الغرض من غير صفحة الموقع.
fn purpose_id_fallback(name: &str) -> &'static str {
    match name.trim() {
        "أضحية" => "1",
        "صدقة" => "2",
        "عقيقة" => "3",
        "نذر" => "4",
        _ => "1",
    }
}

/// خرايط «الاسم → الرقم» من props صفحة الإنشاء (فئات، purposeOptions، الأنواع).
fn name_id_maps(page: &Value) -> Value {
    // data-page جذره الصفحة، والخيارات جوه props (بنقبل الاتنين)
    let props = page.get("props").unwrap_or(page);
    let mut categories = serde_json::Map::new();
    let mut purposes = serde_json::Map::new();
    let mut animals = serde_json::Map::new();

    fn id_text(v: &Value) -> String {
        match v {
            Value::String(s) => s.trim().to_string(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        }
    }

    fn collect(val: &Value, out: &mut serde_json::Map<String, Value>) {
        match val {
            Value::Array(items) => {
                for item in items {
                    if let Some(obj) = item.as_object() {
                        let name = obj
                            .get("name")
                            .or_else(|| obj.get("label"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        let id = obj
                            .get("id")
                            .or_else(|| obj.get("value"))
                            .map(id_text)
                            .unwrap_or_default();
                        if !name.is_empty() && !id.is_empty() {
                            out.insert(name, Value::String(id));
                        }
                    }
                }
            }
            // {"1": "udhiyah", "2": "sadaqah"}
            Value::Object(map) => {
                for (k, v) in map {
                    if let Some(slug) = v.as_str() {
                        let slug = slug.trim();
                        let key = k.trim();
                        if !slug.is_empty() && !key.is_empty() {
                            out.insert(slug.to_string(), Value::String(key.to_string()));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if let Some(list) = props.get("categories") {
        collect(list, &mut categories);
    }
    if let Some(list) = props.get("purposeOptions") {
        collect(list, &mut purposes);
    }
    if let Some(map) = props.as_object() {
        for (k, val) in map {
            let kl = k.to_lowercase();
            if ["type", "animal", "نوع", "حيوان"]
                .iter()
                .any(|n| kl.contains(*n))
            {
                collect(val, &mut animals);
            }
        }
    }
    json!({
        "categories": Value::Object(categories),
        "purposes": Value::Object(purposes),
        "animals": Value::Object(animals),
    })
}

/// رسائل الأخطاء من صفحة Inertia بعد ما الموقع يرفض السجل (props.errors).
fn create_errors(body: &str) -> String {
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
            Value::String(s) => {
                if !s.trim().is_empty() {
                    out.push(s.trim().to_string());
                }
            }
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

fn first_group(text: &str, pattern: &str) -> Option<String> {
    let re = regex::Regex::new(pattern).ok()?;
    re.captures(text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v as char);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}


/// JSON بتاع صفحة Inertia (data-page) بعد فك ترميز HTML.
pub fn inertia_props(html: &str) -> Option<Value> {
    let raw = first_group(html, r#"data-page="([^"]*)""#)?;
    let decoded = html_unescape(&raw);
    serde_json::from_str::<Value>(&decoded).ok()
}

fn html_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// بيدور في props على قائمة عناصر فيها id واسم، ويرجّعها بشكل موحّد.
fn pick_list(props: &Value, keys: &[&str]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    fn walk(v: &Value, keys: &[&str], out: &mut Vec<Value>, depth: usize) {
        if depth > 6 {
            return;
        }
        match v {
            Value::Object(map) => {
                for (k, val) in map {
                    let kl = k.to_lowercase();
                    if keys.iter().any(|needle| kl.contains(needle)) {
                        if let Value::Array(items) = val {
                            for item in items {
                                if let Some(obj) = item.as_object() {
                                    let id = obj
                                        .get("id")
                                        .or_else(|| obj.get("value"))
                                        .cloned()
                                        .unwrap_or(Value::Null);
                                    let name = obj
                                        .get("name")
                                        .or_else(|| obj.get("label"))
                                        .or_else(|| obj.get("title"))
                                        .cloned()
                                        .unwrap_or(Value::Null);
                                    if !name.is_null() {
                                        out.push(json!({"id": id, "name": name}));
                                    }
                                } else if let Some(s) = item.as_str() {
                                    out.push(json!({"id": s, "name": s}));
                                }
                            }
                        }
                    }
                    walk(val, keys, out, depth + 1);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, keys, out, depth + 1);
                }
            }
            _ => {}
        }
    }
    walk(props, keys, &mut out, 0);
    // شيل التكرار
    let mut seen = HashMap::new();
    out.retain(|v| {
        let key = v.to_string();
        if seen.contains_key(&key) {
            false
        } else {
            seen.insert(key, true);
            true
        }
    });
    out
}

/// كود للمقارنة: من غير مسافات ولا محارف اتجاه، والأرقام العربية بتتحوّل إنجليزية.
pub fn norm_code(s: &str) -> String {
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
    out.to_lowercase()
}

/// صفوف صفحة السجلات على الموقع: (id, code) لكل صف + لينكات الترقيم.
pub fn sacrifice_rows(html: &str) -> (Vec<(i64, String)>, Vec<String>) {
    let mut rows: Vec<(i64, String)> = Vec::new();
    let mut links: Vec<String> = Vec::new();
    if let Some(props) = inertia_props(html) {
        if let Some(sac) = props.get("sacrifices") {
            let list: Vec<Value> = if let Some(arr) = sac.as_array() {
                arr.clone()
            } else {
                sac.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default()
            };
            for row in list {
                let id = row.get("id").and_then(|v| v.as_i64());
                let code = match row.get("code") {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Null) | None => String::new(),
                    Some(other) => other.to_string(),
                };
                if let Some(id) = id {
                    rows.push((id, code));
                }
            }
            let meta_links = sac
                .get("meta")
                .and_then(|m| m.get("links"))
                .or_else(|| sac.get("links"))
                .and_then(|l| l.as_array())
                .cloned()
                .unwrap_or_default();
            for l in meta_links {
                if let Some(u) = l.get("url").and_then(|v| v.as_str()) {
                    if u.contains("/sacrifices") && !links.iter().any(|x| x == u) {
                        links.push(u.to_string());
                    }
                }
            }
        }
    }
    (rows, links)
}

/// ترميز قيمة للينك (UTF-8) عشان الأكواد اللي فيها محارف اتجاه تتبعت صح.
fn pct(s: &str) -> String {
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

/// أرقام صفوف السجلات من صفحة الموقع (من props أو من روابط النماذج).
pub fn collect_ids(html: &str) -> Vec<i64> {
    let mut ids: Vec<i64> = Vec::new();
    if let Some(props) = inertia_props(html) {
        fn walk(v: &Value, ids: &mut Vec<i64>, depth: usize) {
            if depth > 8 {
                return;
            }
            match v {
                Value::Array(items) => {
                    for item in items {
                        walk(item, ids, depth + 1);
                    }
                }
                Value::Object(map) => {
                    if let Some(Value::Number(n)) = map.get("id") {
                        if let Some(i) = n.as_i64() {
                            ids.push(i);
                        }
                    }
                    for val in map.values() {
                        walk(val, ids, depth + 1);
                    }
                }
                _ => {}
            }
        }
        walk(&props, &mut ids, 0);
    }
    if ids.is_empty() {
        if let Ok(re) = regex::Regex::new(r#"/sacrifices/(\d+)"#) {
            for c in re.captures_iter(html) {
                if let Ok(i) = c[1].parse::<i64>() {
                    ids.push(i);
                }
            }
        }
    }
    ids.sort_unstable();
    ids.dedup();
    ids
}
