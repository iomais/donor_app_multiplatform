//! تشكيل العربية وترتيب الاتجاه: rustybuzz للتشكيل، unicode-bidi لترتيب الأسطر.
//! القياس بنفس طريقة باكدج pdf في دارت: مجموع عروض الحروف (من غير كرننج).

use rustybuzz::{Direction, Face as HbFace, UnicodeBuffer};
use ttf_parser::{Face, GlyphId};
use unicode_bidi::BidiInfo;

pub const MM_PER_PT: f64 = 25.4 / 72.0;

pub struct FontFace {
    pub data: Vec<u8>,
    pub upem: u16,
    advances: Vec<u16>,
    pub num_glyphs: u16,
    pub label: String,
    /// هل الخط عنده جداول تشكيل عربية (GSUB)؟ لو لأ بنحوّل الحروف لأشكالها قبل الرسم.
    pub shapes_arabic: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub gid: u16,
    /// بداية الحرف على السطر (ملّي) من أول السطر ناحية اليسار
    pub pen_mm: f64,
    pub x_off_mm: f64,
    pub y_off_mm: f64,
}

pub struct LineShape {
    pub glyphs: Vec<Glyph>,
    pub width_mm: f64,
    /// حروف الخط مش موجودة (U+XXXX)
    pub missing: Vec<u32>,
}

/// هل الخط بيشكّل العربية بنفسه؟ بنقارن شكل اللام لوحدها بشكلها في أول كلمة.
fn probe_arabic_shaping(data: &[u8]) -> bool {
    let face = match HbFace::from_slice(data, 0) {
        Some(f) => f,
        None => return false,
    };
    let shape = |text: &str| -> Vec<u16> {
        let mut buf = UnicodeBuffer::new();
        buf.push_str(text);
        buf.set_direction(Direction::RightToLeft);
        buf.guess_segment_properties();
        let out = rustybuzz::shape(&face, &[], buf);
        out.glyph_infos().iter().map(|i| i.glyph_id as u16).collect()
    };
    let single = shape("\u{0644}");
    let context = shape("\u{0644}\u{0628}");
    if single.is_empty() || context.is_empty() {
        return false;
    }
    context.iter().any(|g| *g != single[0] && *g != 0)
}

impl FontFace {
    pub fn new(data: Vec<u8>, label: &str) -> Result<Self, String> {
        let face = Face::parse(&data, 0).map_err(|e| format!("خط {label}: {e:?}"))?;
        let upem = face.units_per_em();
        let num_glyphs = face.number_of_glyphs();
        let mut advances = Vec::with_capacity(num_glyphs as usize);
        for gid in 0..num_glyphs {
            advances.push(face.glyph_hor_advance(GlyphId(gid)).unwrap_or(0));
        }
        let shapes_arabic = probe_arabic_shaping(&data);
        Ok(Self { data, upem, advances, num_glyphs, label: label.to_string(), shapes_arabic })
    }

    pub fn advance_units(&self, gid: u16) -> f64 {
        *self.advances.get(gid as usize).unwrap_or(&0) as f64
    }

    fn shape_run(&self, text: &str, rtl: bool) -> Vec<(u16, i32, i32, i32)> {
        let face = match HbFace::from_slice(&self.data, 0) {
            Some(f) => f,
            None => return Vec::new(),
        };
        let mut buf = UnicodeBuffer::new();
        buf.push_str(text);
        buf.set_direction(if rtl { Direction::RightToLeft } else { Direction::LeftToRight });
        buf.guess_segment_properties();
        // من غير أي ميزات: القياس بمجموع عروض الحروف زي باكدج pdf في دارت،
        // ودي كمان بتحافظ على ترتيب الحروف البصري في الأسطر العربية.
        let out = rustybuzz::shape(&face, &[], buf);
        out.glyph_infos()
            .iter()
            .zip(out.glyph_positions().iter())
            .map(|(i, p)| (i.glyph_id as u16, p.x_offset, p.y_offset, p.x_advance))
            .collect()
    }

    /// يشكّل سطر ويجهّزه للرسم: الحروف بترتيب بصري من الشمال لليمين مع عرضه بالملّي.
    pub fn shape_line(&self, text: &str, size_pt: f64) -> LineShape {
        let unit_mm = size_pt * MM_PER_PT / self.upem as f64;
        let mut glyphs: Vec<Glyph> = Vec::new();
        let mut missing: Vec<u32> = Vec::new();
        let mut pen = 0.0f64;
        if text.is_empty() {
            return LineShape { glyphs, width_mm: 0.0, missing };
        }
        let bidi = BidiInfo::new(text, None);
        let mut runs: Vec<(bool, std::ops::Range<usize>)> = Vec::new();
        if let Some(para) = bidi.paragraphs.first() {
            let (levels, ranges) = bidi.visual_runs(para, para.range.clone());
            for (level, range) in levels.iter().zip(ranges.iter()) {
                runs.push((level.is_rtl(), range.clone()));
            }
        }
        if runs.is_empty() {
            runs.push((false, 0..text.len()));
        }
        for (rtl, range) in runs {
            let slice = &text[range];
            if slice.is_empty() {
                continue;
            }
            let run_text = if self.shapes_arabic {
                slice.to_string()
            } else {
                crate::arabic_forms::to_forms(slice)
            };
            let shaped = self.shape_run(&run_text, rtl);
            if shaped.is_empty() {
                // نص مفيهوش حروف ظاهرة: نقيسه بالمسافات
                for ch in slice.chars() {
                    if let Some(gid) = Face::parse(&self.data, 0)
                        .ok()
                        .and_then(|f| f.glyph_index(ch))
                    {
                        let adv = self.advance_units(gid.0) * unit_mm;
                        glyphs.push(Glyph { gid: gid.0, pen_mm: pen, x_off_mm: 0.0, y_off_mm: 0.0 });
                        pen += adv;
                    }
                }
                continue;
            }
            for (gid, xo, yo, adv) in shaped {
                if gid == 0 {
                    missing.push(0);
                }
                glyphs.push(Glyph {
                    gid,
                    pen_mm: pen,
                    x_off_mm: xo as f64 * unit_mm,
                    y_off_mm: yo as f64 * unit_mm,
                });
                pen += adv as f64 * unit_mm;
            }
        }
        LineShape { glyphs, width_mm: pen, missing }
    }

    /// عرض نص بالملّي (بدون رسم).
    pub fn width_mm(&self, text: &str, size_pt: f64) -> f64 {
        self.shape_line(text, size_pt).width_mm
    }

    pub fn has_char(&self, ch: char) -> bool {
        Face::parse(&self.data, 0)
            .ok()
            .and_then(|f| f.glyph_index(ch))
            .is_some()
    }

    pub fn supports_all(&self, text: &str) -> bool {
        text.chars().all(|c| self.has_char(c) || c.is_whitespace() || (c as u32) < 0x20)
    }

    /// يحوّل الخط لملف جاهز للكتابة في الـ PDF (مع الحروف المستخدمة بس).
    pub fn to_font_file(&self, used: std::collections::BTreeSet<u16>) -> crate::pdf::FontFile {
        let face = Face::parse(&self.data, 0).expect("خط مقروء");
        let bb = face.global_bounding_box();
        crate::pdf::FontFile {
            data: self.data.clone(),
            upem: self.upem,
            advances: self.advances.clone(),
            used,
            bbox: [bb.x_min, bb.y_min, bb.x_max, bb.y_max],
            ascent: face.ascender(),
            descent: face.descender(),
            cap_height: face.capital_height().unwrap_or(face.ascender()),
        }
    }
}
