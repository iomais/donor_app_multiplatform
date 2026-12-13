// ============================================================
// بصمة الكوميت اللي اتبنى منها الكور — بتتحقن جوه المكتبة نفسها
// عشان tool/check_so_fresh.sh يعرف يرفض مكتبة قديمة قبل أي بناء.
// ============================================================
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let head = git(&["rev-parse", "HEAD"]).unwrap_or_else(|| "unknown".to_string());
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"])
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    let fingerprint = if dirty { format!("{head}-dirty") } else { head };
    println!("cargo:rustc-env=DONOR_GIT_COMMIT={fingerprint}");
    // أي تغيير في الفرع/الكوميت لازم يعيد تشغيل السكربت ده
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/refs/heads");
    println!("cargo:rerun-if-changed=../.git/packed-refs");
    println!("cargo:rerun-if-changed=build.rs");
}
