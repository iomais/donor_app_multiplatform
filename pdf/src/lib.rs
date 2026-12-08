//! PDF الطباعة في راست: نفس صفحة تطبيق أندرويد بالظبط.
//!
//! الإدخال: سجلات (JSON) + بايتات الخطوط + لوجوهات المؤسسة.
//! الإخراج: بايتات PDF، صفحة لكل سجل.

pub mod arabic_forms;
mod arabic_forms_data;
pub mod fonts;
pub mod layout;
pub mod pdf;
pub mod texts;

use serde_json::Value;

use fonts::FontFace;
use layout::{FontSet, Logos, Sheet, ROLES};
use pdf::{Pdf, MM};

/// بايتات الخطوط اللي كل منصة بتمرّرها (خط لكل دور، زي pdf_builder.dart).
pub struct FontBytes {
    /// SegoeUI-Bold: الكود وأرقام التواصل
    pub ui: Vec<u8>,
    /// Tajawal-Bold: اسم المؤسسة
    pub org: Vec<u8>,
    /// Alexandria-Regular: سطر التعاون
    pub coop: Vec<u8>,
    /// Cairo-Black: العنوان ومربع الصك
    pub title: Vec<u8>,
    /// NotoKufiArabic-Regular: أسماء المتبرعين
    pub name: Vec<u8>,
    /// Changa-Regular: الملاحظات والدعاء
    pub notes: Vec<u8>,
    /// NotoEmoji-Regular (اختياري): رمز الدعاء
    pub emoji: Option<Vec<u8>>,
}

pub struct Output {
    pub bytes: Vec<u8>,
    pub warnings: Vec<String>,
    pub pages: usize,
}

pub fn page_size_pt() -> (f64, f64) {
    (layout::PAGE_W_MM * MM, layout::PAGE_H_MM * MM)
}

/// قرار الصفحة العرضية لسجل (نفس _isLandscape في pdf_builder.dart).
pub fn is_landscape(fonts: &FontBytes, record: &Value) -> Result<bool, String> {
    let set = build_fonts(fonts)?;
    let logos = Logos::default();
    let sheet = Sheet::new(&set, &logos);
    Ok(sheet.is_landscape(record))
}

fn build_fonts(fonts: &FontBytes) -> Result<FontSet, String> {
    Ok(FontSet {
        ui: FontFace::new(fonts.ui.clone(), "SegoeUI-Bold")?,
        org: FontFace::new(fonts.org.clone(), "Tajawal-Bold")?,
        coop: FontFace::new(fonts.coop.clone(), "Alexandria-Regular")?,
        title: FontFace::new(fonts.title.clone(), "Cairo-Black")?,
        name: FontFace::new(fonts.name.clone(), "NotoKufiArabic-Regular")?,
        notes: FontFace::new(fonts.notes.clone(), "Changa-Regular")?,
        emoji: match &fonts.emoji {
            Some(b) => Some(FontFace::new(b.clone(), "NotoEmoji-Regular")?),
            None => None,
        },
    })
}

pub fn render_pdf(records: &[Value], fonts: &FontBytes, logos: &Logos) -> Result<Output, String> {
    let set = build_fonts(fonts)?;

    let mut sheet = Sheet::new(&set, logos);
    for record in records {
        sheet.add_record(record);
    }
    let warnings = sheet.warnings.clone();

    // ---- تجميع الملف ----
    let mut pdf = Pdf::new();
    let pages_id = pdf.reserve();

    // الخطوط
    let mut font_refs: Vec<(String, usize)> = Vec::new();
    for role in ROLES {
        if let Some(face) = set.get(role) {
            let used = sheet.used_glyphs(role).clone();
            if used.is_empty() {
                continue;
            }
            let mut file = face.to_font_file(used);
            file.chars = sheet.used_chars(role).clone();
            let id = file.write(&mut pdf);
            font_refs.push((face.label.clone(), id));
        }
    }

    // الصور
    let mut image_refs: Vec<(String, usize)> = Vec::new();
    for (name, img) in sheet.images() {
        let id = img.write(&mut pdf);
        image_refs.push((name.clone(), id));
    }

    let font_dict = font_refs
        .iter()
        .map(|(n, id)| format!("/{n} {id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    let xobj_dict = image_refs
        .iter()
        .map(|(n, id)| format!("/{n} {id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    let (pw, ph) = page_size_pt();

    let mut kids: Vec<usize> = Vec::new();
    for page in &sheet.pages {
        let content_id = pdf.add_stream("", &page.ops, true);
        let page_id = pdf.add(
            format!(
                "<< /Type /Page /Parent {pages_id} 0 R /MediaBox [0 0 {pw:.4} {ph:.4}] \
                 /Resources << /Font << {font_dict} >> /XObject << {xobj_dict} >> >> \
                 /Contents {content_id} 0 R >>"
            )
            .into_bytes(),
        );
        kids.push(page_id);
    }
    let kids_str = kids
        .iter()
        .map(|id| format!("{id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    pdf.put(
        pages_id,
        format!("<< /Type /Pages /Kids [{kids_str}] /Count {} >>", kids.len()).into_bytes(),
    );
    let catalog = pdf.add(format!("<< /Type /Catalog /Pages {pages_id} 0 R >>").into_bytes());
    let bytes = pdf.finish(catalog);

    Ok(Output { bytes, warnings, pages: kids.len() })
}
