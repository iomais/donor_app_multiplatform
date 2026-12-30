// محرّك المتصفح: بيشغّل كروم أو إيدج اللي على الجهاز نفسه (من غير Playwright
// ومن غير بايثون) وبيسوقه على بروتوكول CDP. لما يكون «العمل في الخلفية»
// متعّلّم بيشتغل headless، وغير كده بيبان عادي.
//
// التعبئة نفسها بتتم بسكربت جوه الصفحة (browser_fill.js) عشان تلمس نفس
// عناصر الفورم اللي المستخدم بيشوفها، مش حقول HTTP مصطنعة.

use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

pub const SITE: &str = "https://app.ommah-waheda.org";

/// عنوان الموقع. DONORS_SITE بيسمح بتجربة المحرك على سيرفر محلي وقت التطوير.
pub fn site() -> String {
    std::env::var("DONORS_SITE").unwrap_or_else(|_| SITE.to_string())
}

const FILL_JS: &str = include_str!("browser_fill.js");

/// بيشتغل في كل صفحة بيفتحها المتصفح بتاع البرنامج: بيمنع قائمة الكليك يمين
/// وتحديد النص، إلا في خانات الكتابة والتعديل.
const NATIVE_GUARD_JS: &str = r#"
(() => {
  const sel = 'textarea, input:not([type=checkbox]):not([type=radio]):not([type=button]):not([type=submit]):not([type=reset]), [contenteditable=""], [contenteditable="true"]';
  const editable = (t) => {
    const el = t && t.nodeType === 1 ? t : (t && t.parentElement);
    return !!(el && el.closest && el.closest(sel));
  };
  addEventListener('contextmenu', (e) => { if (!editable(e.target)) e.preventDefault(); }, true);
  addEventListener('selectstart', (e) => { if (!editable(e.target)) e.preventDefault(); }, true);
  addEventListener('dragstart', (e) => { if (!editable(e.target)) e.preventDefault(); }, true);
  const st = document.createElement('style');
  st.textContent = 'html,body{-webkit-user-select:none;user-select:none}' +
    'textarea,input,[contenteditable]{-webkit-user-select:text;user-select:text}';
  if (document.head) document.head.appendChild(st);
  else document.addEventListener('DOMContentLoaded', () => { if (document.head) document.head.appendChild(st); });
})();
"#;


pub struct BrowserState {
    inner: Mutex<Option<Browser>>,
    cancel: AtomicBool,
    /// مجلد بيانات التطبيق: جواه بروفايل المتصفح اللي بيحفظ الدخول.
    dir: PathBuf,
}

impl Default for BrowserState {
    fn default() -> Self {
        Self::new(PathBuf::from("."))
    }
}

impl BrowserState {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            inner: Mutex::new(None),
            cancel: AtomicBool::new(false),
            dir: dir.into(),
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

    pub fn running(&self) -> bool {
        self.inner.lock().map(|g| g.is_some()).unwrap_or(false)
    }

    /// يشغّل المتصفح ويسجّل الدخول لو لسه شغال بنفس الوضع.
    pub fn ensure(&self, headless: bool, user: &str, pass: &str) -> Result<String, String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        if let Some(b) = guard.as_mut() {
            if b.headless == headless && b.alive() {
                return Ok(format!("المتصفح يعمل على المنفذ {}.", b.port));
            }
        }
        if let Some(mut old) = guard.take() {
            old.shutdown();
        }
        // بروفايل ثابت في مجلد بيانات التطبيق: كوكيز الموقع بتفضل بعد ما
        // التطبيق يتقفل ويتفتح تاني.
        let profile = self.dir.join("browser-profile");
        let mut b = Browser::launch_at(headless, Some(profile))?;
        let info = b.login(user, pass)?;
        let port = b.port;
        *guard = Some(b);
        Ok(format!("تم تشغيل المتصفح ({}) على المنفذ {port} — {info}",
            if headless { "في الخلفية" } else { "ظاهر" }))
    }

    /// يفتح متصفح ظاهر مرة واحدة عشان المستخدم يعدّي تحقق الموقع بإيده،
    /// وبعدها بيسجّل الدخول ويرجّع كوكيز الموقع عشان تتحفظ للـAPI.
    /// البروفايل ثابت في مجلد بيانات التطبيق، فالتحقق بيتحفظ فيه
    /// والمرات الجاية بتعدّي لوحدها.
    pub fn verify_and_collect(
        &self,
        user: &str,
        pass: &str,
        timeout_secs: u64,
    ) -> Result<Vec<(String, String)>, String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        if let Some(mut old) = guard.take() {
            old.shutdown();
        }
        let profile = self.dir.join("browser-profile");
        let mut b = Browser::launch_at(false, Some(profile))?;
        b.navigate(&format!("{}/login", site()))?;
        // هنا المستخدم بيعدّي التحقق بإيده في النافذة الظاهرة.
        b.wait_password_form(timeout_secs)?;
        // الدخول بعد التحقق: لو فشل (مثلًا المستخدم دخل بنفسه) بنكمل بالكوكيز.
        let _ = b.login(user, pass);
        let cookies = b.site_cookies()?;
        if cookies.is_empty() {
            let _ = b.shutdown();
            return Err("لم أجد كوكيز جلسة بعد التحقق — جرّب تاني.".to_string());
        }
        *guard = Some(b);
        Ok(cookies)
    }

    /// يفتح معاينة ذبائح اليوم على الموقع بالمتصفح ويرجّع عددهم.
    pub fn open_preview(&self, codes: &[String]) -> Result<(String, usize), String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        let b = guard.as_mut().ok_or("المتصفح غير قيد التشغيل.")?;
        b.open_preview(codes)
    }

    /// طباعة صفحة PDF بالمتصفح (لازم يكون شغال ومسجل دخول).
    pub fn print_pdf(&self, url: &str) -> Result<Vec<u8>, String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        let b = guard.as_mut().ok_or("المتصفح غير قيد التشغيل.")?;
        b.print_pdf(url)
    }

    /// طباعة الصفحة المفتوحة دلوقتي PDF.
    pub fn print_current_pdf(&self) -> Result<Vec<u8>, String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        let b = guard.as_mut().ok_or("المتصفح غير قيد التشغيل.")?;
        b.print_current_pdf()
    }

    pub fn upload(&self, record: &Value, on_behalf: &str, first: bool, last: bool) -> Result<Value, String> {
        if self.cancelled() {
            return Err("توقف.".into());
        }
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        let b = guard.as_mut().ok_or("المتصفح غير قيد التشغيل.")?;
        b.upload(record, on_behalf, first, last, &self.cancel)
    }

    pub fn delete_codes(&self, codes: &[String]) -> Result<Value, String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        let b = guard.as_mut().ok_or("المتصفح غير قيد التشغيل.")?;
        b.delete_codes(codes, &self.cancel)
    }

    /// قراءة سجلات الموقع (كود + نص الصف) — قراءة بس، من غير أي كتابة.
    pub fn rows(&self) -> Result<Value, String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        let b = guard.as_mut().ok_or("المتصفح غير قيد التشغيل.")?;
        b.rows()
    }

    pub fn stop(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(mut b) = guard.take() {
                b.shutdown();
            }
        }
    }
}

pub struct Browser {
    child: Child,
    ws: tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>,
    next_id: i64,
    pub port: u16,
    pub headless: bool,
    /// أكواد صفحة السجلات قبل أول سجل في الدفعة (بتتقرا مرة واحدة، من غير تنقّل).
    before_codes: Option<Vec<String>>,
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl Browser {
    fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn shutdown(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    #[allow(dead_code)]
    pub fn launch(headless: bool) -> Result<Browser, String> {
        Self::launch_at(headless, None)
    }

    /// `profile` = مجلد بروفايل ثابت (بيحفظ الدخول)، ولو مفيش بيبقى مؤقت.
    pub fn launch_at(headless: bool, profile: Option<PathBuf>) -> Result<Browser, String> {
        let exe = find_browser().ok_or(
            "لا يوجد كروم أو إيدج على الجهاز. ثبّت أحدهما أو حدّد المسار في DONORS_BROWSER.",
        )?;
        let port = free_port()?;
        let profile = match profile {
            Some(p) => {
                let _ = std::fs::create_dir_all(&p);
                p
            }
            None => std::env::temp_dir().join(format!("donors-browser-{port}")),
        };
        let mut cmd = Command::new(&exe);
        cmd.arg(format!("--remote-debugging-port={port}"))
            .arg(format!("--user-data-dir={}", profile.to_string_lossy()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-gpu")
            .arg("--disable-extensions")
            .arg("--window-size=1200,900");
        if cfg!(not(windows)) {
            cmd.arg("--no-sandbox");
        }
        cmd.arg("about:blank")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if headless {
            cmd.arg("--headless=new");
        }
        let child = cmd.spawn().map_err(|e| format!("تعذر تشغيل المتصفح: {e}"))?;

        // نستنى المتصفح يفتح منفذ التنقيح
        let deadline = Instant::now() + Duration::from_secs(25);
        let mut ws_url = String::new();
        while Instant::now() < deadline {
            if let Ok(text) = http_get(&format!("http://127.0.0.1:{port}/json/list")) {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    if let Some(arr) = v.as_array() {
                        for t in arr {
                            if t.get("type").and_then(|x| x.as_str()) == Some("page") {
                                if let Some(u) = t.get("webSocketDebuggerUrl").and_then(|x| x.as_str()) {
                                    ws_url = u.to_string();
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if !ws_url.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        if ws_url.is_empty() {
            let _ = Command::new("kill").arg("-9").arg(format!("{}", child.id())).output();
            return Err("تم تشغيل المتصفح لكن منفذ التنقيح لم يستجب.".into());
        }
        let (ws, _resp) = tungstenite::connect(&ws_url).map_err(|e| format!("تعذر الاتصال بالمتصفح: {e}"))?;
        let mut b = Browser {
            child,
            ws,
            next_id: 0,
            port,
            headless,
            before_codes: None,
        };
        b.set_timeout(Duration::from_secs(180));
        b.call("Page.enable", json!({}))?;
        b.call("Runtime.enable", json!({}))?;
        // نفس إحساس البرنامج على صفحات الموقع كمان: مفيش كليك يمين ولا تحديد
        // نص، إلا في خانات الكتابة. السكربت بيتحط قبل أي تنقل فبيشتغل في كل صفحة.
        let _ = b.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": NATIVE_GUARD_JS }),
        );
        Ok(b)
    }

    fn set_timeout(&mut self, d: Duration) {
        if let tungstenite::stream::MaybeTlsStream::Plain(s) = self.ws.get_mut() {
            let _ = s.set_read_timeout(Some(d));
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next_id += 1;
        let id = self.next_id;
        let msg = json!({ "id": id, "method": method, "params": params }).to_string();
        self.ws
            .send(tungstenite::Message::Text(msg.into()))
            .map_err(|e| format!("انقطع الاتصال بالمتصفح: {e}"))?;
        loop {
            let m = self
                .ws
                .read()
                .map_err(|e| format!("لا يوجد رد من المتصفح: {e}"))?;
            let text = match m {
                tungstenite::Message::Text(t) => t.to_string(),
                tungstenite::Message::Binary(b) => String::from_utf8_lossy(&b).to_string(),
                tungstenite::Message::Close(_) => return Err("المتصفح أغلق الاتصال.".into()),
                _ => continue,
            };
            let v: Value = match serde_json::from_str(&text) {
                Ok(v) => v,
                Err(_) => continue,
            };
            // مربعات الحوار (تأكيد التكرار مثلًا) بتتقبل تلقائيًا
            if v.get("method").and_then(|m| m.as_str()) == Some("Page.javascriptDialogOpening") {
                self.next_id += 1;
                let h = json!({ "id": self.next_id, "method": "Page.handleJavaScriptDialog",
                    "params": { "accept": true } }).to_string();
                let _ = self.ws.send(tungstenite::Message::Text(h.into()));
                continue;
            }
            if v.get("id").and_then(|x| x.as_i64()) == Some(id) {
                if let Some(err) = v.get("error") {
                    return Err(format!("{method}: {err}"));
                }
                return Ok(v.get("result").cloned().unwrap_or(Value::Null));
            }
        }
    }

    /// تنفيذ JS في الصفحة وترجيع القيمة كـ JSON.
    /// لو الصفحة كانت بتتنقل وقت التنفيذ («Inspected target navigated or closed»)،
    /// بنستنى تحميلها ونجرب مرة واحدة كمان بدل ما السجل يفشل.
    fn eval(&mut self, script: &str) -> Result<Value, String> {
        match self.eval_once(script) {
            Ok(v) => Ok(v),
            Err(e) if e.contains("navigated or closed") => {
                self.wait_ready(10);
                self.eval_once(script)
            }
            Err(e) => Err(e),
        }
    }

    /// استنى لحد ما الصفحة تخلص تحميل (أو الوقت يخلص).
    fn wait_ready(&mut self, secs: u64) {
        let deadline = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(300));
            if let Ok(v) = self.eval_once("document.readyState") {
                if v.as_str() == Some("complete") {
                    return;
                }
            }
        }
    }

    /// تنفيذ JS مرة واحدة من غير أي إعادة محاولة.
    fn eval_once(&mut self, script: &str) -> Result<Value, String> {
        let res = self.call(
            "Runtime.evaluate",
            json!({ "expression": script, "awaitPromise": true, "returnByValue": true,
                    "userGesture": true }),
        )?;
        if let Some(details) = res.get("exceptionDetails") {
            return Err(format!("خطأ في الصفحة: {details}"));
        }
        Ok(res
            .get("result")
            .and_then(|r| r.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    /// بيحقن سكربتات التعبئة في الصفحة الحالية (التنقل بيمسحها).
    fn install(&mut self) -> Result<(), String> {
        self.eval(FILL_JS)?;
        Ok(())
    }

    fn navigate(&mut self, url: &str) -> Result<(), String> {
        self.call("Page.navigate", json!({ "url": url }))?;
        let deadline = Instant::now() + Duration::from_secs(45);
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(300));
            // eval_once مش eval: أثناء التنقل مش عايزين إعادة المحاولة
            // تستنى الـreadyState عشر ثواني في كل لفة.
            if let Ok(v) = self.eval_once("document.readyState") {
                if v.as_str() == Some("complete") {
                    return Ok(());
                }
            }
        }
        Err(format!("لم تُفتح الصفحة {url} في الوقت المحدد."))
    }

    /// استنى لحد ما تظهر خانة كلمة المرور في الصفحة الحالية.
    /// في مسار التحقق: المستخدم بيعدّي تحقق الموقع بإيده في النافذة الظاهرة،
    /// ولما تظهر خانات الدخول بنكمل لوحدنا.
    pub fn wait_password_form(&mut self, secs: u64) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < deadline {
            if !self.alive() {
                return Err("المتصفح اتقفل قبل ما التحقق يخلص.".to_string());
            }
            if let Ok(v) =
                self.eval_once("document.querySelector('input[type=password]') ? 'pwd' : 'wait'")
            {
                if v.as_str() == Some("pwd") {
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(700));
        }
        Err("لم تظهر صفحة الدخول في الوقت المحدد — اقفل المتصفح وجرّب تاني.".to_string())
    }

    /// كوكيز الموقع من بروفايل المتصفح (بعد التحقق أو الدخول).
    pub fn site_cookies(&mut self) -> Result<Vec<(String, String)>, String> {
        let v = match self.call("Storage.getCookies", json!({})) {
            Ok(v) => v,
            Err(_) => self.call("Network.getAllCookies", json!({}))?,
        };
        let mut out: Vec<(String, String)> = Vec::new();
        let list = v.get("cookies").and_then(|c| c.as_array()).cloned().unwrap_or_default();
        for c in list {
            let domain = c.get("domain").and_then(|d| d.as_str()).unwrap_or("");
            if !domain.contains("ommah-waheda") {
                continue;
            }
            let name = c.get("name").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            let value = c.get("value").and_then(|x| x.as_str()).unwrap_or("").to_string();
            if name.is_empty() || value.is_empty() {
                continue;
            }
            match out.iter_mut().find(|(n, _)| *n == name) {
                Some(slot) => slot.1 = value,
                None => out.push((name, value)),
            }
        }
        Ok(out)
    }

    pub fn login(&mut self, user: &str, pass: &str) -> Result<String, String> {
        // صفحة الدخول (Inertia) بتبني الفورم بعد التحميل، والسكربت جوه الصفحة
        // بيستنى الخانات. لو لسه مظهرتش بنعيد المحاولة بدل ما السجل يفشل.
        let mut last = String::from("الدخول فشل.");
        let mut v = Value::Null;
        for attempt in 0..3 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_millis(1200));
            }
            self.navigate(&format!("{}/login", site()))?;
            self.install()?;
            let script = format!(
                "window.__donorsLogin({}, {})",
                serde_json::to_string(user).map_err(|e| e.to_string())?,
                serde_json::to_string(pass).map_err(|e| e.to_string())?
            );
            v = self.eval(&script)?;
            if v.get("ok").and_then(|b| b.as_bool()) == Some(true) {
                break;
            }
            last = v
                .get("error")
                .and_then(|e| e.as_str())
                .unwrap_or("الدخول فشل.")
                .to_string();
        }
        if v.get("ok").and_then(|b| b.as_bool()) != Some(true) {
            // البادئة دي بتخلي الواجهة توقف الرفع كله وتفتح خانات الدخول
            return Err(format!("NEEDS_LOGIN:{last}"));
        }
        // صفحة مش صفحة دخول = إحنا داخلين بالفعل
        if v.get("already").and_then(|b| b.as_bool()) == Some(true) {
            return Ok("داخل بالفعل.".to_string());
        }
        // نتأكد إننا خرجنا من صفحة الدخول
        let deadline = Instant::now() + Duration::from_secs(25);
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(500));
            // أثناء التنقل بيرجع خطأ مؤقت، فبنكمل المحاولة
            if let Ok(v) = self.eval("location.href + '|' + (document.querySelector('input[type=password]') ? 'pwd' : 'ok')") {
                let s = v.as_str().unwrap_or("");
                if s.ends_with("|ok") {
                    return Ok("تم تسجيل الدخول.".to_string());
                }
            }
        }
        Err("NEEDS_LOGIN:المتصفح ما زال على صفحة الدخول — الحساب أو كلمة المرور غير مقبولين.".into())
    }

    /// يفتح صفحة السجلات (بتفتح على ذبائح اليوم)، يعلّم «تحديد الكل»،
    /// ويروح لمعاينة الطباعة بالسجلات دي. بيرجّع (لينك المعاينة، العدد).
    pub fn open_preview(&mut self, codes: &[String]) -> Result<(String, usize), String> {
        self.navigate(&format!("{}/sacrifices", site()))?;
        if let Ok(v) = self.eval("location.pathname") {
            if v.as_str().map(|s| s.contains("/login")).unwrap_or(false) {
                return Err("NEEDS_LOGIN:انتهت الجلسة وطلب الموقع تسجيل الدخول مرة أخرى.".to_string());
            }
        }
        self.install()?;
        let script = format!(
            "window.__donorsTodayPreview({})",
            serde_json::to_string(codes).map_err(|e| e.to_string())?
        );
        let v = self.eval(&script)?;
        let codes: Vec<String> = v
            .get("codes")
            .and_then(|c| c.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        if codes.is_empty() {
            return Err("لا توجد ذبائح لليوم على الموقع.".to_string());
        }
        let query: Vec<String> = codes
            .iter()
            .map(|c| format!("codes[]={}", donor_core::site::pct(c)))
            .collect();
        let url = format!("{}/sacrifices/preview?{}", site(), query.join("&"));
        self.navigate(&url)?;
        Ok((url, codes.len()))
    }

    /// طباعة صفحة من الموقع PDF عن طريق المتصفح نفسه (Page.printToPDF)،
    /// مش حفظ نص الصفحة في ملف.
    #[allow(dead_code)]
    pub fn print_pdf(&mut self, url: &str) -> Result<Vec<u8>, String> {
        self.navigate(url)?;
        self.print_current_pdf()
    }

    /// طباعة الصفحة اللي مفتوحة دلوقتي PDF من غير ما تتنقل تاني.
    pub fn print_current_pdf(&mut self) -> Result<Vec<u8>, String> {
        // صفحة المعاينة بتتبني بالجافاسكريبت، فبنستنى الصور والخطوط تخلص
        std::thread::sleep(Duration::from_millis(2500));
        let v = self.call(
            "Page.printToPDF",
            json!({
                "printBackground": true,
                "preferCSSPageSize": true,
                "paperWidth": 8.27,
                "paperHeight": 11.69,
                "marginTop": 0.2,
                "marginBottom": 0.2,
                "marginLeft": 0.2,
                "marginRight": 0.2
            }),
        )?;
        let data = v
            .get("data")
            .and_then(|d| d.as_str())
            .ok_or("لم يُرجِع المتصفح بيانات الطباعة.")?;
        let bytes = b64_decode(data).ok_or("تعذر فك بيانات الطباعة.")?;
        if !bytes.starts_with(b"%PDF") {
            return Err("لم يُرجِع المتصفح ملف PDF صالح.".to_string());
        }
        Ok(bytes)
    }

    pub fn upload(&mut self, record: &Value, on_behalf: &str, first: bool, last: bool, cancel: &AtomicBool) -> Result<Value, String> {
        // صفحة الإنشاء: بنتنقل بس للسجل الأول، أو لو الصفحة الحالية مش عليها.
        // بعد «حفظ و إضافة آخر» الموقع بيسيب فورم جديد على نفس الصفحة، فمفيش
        // داعي نتنقل ولا نرجع لصفحة السجلات بين السجلات.
        let on_create = self
            .eval("location.pathname")
            .ok()
            .and_then(|v| v.as_str().map(|p| p.contains("/sacrifices/create")))
            .unwrap_or(false);
        if first || !on_create {
            self.navigate(&format!("{}/sacrifices/create", site()))?;
        }
        // لو الموقع رجّعنا لصفحة الدخول (الجلسة خلصت) بنقول للواجهة تسجّل دخول
        // بدل ما نحاول نعبّي صفحة الإنشاء
        if let Ok(v) = self.eval("location.pathname") {
            if v.as_str().map(|s| s.contains("/login")).unwrap_or(false) {
                return Err("NEEDS_LOGIN:انتهت الجلسة وطلب الموقع تسجيل الدخول مرة أخرى.".to_string());
            }
        }
        self.install()?;
        // صورة بأكواد صفحة السجلات قبل الرفع: الكود الجديد = اللي يظهر بعد الحفظ.
        // بتتاخد مرة واحدة في أول الدفعة، من غير ما نسيب الصفحة (fetch جوه الصفحة)،
        // وبعد ما نتأكد إننا على أصل الموقع عشان الـfetch يشتغل.
        if first || self.before_codes.is_none() {
            // لو القراءة فشلت بنسيبها None عشان نحاول تاني في السجل اللي بعده،
            // بدل ما نسجّل صورة فاضية وكل الصفوف تبان جديدة.
            if let Ok(rows) = self.remote_rows() {
                let codes: Vec<String> = rows
                    .into_iter()
                    .map(|(c, _)| crate::site::norm_code(&c))
                    .collect();
                self.before_codes = Some(codes);
            }
        }
        let before: Vec<String> = self.before_codes.clone().unwrap_or_default();
        // خريطة التصنيف نفسها اللي البايثون بيطبقها قبل ما يدور على الخيار
        let rec = mapped_category(record);
        let script = format!(
            "window.__donorsUpload({}, {})",
            serde_json::to_string(&rec).map_err(|e| e.to_string())?,
            serde_json::to_string(on_behalf).map_err(|e| e.to_string())?
        );
        let v = match self.eval(&script) {
            Ok(v) => v,
            Err(e) if e.contains("navigated or closed") => {
                // الصفحة اتنقلت أثناء تعبئة الفورم: ممكن تكون الحفظ اتبعت خلاص.
                // بنراجع الموقع قبل أي إعادة رفع عشان السجل مايتكررش.
                let _ = self.install();
                let code = record
                    .get("code")
                    .and_then(|c| c.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !code.is_empty() {
                    let want = crate::site::norm_code(&code);
                    if let Ok(rows) = self.remote_rows() {
                        if let Some((site_code, _)) = rows
                            .into_iter()
                            .find(|(c, _)| crate::site::norm_code(c) == want)
                        {
                            if last {
                                self.before_codes = None;
                            }
                            return Ok(json!({
                                "ok": true,
                                "settled": true,
                                "site_code": site_code,
                                "message": "",
                            }));
                        }
                    }
                }
                if let Ok(p) = self.eval("location.pathname") {
                    if p.as_str().map(|s| s.contains("/login")).unwrap_or(false) {
                        return Err(
                            "NEEDS_LOGIN:انتهت الجلسة وطلب الموقع تسجيل الدخول مرة أخرى.".into()
                        );
                    }
                }
                return Err(
                    "الصفحة اتنقلت أثناء تعبئة الفورم ولم أجد السجل على الموقع — راجع السجلات على الموقع قبل ما تعيد الرفع."
                        .into(),
                );
            }
            Err(e) => return Err(e),
        };
        if v.get("filled").and_then(|b| b.as_bool()) != Some(true) {
            return Ok(v);
        }
        // زي السكريبت القديم: أول سجل بيدوس حفظ على طول، والباقي بيستنى «سيتم
        // توليد الكود تلقائياً». بس الموقع مش بيولّد تلقائي لكل التصنيفات: في
        // تصنيفات بتسيب خانة كود جاهزة بقيمة من عنده، ودي كمان معناها إن الفورم
        // جاهز. لو الحالتين مظهرّوش في 15 ثانية السجل بيتخطى بدل ما نعلّق.
        // السجل الأول مش بيتخطى أبدًا (زي البايثون)، بس بيقرا خانة الكود برضه
        // عشان يبقى عنده نفس شبكة الأمان لو مطابقة الأكواد فشلت.
        let mut prefill_code = String::new();
        if !first {
            let (mut seen, mut value) = self.wait_code_ready(15, cancel);
            if cancel.load(Ordering::SeqCst) {
                return Ok(json!({ "ok": false, "submitted": false, "message": "توقف قبل الحفظ." }));
            }
            if !seen {
                // الفورم اللي بعد «حفظ و إضافة آخر» مش جاهز؟ بنرجع لتحميل صفحة
                // الإنشاء زي الأول (احتياطي، للسجل ده بس) بدل ما نتخطى السجل.
                self.navigate(&format!("{}/sacrifices/create", site()))?;
                self.install()?;
                let again = self.wait_code_ready(15, cancel);
                seen = again.0;
                value = again.1;
                if cancel.load(Ordering::SeqCst) {
                    return Ok(json!({ "ok": false, "submitted": false, "message": "توقف قبل الحفظ." }));
                }
            }
            if !seen {
                return Ok(json!({
                    "ok": false,
                    "submitted": false,
                    "message": "لا رسالة «سيتم توليد الكود تلقائياً» ولا خانة كود جاهزة خلال 15 ثانية، لذا تم تخطي هذا السجل."
                }));
            }
            if !value.is_empty() {
                prefill_code = value;
            }
        } else {
            // السجل الأول: زي البايثون مش بنستنى شرط الرسالة ومش بنتخطى السجل،
            // بس بنقرا خانة الكود بنفس الطريقة عشان يبقى عنده نفس شبكة الأمان
            // لو مطابقة الأكواد فشلت. القراءة بس، ومن غير أي تخطي.
            let (_, value) = self.wait_code_ready(5, cancel);
            if cancel.load(Ordering::SeqCst) {
                return Ok(json!({ "ok": false, "submitted": false, "message": "توقف قبل الحفظ." }));
            }
            if !value.is_empty() {
                prefill_code = value;
            }
        }
        // الزرار بنصه بالظبط: «حفظ و إضافة آخر» لكل سجل، و«حفظ» للسجل الأخير
        // بس عشان ميفضلش فورم فاضي مفتوح. (البايثون بيضغط btn-green اللي هو
        // «حفظ و إضافة آخر» دايمًا.)
        let submit_mode = if last { "save" } else { "add" };
        // علامة التحميل: «حفظ و إضافة آخر» بيرجّع لنفس صفحة الإنشاء، فالتنقل
        // مش هيبان في العنوان — بنقيس مستند جديد بـtimeOrigin.
        let nav0 = self.eval("performance.timeOrigin").ok().and_then(|v| v.as_f64());
        let sub = self.eval(&format!(
            "window.__donorsSubmit({})",
            serde_json::to_string(submit_mode).map_err(|e| e.to_string())?
        ))?;
        if sub.get("submitted").and_then(|b| b.as_bool()) != Some(true) {
            return Ok(sub);
        }
        let submit_button = sub
            .get("button")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        // نستنى التنقل بعد الإرسال، وبعدها نقرا نص الصفحة
        let mut deadline = Instant::now() + Duration::from_secs(45);
        let mut settled = false;
        let mut accepted_duplicate = false;
        let mut tries = 0u32;
        // لو الموقع عرض تنبيه «اسم مكرر» بنوافق عليه (زي السكريبت القديم: آخر
        // زر نصه موافق/نعم/تأكيد)، وبنسجّل التاريخ اللي الموقع بيظهره.
        let confirm_js = r#"(() => {
  const want = /موافق|نعم|تأكيد|^ok$|^yes$/i;
  const btns = Array.from(document.querySelectorAll('button')).filter((x) => {
    const t = (x.textContent || '').trim();
    return t && want.test(t) && x.offsetParent !== null;
  });
  const b = btns.length ? btns[btns.length - 1] : null;
  if (!b) return 0;
  b.click();
  return 1;
})()"#;
        let date_js = r#"(() => {
  const s = document.querySelector('span.text-teal-500');
  return s ? String(s.innerText || '').trim() : '';
})()"#;
        let mut duplicate_date = String::new();
        // إيقاف جاله بعد ما الحفظ اتبعت: بنقف على طول بدل ما نكمل استعلام
        // لحد 45 ثانية، وبترجع حالة واضحة إن السجل اتبعت والكود ماتقريش.
        let mut stopped_after_submit = false;
        while Instant::now() < deadline {
            if cancel.load(Ordering::SeqCst) {
                stopped_after_submit = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(400));
            tries += 1;
            if let Ok(url) = self.eval("location.href") {
                let u = url.as_str().unwrap_or("");
                if !u.contains("/create") {
                    settled = true;
                    break;
                }
            }
            // «حفظ و إضافة آخر» بيسيبنا على صفحة الإنشاء نفسها، فالصفحة بترجع
            // لعنوان /create بعد الحفظ. المستند الجديد (timeOrigin جديد) هو
            // اللي بيقول إن الإرسال خلص.
            if let (Some(a), Ok(b)) = (nav0, self.eval("performance.timeOrigin")) {
                if let Some(b) = b.as_f64() {
                    if (b - a).abs() > 1.0 {
                        settled = true;
                        break;
                    }
                }
            }
            if tries >= 2 && !accepted_duplicate {
                if let Ok(d) = self.eval(date_js) {
                    duplicate_date = d.as_str().unwrap_or("").trim().to_string();
                }
                if let Ok(v) = self.eval(confirm_js) {
                    if v.as_i64() == Some(1) {
                        accepted_duplicate = true;
                        // المودال اتقفل: السجل خلص من ناحية المستخدم. بنستنى
                        // إشارة الحفظ (مستند جديد) شوية صغيرين بس بدل ما نكمل
                        // لآخر الـ45 ثانية — صفحة التكرار مش بترجّع مستند جديد
                        // على طول، وكانت بتخلي كل سجل مكرر يستنى الـ45 كاملة.
                        let short = Instant::now() + Duration::from_secs(6);
                        if short < deadline {
                            deadline = short;
                        }
                    }
                }
            }
        }
        if stopped_after_submit {
            // مفيش قراءة كود ولا قراءة صفحة بعد الإيقاف: الحفظ اتبعت خلاص،
            // بس مش عارفين الموقع عمل إيه ولا الكود اللي طلع.
            if last {
                self.before_codes = None;
            }
            return Ok(json!({
                "ok": true,
                "settled": false,
                "stopped_after_submit": true,
                "message": "الإيقاف جاله بعد إرسال الحفظ وقبل التأكد من الموقع وقراءة الكود — راجع السجل على الموقع.",
                "missing": v.get("missing").cloned().unwrap_or(Value::Null),
                "code_auto": v.get("code_auto").cloned().unwrap_or(Value::Null),
                "duplicate_accepted": accepted_duplicate,
                "duplicate_date": duplicate_date,
                "submit_button": submit_button,
                "site_code": Value::Null,
            }));
        }
        // لو الموقع رجّعنا لصفحة تانية بعد الحفظ (مش صفحة الإضافة)، بنرجع
        // لصفحة الإضافة على طول قبل قراءة الكود — من غير أي قراءة زيادة.
        let still_on_create = self
            .eval("location.pathname")
            .ok()
            .and_then(|v| v.as_str().map(|p| p.contains("/sacrifices/create")))
            .unwrap_or(true);
        if !still_on_create {
            let _ = self.navigate(&format!("{}/sacrifices/create", site()));
        }
        // لو الحفظ عمل تحميل للصفحة (مستند جديد)، الدوال اللي حقنّاها راحت —
        // بنعيد حقنها عشان السجل اللي بعده يلاقيها. الحقن بيتكرر بأمان.
        let _ = self.install();
        let text = self
            .eval("(document.body && document.body.innerText || '').slice(0, 600)")
            .unwrap_or(Value::Null);
        let txt = text.as_str().unwrap_or("");
        // سبب الرفض الحقيقي: props.errors بتاعة Inertia (وكمان رسايل الفلاش ونص
        // الخطأ الظاهر). بنقراه في الحالتين — الصفحة اللي ماتنقّلتش والصفحة اللي رجعت.
        let site_err = self.site_errors();
        let err_text = errors_text(&site_err);
        let rejected: Vec<String> = site_err
            .get("fields")
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        // الرفض الحقيقي هو props.errors أو رسالة فلاش خطأ من الموقع نفسه.
        // مفيش مسح لنص الصفحة: كلمة زي «مطلوب» في أي حتة مش دليل على رفض.
        let bad = !err_text.is_empty();
        let message = if bad {
            format!("الموقع رفض السجل: {err_text}")
        } else if !settled && !accepted_duplicate {
            "لم تستجب الصفحة بعد الإرسال، لكن لا توجد رسالة رفض من الموقع.".to_string()
        } else {
            String::new()
        };
        // كود الموقع الرسمي: بيتقري من صفحة السجلات بعد الحفظ (مصدر الحقيقة)،
        // ومنضف بـnorm_code. لو الـdiff مش واضح، بنستخدم الكود اللي الموقع كان
        // كاتبه في الخانة بنفسه (مش كود من عندنا).
        let site_code = if bad {
            None
        } else {
            self.match_new_code(&before, record)
                .or_else(|| {
                    if prefill_code.is_empty() {
                        None
                    } else {
                        Some(prefill_code.clone())
                    }
                })
                // الكود اللي بيتحفظ وبيتعرض: بهيئة الموقع بالظبط (من غير تصغير حروف)
                .map(|c| crate::site::clean_code(&c))
                .filter(|c| !c.is_empty())
        };
        let names_str = record
            .get("donors")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|d| d.get("name").and_then(|n| n.as_str()))
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<String>>()
                    .join(" و")
            })
            .unwrap_or_default();
        // آخر سجل في الدفعة: الصورة بتتصفّر عشان الدفعة اللي بعدها تاخد صورة جديدة.
        if last {
            self.before_codes = None;
        }
        Ok(json!({
            "ok": !bad,
            "settled": settled,
            "message": message,
            "page_text": excerpt(txt, 300),
            "errors": site_err,
            "rejected_fields": rejected,
            "missing": v.get("missing").cloned().unwrap_or(Value::Null),
            "code_auto": v.get("code_auto").cloned().unwrap_or(Value::Null),
            "duplicate_accepted": accepted_duplicate,
            "duplicate_date": duplicate_date,
            "duplicate_names": names_str,
            "submit_button": submit_button,
            "site_code": site_code.map(Value::String).unwrap_or(Value::Null),
        }))
    }

    /// صفوف صفحة السجلات: (الكود، نص الصف).
    /// مش مستخدمة في مسار الرفع خلاص (مفيش أي تنقّل لصفحة السجلات): الأكواد
    /// بتتقري بـfetch من جوه الصفحة عن طريق remote_rows.
    #[allow(dead_code)]
    fn list_rows(&mut self) -> Result<Vec<(String, String)>, String> {
        self.navigate(&format!("{}/sacrifices", site()))?;
        self.install()?;
        let rows = self.eval("window.__donorsRows()")?;
        let mut out: Vec<(String, String)> = Vec::new();
        for row in rows.as_array().cloned().unwrap_or_default() {
            let code = row
                .get("code")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let text = row.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if !code.is_empty() {
                out.push((code, text));
            }
        }
        Ok(out)
    }

    /// أخطاء الصفحة الحالية: props.errors + رسايل الفلاش + نص الخطأ الظاهر في
    /// الفورم (السكربت محقون من جديد لأن التنقل بيمسحه).
    fn site_errors(&mut self) -> Value {
        let _ = self.install();
        self.eval("window.__donorsErrors ? window.__donorsErrors() : {}")
            .unwrap_or(Value::Null)
    }

    /// بيستنى الفورم يبقى جاهز للحفظ: رسالة «سيتم توليد الكود تلقائياً» أو خانة
    /// كود جاهزة بقيمة من الموقع. بيرجّع (جاهز؟، قيمة الكود لو موجودة).
    fn wait_code_ready(&mut self, secs: u64, cancel: &AtomicBool) -> (bool, String) {
        let until = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < until {
            if cancel.load(Ordering::SeqCst) {
                return (false, String::new());
            }
            if let Ok(st) = self.eval("window.__donorsCodeState ? window.__donorsCodeState() : {}") {
                let ready = st.get("ready").and_then(|b| b.as_bool()).unwrap_or(false);
                if ready {
                    let value = st.get("value").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    return (true, value);
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        (false, String::new())
    }

    /// صفوف صفحة السجلات من غير ما نسيب صفحة الإنشاء: fetch جوه الصفحة نفسها.
    /// قراءة سجلات صفحة السجلات (كود + نص الصف). قراءة بس: بتنقّل للصفحة
    /// وتحقن السكربت، وما بتبعتش أي طلب كتابة أو حذف.
    pub fn rows(&mut self) -> Result<Value, String> {
        self.navigate(&format!("{}/sacrifices", site()))?;
        self.install()?;
        let rows = self.remote_rows()?;
        let out: Vec<Value> = rows
            .into_iter()
            .map(|(code, text)| json!({ "id": 0, "code": code, "names": text }))
            .collect();
        Ok(json!(out))
    }

    fn remote_rows(&mut self) -> Result<Vec<(String, String)>, String> {
        let v = self.eval(
            "window.__donorsRowsRemote ? window.__donorsRowsRemote() : { ok: false, error: 'سكربت الصفحة مش محقون.' }",
        )?;
        if v.get("ok").and_then(|b| b.as_bool()) != Some(true) {
            let why = v.get("error").and_then(|e| e.as_str()).unwrap_or("فشل قراءة صفحة السجلات.");
            return Err(why.to_string());
        }
        let mut out: Vec<(String, String)> = Vec::new();
        for row in v.get("rows").and_then(|r| r.as_array()).cloned().unwrap_or_default() {
            let code = row
                .get("code")
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let text = row.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string();
            if !code.is_empty() {
                out.push((code, text));
            }
        }
        Ok(out)
    }

    /// كود الموقع للسجل اللي لسه اترفع: الفرق بين أكواد صفحة السجلات قبل وبعد
    /// الحفظ. بيتقري بـfetch من جوه الصفحة (من غير تنقّل) لأن صفحة الإنشاء فيها
    /// كود معاينة مش كود السجل. لو مش واضح بيرجّع None (مبنخمّنش).
    fn match_new_code(&mut self, before: &[String], record: &Value) -> Option<String> {
        // مفيش أي تنقّل هنا: لو القراءة فشلت بنرجّع None، واللي بينادي بيقول
        // في اللوج إن كود الموقع ماتحددش. props الأول والجدول احتياطي جوه
        // __donorsRowsRemote نفسها.
        let rows = match self.remote_rows() {
            Ok(rows) => rows,
            // القراءة فشلت: بنسيب الصورة القديمة زي ما هي (مش بنسجّل صورة فاضية)
            Err(_) => return None,
        };
        // الصورة بتتجدّد بعد كل سجل من نفس القراءة: السجل اللي بعده بيقارن
        // بأكواد الصفحة دلوقتي، فالكود الجديد يبقى واحد بس بدل ما أكواد الدفعة
        // كلها تتحسب جديدة وتتحوّل المطابقة لأسماء.
        self.before_codes = Some(
            rows.iter()
                .map(|(c, _)| crate::site::norm_code(c))
                .collect(),
        );
        let fresh: Vec<(String, String)> = rows
            .into_iter()
            .filter(|(c, _)| !before.contains(&crate::site::norm_code(c)))
            .collect();
        if fresh.len() == 1 {
            return Some(fresh[0].0.clone());
        }
        if fresh.is_empty() {
            return None;
        }
        // أكتر من كود جديد: نطابق بأسماء المتبرعين في نص الصف
        let names: Vec<String> = record
            .get("donors")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|d| d.get("name").and_then(|n| n.as_str()))
                    .map(|s| crate::site::norm_code(s))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        if names.is_empty() {
            return None;
        }
        let hits: Vec<&(String, String)> = fresh
            .iter()
            .filter(|(_, text)| {
                let t = crate::site::norm_code(text);
                names.iter().all(|n| t.contains(n.as_str()))
            })
            .collect();
        if hits.len() == 1 {
            return Some(hits[0].0.clone());
        }
        None
    }

    /// حذف الصفوف المختارة بس: بنقارن كود كل صف في الصفحة بأكواد السجلات
    /// المختارة، وبنحذف المطابق. الحلقة والتحقق من الإيقاف في راست عشان
    /// الإيقاف يشتغل بين الصفوف.
    pub fn delete_codes(&mut self, codes: &[String], cancel: &AtomicBool) -> Result<Value, String> {
        let wanted: Vec<String> = codes
            .iter()
            .map(|c| crate::site::norm_code(c))
            .filter(|c| !c.is_empty())
            .collect();
        // مفيش تحديد؟ يبقى بيحذف كل اللي في الصفحة، صف ورا صف.
        let all = wanted.is_empty();
        self.navigate(&format!("{}/sacrifices", site()))?;
        self.install()?;
        let mut deleted = 0usize;
        let mut stopped = false;
        let mut errors: Vec<String> = Vec::new();
        let mut done: Vec<String> = Vec::new();
        // صفوف الحذف بكودها وأسماء متبرعيها — عشان الواجهة تكتب سطر لكل سجل.
        let mut deleted_rows: Vec<Value> = Vec::new();
        let mut failed_rows: Vec<Value> = Vec::new();
        // الأكواد المختارة اللي اتطابقت مع صف (اتحذف أو فشل) — عشان نعرف في الآخر
        // السجلات اللي ملقيناش لها صف خالص، ومفيش سجل يختفي من العد.
        let mut handled_codes: Vec<String> = Vec::new();
        // الحلقة وقفت عند حد الـ50 لفة قبل ما تخلص الأكواد المختارة؟
        let mut rounds_out = true;
        for _round in 0..50 {
            if cancel.load(Ordering::SeqCst) {
                stopped = true;
                break;
            }
            let rows = self.eval("window.__donorsRows()")?;
            let list = rows.as_array().cloned().unwrap_or_default();
            let mut target: Option<(String, String, String)> = None;
            for row in list {
                let id = row.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if id.is_empty() || done.contains(&id) {
                    continue;
                }
                let raw_code = row.get("code").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                let raw_names = row.get("names").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                let code = crate::site::norm_code(&raw_code);
                let text = crate::site::norm_code(row.get("text").and_then(|v| v.as_str()).unwrap_or(""));
                let hit = all
                    || (!code.is_empty() && wanted.iter().any(|w| *w == code))
                    || wanted.iter().any(|w| !w.is_empty() && text.contains(w.as_str()));
                if hit {
                    if !all {
                        for w in &wanted {
                            if (*w == code || text.contains(w.as_str())) && !handled_codes.contains(w) {
                                handled_codes.push(w.clone());
                            }
                        }
                    }
                    target = Some((id, raw_code, raw_names));
                    break;
                }
            }
            let Some((id, code, names)) = target else {
                rounds_out = false;
                break;
            };
            let script = format!(
                "window.__donorsDeleteOne({})",
                serde_json::to_string(&id).map_err(|e| e.to_string())?
            );
            match self.eval(&script) {
                Ok(v) => {
                    if v.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
                        deleted += 1;
                        deleted_rows.push(json!({"id": &id, "code": &code, "names": &names}));
                    } else {
                        // سبب الفشل الحقيقي زي ما رجع من الموقع (حالة HTTP أو رسالة JS)
                        let msg = v
                            .get("error")
                            .and_then(|e| e.as_str())
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        let status = match v.get("status") {
                            Some(Value::Number(n)) => n.to_string(),
                            Some(Value::String(s)) => s.clone(),
                            _ => String::new(),
                        };
                        let why = if !msg.is_empty() {
                            msg
                        } else if !status.is_empty() {
                            format!("HTTP {status}")
                        } else {
                            "سبب غير معروف".to_string()
                        };
                        let label = if code.is_empty() { format!("#{id}") } else { code.clone() };
                        errors.push(format!("{label}: {why}"));
                        failed_rows.push(json!({"id": &id, "code": &code, "names": &names}));
                    }
                    done.push(id);
                }
                Err(e) => {
                    errors.push(format!("{id}: {e}"));
                    failed_rows.push(json!({"id": &id, "code": &code, "names": &names}));
                    break;
                }
            }
            let _ = self.navigate(&format!("{}/sacrifices", site()));
            let _ = self.install();
        }
        // أكواد مختارة ملقيناش لها صف على الموقع خالص (مش موجودة أو الكود مختلف).
        // لو الحلقة وقفت عند حد الـ50 لفة، اللي فاضل بنقول عليه «لسه مااتحذفش» مش
        // «مش موجود»، عشان مفيش سجل يختفي ولا يتوسم غلط في العد.
        let mut missing_codes: Vec<String> = Vec::new();
        let mut pending_codes: Vec<String> = Vec::new();
        if !all {
            let target = if rounds_out { &mut pending_codes } else { &mut missing_codes };
            for w in &wanted {
                if !handled_codes.contains(w) && !target.contains(w) {
                    target.push(w.clone());
                }
            }
        }
        Ok(json!({ "ok": errors.is_empty(), "deleted": deleted,
                   "failed": failed_rows.len(), "missing": missing_codes.len(),
                   "missing_codes": missing_codes, "pending": pending_codes.len(),
                   "pending_codes": pending_codes,
                   "stopped": stopped, "errors": errors,
                   "rows": deleted_rows, "failed_rows": failed_rows }))
    }
}

// ------------------------------------------------------------- مساعدات

/// خريطة التصنيف نفسها اللي البايثون بيطبقها قبل البحث عن الخيار
/// (UPLOAD_CATEGORY_MAP). مسار الـAPI بيطبقها جوه resolve_category_id،
/// ومسار المتصفح بيحتاجها هنا قبل ما السكربت يدور على نص الخيار.
fn mapped_category(record: &Value) -> Value {
    let mut rec = record.clone();
    // صفوف الرفع بتيجي من الكور مباشرة (نفس صفوف تبويب «إضافة») — مفيش قاعدة
    // تانية للمرافق في الرفع، والموقع مالوش حقل مرافق.
    let rows = donor_core::card::site_rows(&rec);
    if let Some(obj) = rec.as_object_mut() {
        obj.insert("site_rows".into(), Value::Array(rows));
    }
    let cat = rec
        .get("category")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if cat.is_empty() {
        return rec;
    }
    let mapped = donor_core::tables::UPLOAD_CATEGORY_MAP
        .iter()
        .find(|(k, _)| *k == cat)
        .map(|(_, v)| v.to_string())
        .unwrap_or(cat);
    if let Some(obj) = rec.as_object_mut() {
        obj.insert("category".into(), Value::String(mapped));
    }
    rec
}

/// نص أخطاء الموقع بالعربي: «الحقل: الرسالة» من props.errors، وبعدها رسايل
/// الفلاش، ولو مفيش حاجة منهم نستخدم نص الخطأ الظاهر في الفورم.
fn errors_text(err: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(map) = err.get("errors").and_then(|v| v.as_object()) {
        for (field, msg) in map {
            let m = msg.as_str().unwrap_or("").trim().to_string();
            if m.is_empty() {
                continue;
            }
            parts.push(format!("{field}: {m}"));
        }
    }
    if let Some(map) = err.get("flash").and_then(|v| v.as_object()) {
        for (_key, msg) in map {
            let m = msg.as_str().unwrap_or("").trim().to_string();
            if m.is_empty() || parts.iter().any(|p| p.contains(&m)) {
                continue;
            }
            parts.push(m);
        }
    }
    if parts.is_empty() {
        if let Some(list) = err.get("shown").and_then(|v| v.as_array()) {
            for msg in list {
                let m = msg.as_str().unwrap_or("").trim().to_string();
                if !m.is_empty() && !parts.iter().any(|p| p.contains(&m)) {
                    parts.push(m);
                }
            }
        }
    }
    parts.join(" | ")
}

/// أول `max` حرف من نص الصفحة في سطر واحد (للسجل، مش للتخزين).
fn excerpt(text: &str, max: usize) -> String {
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= max {
        one_line
    } else {
        let cut: String = one_line.chars().take(max).collect();
        format!("{cut}…")
    }
}

fn find_browser() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("DONORS_BROWSER") {
        let path = PathBuf::from(p);
        if path.exists() {
            return Some(path);
        }
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Ok(v) = std::env::var(var) {
            roots.push(PathBuf::from(v));
        }
    }
    roots.push(PathBuf::from(r"C:\Program Files"));
    roots.push(PathBuf::from(r"C:\Program Files (x86)"));
    let rels = [
        r"Google\Chrome\Application\chrome.exe",
        r"Microsoft\Edge\Application\msedge.exe",
        r"Google\Chrome Beta\Application\chrome.exe",
    ];
    for root in &roots {
        for rel in rels {
            let p = root.join(rel);
            if p.exists() {
                return Some(p);
            }
        }
    }
    // لينكس/ماك (للتجربة وقت التطوير)
    for p in [
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ] {
        let path = PathBuf::from(p);
        if path.exists() {
            return Some(path);
        }
    }
    None
}

fn free_port() -> Result<u16, String> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    drop(l);
    Ok(port)
}

fn http_get(url: &str) -> Result<String, String> {
    use std::io::{Read, Write};
    let rest = url.trim_start_matches("http://");
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let mut s = TcpStream::connect(host_port).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok();
    s.set_write_timeout(Some(Duration::from_secs(5))).ok();
    write!(s, "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n")
        .map_err(|e| e.to_string())?;
    // سيرفر التنقيح بيسيب الاتصال مفتوح، فبنقرا لحد ما الرد يكتمل أو الوقت يخلص.
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    s.set_read_timeout(Some(Duration::from_millis(800))).ok();
    loop {
        match s.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf);
                if text.trim_end().ends_with(']') || text.trim_end().ends_with('}') {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let body = text.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    // الرد ممكن ييجي chunked؛ بناخد أول JSON كامل من النص ونسيب الباقي.
    let start = body.find(['[', '{']).unwrap_or(0);
    let end = body.rfind([']', '}']).map(|i| i + 1).unwrap_or(body.len());
    Ok(body[start..end].to_string())
}

/// فك base64 (بيانات printToPDF بترجع base64).
fn b64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(s.len() * 3 / 4 + 3);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for c in s.bytes() {
        let val = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return None,
        } as u32;
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}
