//! الموقع (API) — ده بقى غلاف رفيع حوالين `donor_core::site`، عشان سطح المكتب
//! وأندرويد يشتغلوا بنفس الكود بالحرف (نفس الحقول والهيدرات وتسلسل البايثون).
//!
//! مفيش أي منطق موقع هنا: التوكن، الخرايط، الرفع، الحذف، التحميل — كله في الكور.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use donor_core::site::SiteClient;
use serde_json::Value;

pub use donor_core::site::{clean_code, norm_code, on_behalf_text, site_code_text, SITE};

/// الجلسة المحفوظة: كوكيز + توكن، عشان التطبيق يفتح وهو داخل.
const SESSION_FILE: &str = "site_session.json";

fn session_path(dir: &PathBuf) -> PathBuf {
    dir.join(SESSION_FILE)
}

fn read_session(dir: &PathBuf) -> Option<Value> {
    let text = std::fs::read_to_string(session_path(dir)).ok()?;
    serde_json::from_str::<Value>(&text).ok()
}

fn write_session(dir: &PathBuf, snap: &Value) {
    let path = session_path(dir);
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_vec_pretty(snap).unwrap_or_default();
    if std::fs::write(&tmp, body).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// جلسة واحدة: الحساب الحالي + عميل الموقع (لو اتعمل).
struct Session {
    user: String,
    pass: String,
    client: Option<SiteClient>,
}

/// حالة الموقع في التطبيق: جلسة + علم إيقاف بيتقري من الواجهة.
pub struct SiteState {
    session: Arc<Mutex<Session>>,
    cancel: Arc<AtomicBool>,
    dir: PathBuf,
}

impl Default for SiteState {
    fn default() -> Self {
        Self::new(PathBuf::from("."))
    }
}

impl SiteState {
    /// `dir` = مجلد البيانات (نفس اللي فيه code_counters.json و lists.json).
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        SiteState {
            dir: dir.into(),
            session: Arc::new(Mutex::new(Session {
                user: String::new(),
                pass: String::new(),
                client: None,
            })),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    pub fn reset_cancel(&self) {
        self.cancel.store(false, Ordering::SeqCst);
    }

    /// مولّد كود من عدادات التطبيق (زي make_code بتاع البايثون).
    fn code_generator(&self) -> Arc<dyn Fn(&Value) -> String + Send + Sync> {
        let dir = self.dir.clone();
        Arc::new(move |record: &Value| {
            let codes = donor_core::codes::Codes::new(&dir);
            let options = donor_core::Store::new(&dir)
                .load_options()
                .unwrap_or_else(|_| serde_json::json!({}));
            donor_core::codes::make_code(&codes, record, &HashSet::new(), None, true, &options)
        })
    }

    /// الحساب الحالي (لو المستخدم دخل قبل كده).
    fn creds(&self) -> Result<(String, String), String> {
        let guard = self.session.lock().map_err(|e| e.to_string())?;
        Ok((guard.user.clone(), guard.pass.clone()))
    }

    /// بينفّذ عملية على عميل الموقع في ثريد منفصل (الشبكة متجمّدش الواجهة).
    async fn run<T, F>(&self, user: &str, pass: &str, f: F) -> Result<T, String>
    where
        T: Send + 'static,
        F: FnOnce(&mut SiteClient) -> Result<T, String> + Send + 'static,
    {
        let session = self.session.clone();
        let cancel = self.cancel.clone();
        let gen = self.code_generator();
        let dir = self.dir.clone();
        let user = user.to_string();
        let pass = pass.to_string();
        tauri::async_runtime::spawn_blocking(move || {
            let mut guard = session.lock().map_err(|e| e.to_string())?;
            if guard.client.is_none() || guard.user != user || guard.pass != pass {
                let mut client = SiteClient::new(&user, &pass);
                // أرقام الأنواع والأغراض من lists.json — المصدر الواحد
                let opts = donor_core::Store::new(&dir)
                    .load_options()
                    .unwrap_or_else(|_| serde_json::json!({}));
                client.set_site_maps_from_options(&opts);
                // جلسة محفوظة لنفس الحساب: بندخل بيها على طول
                if let Some(snap) = read_session(&dir) {
                    let same = snap.get("user").and_then(|x| x.as_str()).unwrap_or("") == user;
                    if same {
                        client.restore_session(&snap);
                    }
                }
                client.set_cancel_flag(cancel);
                client.set_code_generator(gen);
                guard.user = user;
                guard.pass = pass;
                guard.client = Some(client);
            }
            let client = match guard.client.as_mut() {
                Some(c) => c,
                None => return Err("عميل الموقع غير جاهز.".to_string()),
            };
            f(client)
        })
        .await
        .map_err(|e| e.to_string())?
    }

    /// دخول الموقع بحساب المستخدم.
    pub async fn login(&self, user: &str, pass: &str) -> Result<(), String> {
        self.reset_cancel();
        let dir = self.dir.clone();
        self.run(user, pass, move |client| {
            client.reset_cancel();
            client.login()?;
            // بنحفظ الجلسة بعد الدخول عشان التطبيق يفتح وهو داخل
            write_session(&dir, &client.session_snapshot());
            Ok(())
        })
        .await
    }

    /// تركيب كوكيز جلسة جاية من بروفايل المتصفح (بعد ما المستخدم يعدّي التحقق).
    /// بتتحفظ في site_session.json زي الدخول العادي، فالرفع بالـAPI يبقى شغال
    /// من غير متصفح ومن غير تحقق تاني.
    pub async fn adopt_cookies(
        &self,
        user: &str,
        pass: &str,
        cookies: Vec<(String, String)>,
    ) -> Result<usize, String> {
        let dir = self.dir.clone();
        let count = cookies.len();
        self.run(user, pass, move |client| {
            client.set_cookies(cookies);
            if !client.session_alive() {
                return Err("الكوكيز اتقرأت لكن الموقع لسه بيرجّع صفحة الدخول — جرّب التحقق تاني."
                    .to_string());
            }
            write_session(&dir, &client.session_snapshot());
            Ok(count)
        })
        .await
    }

    /// بداية دفعة رفع جديدة: بنسمح بمحاولة دخول واحدة جديدة بدل ما نحبس
    /// خطأ الدفعة اللي فاتت.
    pub fn begin_batch(&self) -> Result<(), String> {
        let mut guard = self.session.lock().map_err(|e| e.to_string())?;
        if let Some(c) = guard.client.as_mut() {
            c.reset_login();
        }
        Ok(())
    }

    /// استرجاع الجلسة المحفوظة عند فتح التطبيق. بيرجّع true لو لسه شغالة.
    pub async fn restore(&self) -> Result<bool, String> {
        let snap = match read_session(&self.dir) {
            Some(v) => v,
            None => return Ok(false),
        };
        let user = snap.get("user").and_then(|x| x.as_str()).unwrap_or("").to_string();
        if user.is_empty() {
            return Ok(false);
        }
        let dir = self.dir.clone();
        let options = donor_core::Store::new(&dir)
            .load_options()
            .unwrap_or_else(|_| serde_json::json!({}));
        let pass = options.get("site_pass").and_then(|x| x.as_str()).unwrap_or("").to_string();
        self.run(&user, &pass, move |client| {
            if !client.restore_session(&snap) {
                return Ok(false);
            }
            if client.session_alive() {
                return Ok(true);
            }
            // الموقع رفض الجلسة: بنمسحها وبنطلب دخول تاني
            client.forget_session();
            let _ = std::fs::remove_file(session_path(&dir));
            Ok(false)
        })
        .await
    }

    /// إلغاء الاتصال: مسح الجلسة المحفوظة والعميل.
    pub fn logout(&self) -> Result<(), String> {
        let mut guard = self.session.lock().map_err(|e| e.to_string())?;
        guard.client = None;
        guard.user = String::new();
        guard.pass = String::new();
        let _ = std::fs::remove_file(session_path(&self.dir));
        Ok(())
    }

    /// خيارات صفحة الإنشاء (فئات، أغراض، أنواع) — للمراجعة قبل الرفع.
    pub async fn load_create_page(&self) -> Result<Value, String> {
        let (user, pass) = self.creds()?;
        self.run(&user, &pass, |client| client.load_create_page())
            .await
    }

    /// رفع سجل واحد. بيرجّع الكود اللي اتخزن على الموقع.
    pub async fn upload_one(&self, record: &Value, user: &str, pass: &str) -> Result<String, String> {
        let record = record.clone();
        let dir = self.dir.clone();
        self.run(user, pass, move |client| {
            let out = client.upload(&record);
            if out.ok {
                // الدخول اللي بيحصل جوّه الرفع بيتحفظ زي دخول شاشة الإعدادات،
                // عشان شاشة الحساب تفضل «متصل» من غير ما يدخل تاني.
                write_session(&dir, &client.session_snapshot());
                Ok(out.code)
            } else {
                Err(out.reason)
            }
        })
        .await
    }

    /// فيه بيانات حساب محفوظة (يوزر + باسورد)؟ الشاشة بتعتمد عليها عشان تعرض
    /// «متصل» حتى لو مفيش ملف جلسة، لأن الرفع بيدخل لوحده بالبيانات دي.
    pub fn has_credentials(&self) -> bool {
        let opts = donor_core::Store::new(&self.dir)
            .load_options()
            .unwrap_or_else(|_| serde_json::json!({}));
        let user = opts.get("site_user").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        let pass = opts.get("site_pass").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        !user.is_empty() && !pass.is_empty()
    }

    /// المستخدم عمل «تسجيل خروج»؟ العلامة محفوظة في الخيارات (البيانات نفسها
    /// بتفضل)، فمفيش دخول تلقائي في الرفع لحد ما يسجّل دخول بنفسه.
    pub fn is_signed_out(&self) -> bool {
        let opts = donor_core::Store::new(&self.dir)
            .load_options()
            .unwrap_or_else(|_| serde_json::json!({}));
        opts.get("site_signed_out").and_then(|x| x.as_bool()).unwrap_or(false)
    }

    /// حذف السجلات المختارة (فاضي = كل اللي على الموقع).
    /// بيرجّع (اتحذف، اتوقف، مش موجود).
    /// حذف بالأكواد (فاضي = كل اللي على الموقع) ->
    /// {"deleted","failed","stopped","missing","rows","failed_rows"}
    pub async fn delete_codes(&self, codes: &[String]) -> Result<Value, String> {
        let codes = codes.to_vec();
        let (user, pass) = self.creds()?;
        self.run(&user, &pass, move |client| {
            client.reset_cancel();
            let out = client.delete_by_codes(&codes)?;
            let rows = |list: &[donor_core::site::SiteRow]| -> Value {
                serde_json::json!(list
                    .iter()
                    .map(|r| serde_json::json!({"id": r.id, "code": r.code, "names": r.names}))
                    .collect::<Vec<_>>())
            };
            Ok(serde_json::json!({
                "deleted": out.deleted,
                "failed": out.failed,
                "stopped": out.stopped,
                "missing": out.missing,
                "rows": rows(&out.deleted_rows),
                "failed_rows": rows(&out.failed_rows),
            }))
        })
        .await
    }

    /// قراءة سجلات الموقع (كود + أسماء) — قراءة بس، من غير أي كتابة أو حذف.
    pub async fn list_rows(&self) -> Result<Value, String> {
        let (user, pass) = self.creds()?;
        self.run(&user, &pass, move |client| {
            let (rows, _token) = client.page_rows()?;
            Ok(serde_json::json!(rows
                .iter()
                .map(|r| serde_json::json!({"id": r.id, "code": r.code, "names": r.names}))
                .collect::<Vec<_>>()))
        })
        .await
    }

    /// ملف الطباعة من الموقع (نفس `/sacrifices/preview?ids[]=...`).
    /// لينك صفحة المعاينة + عدد الصفوف (الطباعة بتحصل في المتصفح).
    /// `codes` فاضية = كل اليوم، وغير كده السجلات المختارة بس.
    #[allow(dead_code)]
    pub async fn print_url(&self, codes: &[String]) -> Result<(String, usize), String> {
        let (user, pass) = self.creds()?;
        let codes = codes.to_vec();
        self.run(&user, &pass, move |client| client.print_preview_url_for(&codes))
            .await
    }

    #[allow(dead_code)]
    pub async fn print_preview(&self) -> Result<(Vec<u8>, bool, usize), String> {
        let (user, pass) = self.creds()?;
        self.run(&user, &pass, |client| client.print_download()).await
    }
}
