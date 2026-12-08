//! اختبارات الصفحة: نفس قرارات التخطيط اللي في pdf_builder.dart، وملف PDF صالح.

use std::fs;
use std::path::PathBuf;

use donor_pdf::layout::Logos;
use donor_pdf::{is_landscape, render_pdf, FontBytes};
use serde_json::{json, Value};

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets")
}

fn fonts() -> FontBytes {
    let a = assets();
    let f = |n: &str| fs::read(a.join("fonts").join(n)).expect("خط");
    FontBytes {
        ui: f("SegoeUI-Bold.ttf"),
        org: f("Tajawal-Bold.ttf"),
        coop: f("Alexandria-Regular.ttf"),
        title: f("Cairo-Black.ttf"),
        name: f("NotoKufiArabic-Regular.ttf"),
        notes: f("Changa-Regular.ttf"),
        emoji: Some(f("NotoEmoji-Regular.ttf")),
    }
}

fn logos() -> Logos {
    let a = assets();
    Logos {
        default_logo: fs::read(a.join("images/logo_default.jpg")).ok(),
        noor_logo: fs::read(a.join("images/logo_noor.jpg")).ok(),
    }
}

/// رسالته اللي فيها «لكل من» + الدعاء.
fn long_record() -> Value {
    json!({
        "category": "ذبائح امه واحده",
        "coop": "فريق \"ومما رزقناهم ينفقون\"",
        "quantity": "1",
        "animal": "خروف",
        "purpose": "صدقة",
        "intention": "الشفاء والعافية",
        "title1": "",
        "code": "UW-1208-1",
        "donors": [
            {"sook": "", "title1": "", "title2": "", "name": "نجاة ابو النور أمين", "gender": ""},
            {"sook": "", "title1": "", "title2": "", "name": "رنا رضا صالح", "gender": ""}
        ],
        "body_text": "شفاء لا يغادر سقما والحفظ من كل سوء، والدعاء لهما كثيرا",
        "timestamp": "2026-12-08T10:00:00"
    })
}

/// سجل قصير: بيتطبع صفحة عرض متلفلفة زي أندرويد.
fn short_record() -> Value {
    json!({
        "category": "ذبائح امه واحده",
        "coop": "",
        "quantity": "1",
        "animal": "خروف",
        "purpose": "عقيقة",
        "intention": "",
        "title1": "",
        "code": "UW-1208-2",
        "donors": [{"sook": "1", "title1": "", "title2": "الحاج", "name": "محمد السيد أحمد", "gender": "ذكر"}],
        "body_text": "",
        "timestamp": "2026-12-08T11:00:00"
    })
}

#[test]
fn landscape_rule_matches_android() {
    let f = fonts();
    assert!(!is_landscape(&f, &long_record()).unwrap(), "السجل الطويل لازم يطلع طولي");
    assert!(is_landscape(&f, &short_record()).unwrap(), "السجل القصير لازم يطلع عرضي");
}

#[test]
fn renders_one_page_per_record() {
    let f = fonts();
    let l = logos();
    let out = render_pdf(&[long_record(), short_record()], &f, &l).unwrap();
    assert_eq!(out.pages, 2);
    assert!(out.bytes.starts_with(b"%PDF-1.4"));
    assert!(out.warnings.is_empty(), "تحذيرات: {:?}", out.warnings);
    let text = String::from_utf8_lossy(&out.bytes);
    assert!(text.contains("/Count 2"));
}

#[test]
fn every_font_role_is_embedded() {
    let f = fonts();
    let out = render_pdf(&[long_record()], &f, &logos()).unwrap();
    let text = String::from_utf8_lossy(&out.bytes);
    for name in [
        "SegoeUI-Bold",
        "Tajawal-Bold",
        "Alexandria-Regular",
        "Cairo-Black",
        "NotoKufiArabic-Regular",
        "Changa-Regular",
        "NotoEmoji-Regular",
    ] {
        assert!(text.contains(name), "الخط {name} مش مضمّن");
    }
    assert!(text.contains("/FontFile2"));
    assert!(text.contains("/Identity-H"));
}

#[test]
fn missing_emoji_font_still_works() {
    let mut f = fonts();
    f.emoji = None;
    let out = render_pdf(&[long_record()], &f, &logos()).unwrap();
    assert_eq!(out.pages, 1);
}

#[test]
fn no_logo_still_works() {
    let out = render_pdf(&[long_record()], &fonts(), &Logos::default()).unwrap();
    assert_eq!(out.pages, 1);
}

#[test]
fn record_without_donors_or_notes() {
    let rec = json!({"code": "X-1", "quantity": "1", "animal": "خروف", "purpose": "أضحية", "donors": []});
    let out = render_pdf(&[rec], &fonts(), &logos()).unwrap();
    assert_eq!(out.pages, 1);
}
