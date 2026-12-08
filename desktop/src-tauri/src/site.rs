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

pub use donor_core::site::{norm_code, on_behalf_text, site_code_text, SITE};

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
    /// `dir` = مجلد البيانات (نفس اللي فيه code_counters.json و options.json).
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
        let user = user.to_string();
        let pass = pass.to_string();
        tauri::async_runtime::spawn_blocking(move || {
            let mut guard = session.lock().map_err(|e| e.to_string())?;
            if guard.client.is_none() || guard.user != user || guard.pass != pass {
                let mut client = SiteClient::new(&user, &pass);
                client.set_cancel_flag(cancel);
                client.set_code_generator(gen);
                guard.user = user;
                guard.pass = pass;
                guard.client = Some(client);
            }
            let client = match guard.client.as_mut() {
                Some(c) => c,
                None => return Err("عميل الموقع مش جاهز.".to_string()),
            };
            f(client)
        })
        .await
        .map_err(|e| e.to_string())?
    }

    /// دخول الموقع بحساب المستخدم.
    pub async fn login(&self, user: &str, pass: &str) -> Result<(), String> {
        self.reset_cancel();
        self.run(user, pass, |client| {
            client.reset_cancel();
            client.login()
        })
        .await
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
        self.run(user, pass, move |client| {
            let out = client.upload(&record);
            if out.ok {
                Ok(out.code)
            } else {
                Err(out.reason)
            }
        })
        .await
    }

    /// حذف السجلات المختارة (فاضي = كل اللي على الموقع).
    /// بيرجّع (اتحذف، اتوقف، مش موجود).
    pub async fn delete_codes(&self, codes: &[String]) -> Result<(usize, bool, usize), String> {
        let codes = codes.to_vec();
        let (user, pass) = self.creds()?;
        self.run(&user, &pass, move |client| {
            client.reset_cancel();
            let out = client.delete_by_codes(&codes)?;
            Ok((out.deleted, out.stopped, out.missing))
        })
        .await
    }

    /// ملف الطباعة من الموقع (نفس `/sacrifices/preview?ids[]=...`).
    pub async fn print_preview(&self) -> Result<(Vec<u8>, bool, usize), String> {
        let (user, pass) = self.creds()?;
        self.run(&user, &pass, |client| client.print_download()).await
    }
}
