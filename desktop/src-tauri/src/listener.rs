//! مستمع واتس اب: بيشغّل الـ sidecar (neonize) ويوصّل أحداثه للواجهة.
//! البروتوكول: أمر JSON على stdin، وحدث JSON على كل سطر من stdout.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Mutex;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

pub struct Listener {
    child: Mutex<Option<Child>>,
    stdin: Mutex<Option<ChildStdin>>,
}

impl Listener {
    pub fn new() -> Self {
        Self {
            child: Mutex::new(None),
            stdin: Mutex::new(None),
        }
    }

    /// إيقاف المستمع (وقت قفل التطبيق مثلًا).
    pub fn kill(&self) {
        if let Ok(mut guard) = self.stdin.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

fn session_path(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("wa");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("session.sqlite3")
}

/// إصدار المستمع اللي التطبيق ده متوقعه. لو اتغير، التطبيق بيطلب تثبيت المستمع من جديد.
pub const LISTENER_VERSION: &str = "0.1.5";

/// الاستماع لواتساب بيشتغل بمكوّن مبني (donor_listener على لينكس، donor_listener.exe على ويندوز).
/// النسختين بيتبنوا في نفس الـworkflow، وعلى غير كده التطبيق بيقول للمستخدم كده بوضوح.
pub fn supported() -> bool {
    cfg!(windows) || cfg!(target_os = "linux")
}

/// اسم ملف المستمع على النظام الحالي.
fn bin_name() -> &'static str {
    if cfg!(windows) {
        "donor_listener.exe"
    } else {
        "donor_listener"
    }
}

/// رسالة واحدة تشرح الحالة على الأنظمة اللي مفيش فيها مستمع.
const UNSUPPORTED: &str =
    "الاستماع لواتساب غير متاح في نسخة النظام دي (بيشتغل على ويندوز ولينكس). باقي البرنامج شغال عادي (إضافة، اعتماد، سجل، طباعة، رفع وحذف من الموقع).";

fn listener_dir(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("listener");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// المستمع المنزّل على الجهاز (نسخة مطابقة للإصدار المطلوب).
fn installed_exe(app: &AppHandle) -> Option<PathBuf> {
    let dir = listener_dir(app);
    let exe = dir.join(bin_name());
    let stamp = dir.join("version.txt");
    let same_version = std::fs::read_to_string(&stamp)
        .map(|v| v.trim() == LISTENER_VERSION)
        .unwrap_or(false);
    if exe.exists() && same_version {
        Some(exe)
    } else {
        None
    }
}

/// لينكس: الحزمة (deb/AppImage) بتحط المستمع في مجلد موارد التطبيق، والملف هناك
/// ممكن يبقى مش قابل للتنفيذ، ومجلد الموارد نفسه للقراءة بس جوه AppImage. فبننسخه
/// مرة واحدة لمجلد بيانات التطبيق بصلاحية تنفيذ ونشغّله من هناك.
fn adopt_bundled(app: &AppHandle, src: &std::path::Path) -> Result<PathBuf, String> {
    let dir = listener_dir(app);
    let dest = dir.join(bin_name());
    std::fs::copy(src, &dest).map_err(|e| format!("تعذر تجهيز مكوّن الاستماع: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755));
    }
    let _ = std::fs::write(dir.join("version.txt"), LISTENER_VERSION);
    Ok(dest)
}

/// مكان ملف المستمع: المنزّل على الجهاز، أو جنب التطبيق (نسخة محمولة)، أو موارد
/// الحزمة (deb/AppImage على لينكس)، أو سكربت بايثون في التطوير.
fn sidecar(app: &AppHandle) -> Result<(PathBuf, Vec<String>), String> {
    if let Some(exe) = installed_exe(app) {
        return Ok((exe, Vec::new()));
    }
    let exe_name = bin_name();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for cand in [dir.join(exe_name), dir.join("listener").join(exe_name)] {
                if cand.exists() {
                    return Ok((cand, Vec::new()));
                }
            }
            let script = dir.join("sidecar").join("listener.py");
            if script.exists() {
                let py = if cfg!(windows) { "python" } else { "python3" };
                return Ok((PathBuf::from(py), vec![script.to_string_lossy().to_string()]));
            }
        }
    }
    // موارد الحزمة (لينكس): /usr/lib/DonorsDesktop/donor_listener أو $APPDIR/usr/lib/...
    if !cfg!(windows) {
        if let Ok(res) = app.path().resource_dir() {
            let cand = res.join(exe_name);
            if cand.exists() {
                return Ok((adopt_bundled(app, &cand)?, Vec::new()));
            }
        }
    }
    Err(format!(
        "مكوّن الاستماع غير مثبَّت على الجهاز. اسحب ملف {exe_name} إلى تبويب الاستماع."
    ))
}

/// تثبيت مكوّن الاستماع: نسخة واحدة في مجلد بيانات التطبيق، مع رقم إصدار.
#[tauri::command]
pub fn install_listener(app: AppHandle, path: String) -> Result<Value, String> {
    if !supported() {
        return Err(UNSUPPORTED.into());
    }
    let src = PathBuf::from(path.trim());
    if !src.exists() {
        return Err("الملف غير موجود.".into());
    }
    let name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !(name.ends_with(".exe") || name.ends_with("donor_listener")) {
        return Err(format!("اختر ملف {}.", bin_name()));
    }
    let dir = listener_dir(&app);
    let dest = dir.join(bin_name());
    std::fs::copy(&src, &dest).map_err(|e| format!("تعذر نسخ ملف المستمع: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755));
    }
    std::fs::write(dir.join("version.txt"), LISTENER_VERSION).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true, "version": LISTENER_VERSION}))
}

#[tauri::command]
pub fn listener_state(app: AppHandle) -> Result<Value, String> {
    // المستمع يعتبر موجود لو التطبيق يعرف يشغّله: منزّل على الجهاز، أو جنب التطبيق في النسخة المحمولة.
    Ok(json!({
        "installed": sidecar(&app).is_ok(),
        "version": LISTENER_VERSION,
        "supported": supported(),
        "unsupported_message": if supported() { Value::Null } else { json!(UNSUPPORTED) },
    }))
}

fn running(listener: &Listener) -> bool {
    if let Ok(mut guard) = listener.child.lock() {
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(None) => return true,
                _ => {
                    *guard = None;
                    return false;
                }
            }
        }
    }
    false
}

fn spawn(app: &AppHandle, listener: &Listener) -> Result<(), String> {
    if !supported() {
        return Err(UNSUPPORTED.into());
    }
    if running(listener) {
        return Ok(());
    }
    let (program, args) = sidecar(app)?;
    // لينكس: لو الملف جاي من حزمة مش متثبتة بصلاحية تنفيذ، نصلحها قبل التشغيل
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&program) {
            if meta.permissions().mode() & 0o111 == 0 {
                let _ = std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755));
            }
        }
    }
    let session = session_path(app);

    let mut cmd = Command::new(&program);
    cmd.args(&args)
        .arg(&session)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: من غير نافذة سوداء
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("تعذر تشغيل المستمع: {e}"))?;

    let stdin = child.stdin.take();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    if let Ok(mut guard) = listener.stdin.lock() {
        *guard = stdin;
    }
    if let Ok(mut guard) = listener.child.lock() {
        *guard = Some(child);
    }

    if let Some(out) = stdout {
        let handle = app.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                let line = line.trim().to_string();
                if line.is_empty() {
                    continue;
                }
                let payload = serde_json::from_str::<Value>(&line)
                    .unwrap_or_else(|_| json!({"ev": "log", "message": line}));
                let _ = handle.emit("listen://event", payload);
            }
            let _ = handle.emit("listen://event", json!({"ev": "exit"}));
        });
    }

    if let Some(err) = stderr {
        let handle = app.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                let line = line.trim().to_string();
                if !line.is_empty() {
                    let _ = handle.emit("listen://event", json!({"ev": "log", "message": line}));
                }
            }
        });
    }

    Ok(())
}

fn send(listener: &Listener, value: Value) -> Result<(), String> {
    let mut guard = listener.stdin.lock().map_err(|e| e.to_string())?;
    let pipe = guard.as_mut().ok_or("المستمع غير قيد التشغيل.")?;
    let line = serde_json::to_string(&value).map_err(|e| e.to_string())?;
    pipe.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    pipe.write_all(b"\n").map_err(|e| e.to_string())?;
    pipe.flush().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn listen_connect(app: AppHandle, listener: tauri::State<'_, Listener>) -> Result<Value, String> {
    spawn(&app, &listener)?;
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub fn listen_set_group(
    listener: tauri::State<'_, Listener>,
    group: String,
) -> Result<Value, String> {
    send(&listener, json!({"cmd": "listen", "group": group}))?;
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub fn listen_pause(listener: tauri::State<'_, Listener>) -> Result<Value, String> {
    send(&listener, json!({"cmd": "pause"}))?;
    Ok(json!({"ok": true}))
}

/// إيقاف المستمع بس (من غير تسجيل خروج): الجلسة بتفضل متصلة، وأول ما يتشغل تاني بيكمل عليها.
#[tauri::command]
pub fn listen_quit(listener: tauri::State<'_, Listener>) -> Result<Value, String> {
    let _ = send(&listener, json!({"cmd": "quit"}));
    std::thread::sleep(std::time::Duration::from_millis(300));
    listener.kill();
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub fn listen_groups(listener: tauri::State<'_, Listener>) -> Result<Value, String> {
    send(&listener, json!({"cmd": "groups"}))?;
    Ok(json!({"ok": true}))
}

/// ربط بالرقم بدل مسح الكود: الرقم بيروح للمستمع، والكود بيرجع كحدث `pair_code`.
#[tauri::command]
pub fn listen_pair(listener: tauri::State<'_, Listener>, phone: String) -> Result<Value, String> {
    send(&listener, json!({"cmd": "pair", "phone": phone}))?;
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub fn listen_logout(listener: tauri::State<'_, Listener>) -> Result<Value, String> {
    let _ = send(&listener, json!({"cmd": "logout"}));
    std::thread::sleep(std::time::Duration::from_millis(600));
    listener.kill();
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub fn listen_status(listener: tauri::State<'_, Listener>) -> Result<Value, String> {
    Ok(json!({"running": running(&listener)}))
}
