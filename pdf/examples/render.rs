//! أداة تحقق: يقرأ سجلات JSON ويكتب PDF بنفس خطوط التطبيق.
//! الاستخدام: render <records.json> <out.pdf> <assets-dir>

use std::fs;

use donor_pdf::layout::Logos;
use donor_pdf::{render_pdf, FontBytes};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("الاستخدام: render <records.json> <out.pdf> <assets-dir>");
        std::process::exit(2);
    }
    let records_text = fs::read_to_string(&args[1]).expect("ملف السجلات");
    let parsed: serde_json::Value = serde_json::from_str(&records_text).expect("JSON");
    let records: Vec<serde_json::Value> = match parsed {
        serde_json::Value::Array(a) => a,
        other => vec![other],
    };
    let assets = &args[3];
    let font = |name: &str| {
        fs::read(format!("{assets}/fonts/{name}")).unwrap_or_else(|e| panic!("خط {name}: {e}"))
    };
    let fonts = FontBytes {
        ui: font("SegoeUI-Bold.ttf"),
        org: font("Tajawal-Bold.ttf"),
        coop: font("Alexandria-Regular.ttf"),
        title: font("Cairo-Black.ttf"),
        name: font("NotoKufiArabic-Regular.ttf"),
        notes: font("Changa-Regular.ttf"),
        emoji: fs::read(format!("{assets}/fonts/NotoEmoji-Regular.ttf")).ok(),
    };
    let logos = Logos {
        default_logo: fs::read(format!("{assets}/images/logo_default.jpg")).ok(),
        noor_logo: fs::read(format!("{assets}/images/logo_noor.jpg")).ok(),
    };
    let out = render_pdf(&records, &fonts, &logos).expect("توليد PDF");
    fs::write(&args[2], &out.bytes).expect("كتابة");
    println!(
        "كتبت {} ({} بايت، {} صفحة){}",
        args[2],
        out.bytes.len(),
        out.pages,
        if out.warnings.is_empty() {
            String::new()
        } else {
            format!(" تحذيرات: {}", out.warnings.join(" | "))
        }
    );
}
