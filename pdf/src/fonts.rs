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
    /// كل رقم حرف -> النص الأصلي اللي جاله (لخريطة ToUnicode)
    pub chars: Vec<(u16, String)>,
    /// مجموعات الحروف: (النص الأصلي للمجموعة، أرقام الحروف في glyphs) — بتتكتب
    /// في الـPDF كنص بديل عشان النسخ يطلع الحرف الحقيقي.
    pub clusters: Vec<(Option<String>, Vec<usize>)>,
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

    fn shape_run(&self, text: &str, rtl: bool) -> Vec<(u16, i32, i32, i32, u32)> {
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
            .map(|(i, p)| (i.glyph_id as u16, p.x_offset, p.y_offset, p.x_advance, i.cluster))
            .collect()
    }

    /// يشكّل سطر ويجهّزه للرسم: الحروف بترتيب بصري من الشمال لليمين مع عرضه بالملّي.
    pub fn shape_line(&self, text: &str, size_pt: f64) -> LineShape {
        let unit_mm = size_pt * MM_PER_PT / self.upem as f64;
        let mut glyphs: Vec<Glyph> = Vec::new();
        let mut missing: Vec<u32> = Vec::new();
        let mut chars: Vec<(u16, String)> = Vec::new();
        let mut cluster_marks: Vec<(Option<String>, Vec<usize>)> = Vec::new();
        let mut pen = 0.0f64;
        if text.is_empty() {
            return LineShape { glyphs, width_mm: 0.0, missing, chars, clusters: Vec::new() };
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
                        cluster_marks.push((Some(ch.to_string()), vec![glyphs.len() - 1]));
                        pen += adv;
                    }
                }
                continue;
            }
            // نطاق كل حرف في النص الأصلي: من بداية الـcluster بتاعه لبداية اللي بعده.
            // بعض الخطوط بتطلع أكتر من شكل للحرف في نفس المكان؛ بنختار اللي عليه العرض
            // الحقيقي (الشكل الأساسي) عشان خريطة النسخ تطلع صح.
            let mut clusters: Vec<u32> = shaped.iter().map(|g| g.4).collect();
            clusters.sort_unstable();
            clusters.dedup();
            let mut groups: Vec<(u32, Vec<usize>)> = Vec::new();
            for (i, g) in shaped.iter().enumerate() {
                match groups.last_mut() {
                    Some((c, idx)) if *c == g.4 => idx.push(i),
                    _ => groups.push((g.4, vec![i])),
                }
            }
            let mut run_marks: Vec<(Option<String>, Vec<usize>)> = Vec::new();
            for (cluster, idxs) in &groups {
                let best = idxs
                    .iter()
                    .copied()
                    .max_by_key(|i| shaped[*i].3.abs())
                    .unwrap_or(idxs[0]);
                let start = *cluster as usize;
                let end = clusters
                    .iter()
                    .find(|c| **c > *cluster)
                    .map(|c| *c as usize)
                    .unwrap_or(run_text.len());
                let mut src: Option<String> = None;
                if start < end && end <= run_text.len() {
                    let s = run_text[start..end].to_string();
                    if !s.trim().is_empty() {
                        let gid = shaped[best].0;
                        if !chars.iter().any(|(g, _)| *g == gid) {
                            chars.push((gid, s.clone()));
                        }
                        src = Some(s);
                    }
                }
                run_marks.push((src, idxs.clone()));
            }
            let shaped_len = shaped.len();
            for (gid, xo, yo, adv, _cluster) in shaped {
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
            let base = glyphs.len() - shaped_len;
            for (src, idxs) in run_marks {
                cluster_marks.push((src, idxs.into_iter().map(|i| base + i).collect()));
            }
        }
        LineShape { glyphs, width_mm: pen, missing, chars, clusters: cluster_marks }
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

    /// خريطة معكوسة: رقم الحرف -> الحروف الأصلية بتاعته (للنسخ من الـPDF).
    /// بنفضّل الحروف العادية على أشكال العرض، ولام-ألف بترجع حرفين.
    pub fn unicode_map(&self) -> Vec<Vec<u32>> {
        let mut map: Vec<Vec<u32>> = vec![Vec::new(); self.num_glyphs as usize];
        if let Ok(face) = Face::parse(&self.data, 0) {
            if let Some(cmap) = face.tables().cmap {
                for subtable in cmap.subtables {
                    if !subtable.is_unicode() {
                        continue;
                    }
                    subtable.codepoints(|cp| {
                        if let Some(gid) = subtable.glyph_index(cp) {
                            let idx = gid.0 as usize;
                            if idx >= map.len() {
                                return;
                            }
                            // بنفضّل أصغر كود: الحروف الأساسية قبل الأشكال (FB50+)
                            // وقبل البدائل الكردية/الأردية اللي بتشير لنفس الحرف.
                            let score = |c: u32| if c >= 0xFB50 { 0x10_0000 + c } else { c };
                            let better = map[idx].is_empty()
                                || score(cp) < score(map[idx][0]);
                            if better {
                                map[idx] = vec![cp];
                            }
                        }
                    });
                }
            }
        }
        // أشكال العرض اللي مالهاش حرف عادي -> نرجّعها لأصلها
        for entry in map.iter_mut() {
            if entry.len() == 1 {
                if let Some(mut base) = crate::arabic_forms::base_of_form(entry[0]) {
                    // الحروف بتتكتب في الـPDF بترتيب بصري، والقارئ بيعكس السطر العربي،
                    // فلازم حروف الليجاتشر (لام-ألف) تتكتب معكوسة عشان تطلع صح بعد النسخ.
                    if base.len() > 1 {
                        base.reverse();
                    }
                    *entry = base;
                }
            }
        }
        map
    }

    /// يحوّل الخط لملف جاهز للكتابة في الـ PDF.
    pub fn to_font_file(&self) -> crate::pdf::FontFile {
        let face = Face::parse(&self.data, 0).expect("خط مقروء");
        let bb = face.global_bounding_box();
        crate::pdf::FontFile {
            name: self.label.clone(),
            data: self.data.clone(),
            upem: self.upem,
            advances: self.advances.clone(),
            cids: Vec::new(),
            cid_text: Vec::new(),
            bbox: [bb.x_min, bb.y_min, bb.x_max, bb.y_max],
            ascent: face.ascender(),
            descent: face.descender(),
            cap_height: face.capital_height().unwrap_or(face.ascender()),
        }
    }
}
