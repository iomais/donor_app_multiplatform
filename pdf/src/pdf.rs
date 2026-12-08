//! كتابة ملف PDF من الصفر: كائنات، خطوط TrueType مضمّنة بمعرّفات الحروف (Identity-H)،
//! صور JPEG/PNG، ومجرى أوامر رسم.

use std::collections::BTreeSet;

use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::Write;

pub const MM: f64 = 72.0 / 25.4; // ملّي -> نقطة

pub fn deflate(data: &[u8]) -> Vec<u8> {
    let mut e = ZlibEncoder::new(Vec::new(), Compression::best());
    e.write_all(data).expect("zlib");
    e.finish().expect("zlib")
}

// ------------------------------------------------------------------ كائنات

pub struct Pdf {
    objects: Vec<Option<Vec<u8>>>,
}

impl Pdf {
    pub fn new() -> Self {
        Self { objects: Vec::new() }
    }

    pub fn reserve(&mut self) -> usize {
        self.objects.push(None);
        self.objects.len() // 1-based
    }

    pub fn put(&mut self, id: usize, body: Vec<u8>) {
        self.objects[id - 1] = Some(body);
    }

    pub fn add(&mut self, body: Vec<u8>) -> usize {
        self.objects.push(Some(body));
        self.objects.len()
    }

    pub fn add_stream(&mut self, dict_extra: &str, data: &[u8], compress: bool) -> usize {
        let (payload, filter) = if compress {
            (deflate(data), " /Filter /FlateDecode")
        } else {
            (data.to_vec(), "")
        };
        let mut body = Vec::new();
        body.extend_from_slice(
            format!("<< /Length {}{}{} >>\nstream\n", payload.len(), filter, dict_extra)
                .as_bytes(),
        );
        body.extend_from_slice(&payload);
        body.extend_from_slice(b"\nendstream");
        self.add(body)
    }

    pub fn finish(self, root: usize) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = vec![0usize; self.objects.len() + 1];
        for (i, obj) in self.objects.iter().enumerate() {
            let id = i + 1;
            offsets[id] = out.len();
            out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
            match obj {
                Some(body) => out.extend_from_slice(body),
                None => out.extend_from_slice(b"null"),
            }
            out.extend_from_slice(b"\nendobj\n");
        }
        let xref_pos = out.len();
        let count = self.objects.len() + 1;
        out.extend_from_slice(format!("xref\n0 {count}\n").as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for id in 1..count {
            out.extend_from_slice(format!("{:010} 00000 n \n", offsets[id]).as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {count} /Root {root} 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n"
            )
            .as_bytes(),
        );
        out
    }
}

// ------------------------------------------------------------------ خطوط

/// خط مضمّن: بيانات TTF + معرّفات الحروف المستخدمة (لعرض /W) + جدول العروض.
pub struct FontFile {
    /// اسم الخط في الـPDF — لازم يكون مختلف لكل خط عشان برامج القراءة متخلطش الخرائط
    pub name: String,
    pub data: Vec<u8>,
    pub upem: u16,
    pub advances: Vec<u16>,
    pub used: BTreeSet<u16>,
    pub bbox: [i16; 4],
    pub ascent: i16,
    pub descent: i16,
    pub cap_height: i16,
    /// خريطة معكوسة: رقم الحرف -> الحروف الأصلية (بتتكتب في /ToUnicode)
    pub unicode: Vec<Vec<u32>>,
    /// النص الأصلي اللي كل رقم حرف جاله وقت التشكيل (أدق من عكس الـcmap)
    pub chars: Vec<(u16, String)>,
}

impl FontFile {
    pub fn advance_units(&self, gid: u16) -> f64 {
        *self.advances.get(gid as usize).unwrap_or(&0) as f64
    }

    pub fn mark_used(&mut self, gid: u16) {
        self.used.insert(gid);
    }

    /// يكتب كائنات الخط ويرجّع معرّف كائن Type0.
    pub fn write(&self, pdf: &mut Pdf) -> usize {
        let mut widths = String::new();
        for gid in &self.used {
            let w = (*self.advances.get(*gid as usize).unwrap_or(&0) as f64 * 1000.0
                / self.upem as f64)
                .round() as i64;
            widths.push_str(&format!("{} [{}] ", gid, w));
        }
        let file_id = pdf.add_stream(
            &format!(" /Length1 {}", self.data.len()),
            &self.data,
            true,
        );
        let scale = |v: i16| (v as f64 * 1000.0 / self.upem as f64).round() as i64;
        let desc_id = pdf.add(
            format!(
                "<< /Type /FontDescriptor /FontName /{} /Flags 4 /FontBBox [{} {} {} {}] \
                 /ItalicAngle 0 /Ascent {} /Descent {} /CapHeight {} /StemV 80 /FontFile2 {} 0 R >>",
                self.name,
                scale(self.bbox[0]),
                scale(self.bbox[1]),
                scale(self.bbox[2]),
                scale(self.bbox[3]),
                scale(self.ascent),
                scale(self.descent),
                scale(self.cap_height.max(0)),
                file_id
            )
            .into_bytes(),
        );
        let tou_id = if self.used.is_empty() {
            None
        } else {
            let entries: Vec<(u16, Vec<u32>)> = self
                .used
                .iter()
                .filter_map(|gid| {
                    // الأولوية للنص الأصلي اللي اتشكّل منه الحرف
                    if let Some((_, src)) = self.chars.iter().find(|(g, _)| g == gid) {
                        let mut cps: Vec<u32> = src.chars().map(|c| c as u32).collect();
                        // الليجاتشر العربي (لام-ألف) بيتكتب بترتيب بصري عشان
                        // النسخ يطلع صح بعد ما القارئ يعكس السطر.
                        let arabic = cps.iter().all(|c| (0x0600..=0x06FF).contains(c));
                        if cps.len() > 1 && arabic {
                            cps.reverse();
                        }
                        if !cps.is_empty() {
                            return Some((*gid, cps));
                        }
                    }
                    // لو عندنا نص أصلي للخط ده، منستخدمش عكس الـcmap خالص:
                    // الأشكال الزيادة (اللي مالهاش نص) بتتسيب من غير خريطة عشان
                    // ماتطلعش حروف غلط في النسخ.
                    if !self.chars.is_empty() {
                        return None;
                    }
                    let cps = self.unicode.get(*gid as usize)?;
                    if cps.is_empty() {
                        None
                    } else {
                        Some((*gid, cps.clone()))
                    }
                })
                .collect();
            if entries.is_empty() {
                None
            } else {
                Some(pdf.add_stream("", &tounicode_cmap(&entries), true))
            }
        };
        let cid_id = pdf.add(
            format!(
                "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{} \
                 /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> \
                 /FontDescriptor {} 0 R /DW 1000 /W [{}] /CIDToGIDMap /Identity >>",
                self.name, desc_id, widths
            )
            .into_bytes(),
        );
        let tou = match tou_id {
            Some(id) => format!(" /ToUnicode {id} 0 R"),
            None => String::new(),
        };
        pdf.add(
            format!(
                "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H \
                 /DescendantFonts [{} 0 R]{} >>",
                self.name, cid_id, tou
            )
            .into_bytes(),
        )
    }
}

/// خريطة ToUnicode: بتربط رقم كل حرف بالحروف الأصلية بتاعته،
/// عشان النص يتحدد ويتنسخ من الـPDF صح (والعربي يطلع حروف عادية مش أشكال).
fn tounicode_cmap(entries: &[(u16, Vec<u32>)]) -> Vec<u8> {
    fn utf16(cps: &[u32]) -> String {
        let mut out = String::new();
        for cp in cps {
            if *cp <= 0xFFFF {
                out.push_str(&format!("{:04X}", cp));
            } else {
                let v = *cp - 0x1_0000;
                let hi = 0xD800 + (v >> 10);
                let lo = 0xDC00 + (v & 0x3FF);
                out.push_str(&format!("{:04X}{:04X}", hi, lo));
            }
        }
        out
    }
    let mut s = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
         /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
         1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    for chunk in entries.chunks(100) {
        s.push_str(&format!("{} beginbfchar\n", chunk.len()));
        for (gid, cps) in chunk {
            s.push_str(&format!("<{:04X}> <{}>\n", gid, utf16(cps)));
        }
        s.push_str("endbfchar\n");
    }
    s.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    s.into_bytes()
}

// ------------------------------------------------------------------ صور

pub struct ImageFile {
    pub width: u32,
    pub height: u32,
    pub kind: ImageKind,
}

pub enum ImageKind {
    /// JPEG جاهز: يتحط كما هو بـ DCTDecode.
    Jpeg { data: Vec<u8>, components: u8 },
    /// بكسلات RGB خام.
    Rgb { data: Vec<u8> },
}

impl ImageFile {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
            let (w, h, comps) = jpeg_size(bytes)?;
            return Some(Self {
                width: w,
                height: h,
                kind: ImageKind::Jpeg { data: bytes.to_vec(), components: comps },
            });
        }
        if bytes.len() > 8 && bytes[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
            let dec = png::Decoder::new(bytes);
            let mut reader = dec.read_info().ok()?;
            let mut buf = vec![0u8; reader.output_buffer_size()];
            let info = reader.next_frame(&mut buf).ok()?;
            let (w, h) = (info.width, info.height);
            let rgb = match info.color_type {
                png::ColorType::Rgb => buf[..info.buffer_size()].to_vec(),
                png::ColorType::Rgba => {
                    let mut v = Vec::with_capacity((w * h * 3) as usize);
                    for px in buf[..info.buffer_size()].chunks_exact(4) {
                        v.extend_from_slice(&px[..3]);
                    }
                    v
                }
                png::ColorType::Grayscale => {
                    let mut v = Vec::with_capacity((w * h * 3) as usize);
                    for px in buf[..info.buffer_size()].iter() {
                        v.extend_from_slice(&[*px, *px, *px]);
                    }
                    v
                }
                _ => return None,
            };
            return Some(Self { width: w, height: h, kind: ImageKind::Rgb { data: rgb } });
        }
        None
    }

    pub fn write(&self, pdf: &mut Pdf) -> usize {
        match &self.kind {
            ImageKind::Jpeg { data, components } => {
                let cs = match components {
                    1 => "/DeviceGray",
                    4 => "/DeviceCMYK",
                    _ => "/DeviceRGB",
                };
                pdf.add_stream(
                    &format!(
                        " /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace {} \
                         /BitsPerComponent 8 /Filter /DCTDecode",
                        self.width, self.height, cs
                    ),
                    data,
                    false,
                )
            }
            ImageKind::Rgb { data } => pdf.add_stream(
                &format!(
                    " /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB \
                     /BitsPerComponent 8",
                    self.width, self.height
                ),
                data,
                true,
            ),
        }
    }
}

/// أبعاد JPEG وعدد المكوّنات من علامة SOF.
fn jpeg_size(d: &[u8]) -> Option<(u32, u32, u8)> {
    let mut i = 2usize;
    while i + 9 < d.len() {
        if d[i] != 0xFF {
            i += 1;
            continue;
        }
        let marker = d[i + 1];
        if marker == 0xD8 || marker == 0xD9 || (0xD0..=0xD7).contains(&marker) {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([d[i + 2], d[i + 3]]) as usize;
        if (0xC0..=0xCF).contains(&marker) && marker != 0xC4 && marker != 0xC8 && marker != 0xCC {
            let comps = d[i + 9];
            let h = u16::from_be_bytes([d[i + 5], d[i + 6]]) as u32;
            let w = u16::from_be_bytes([d[i + 7], d[i + 8]]) as u32;
            return Some((w, h, comps));
        }
        i += 2 + len;
    }
    None
}

// ------------------------------------------------------------------ مجرى الرسم

pub struct Page {
    pub ops: Vec<u8>,
}

impl Page {
    pub fn new() -> Self {
        Self { ops: Vec::new() }
    }

    fn raw(&mut self, s: &str) {
        self.ops.extend_from_slice(s.as_bytes());
        self.ops.push(b'\n');
    }

    pub fn save(&mut self) {
        self.raw("q");
    }

    pub fn restore(&mut self) {
        self.raw("Q");
    }

    pub fn transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.raw(&format!("{a} {b} {c} {d} {e} {f} cm"));
    }

    pub fn fill_color(&mut self, (r, g, b): (u8, u8, u8)) {
        self.raw(&format!("{:.4} {:.4} {:.4} rg", r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0));
    }

    pub fn stroke_color(&mut self, (r, g, b): (u8, u8, u8)) {
        self.raw(&format!("{:.4} {:.4} {:.4} RG", r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0));
    }

    pub fn line_width(&mut self, w_pt: f64) {
        self.raw(&format!("{w_pt:.4} w"));
    }

    /// مستطيل بزوايا مدوّرة: (x,y) أسفل-يسار بالنقاط.
    pub fn rrect_path(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64) {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let k = r * 0.5522847498;
        let (x1, y1) = (x + w, y + h);
        let mut s = String::new();
        s.push_str(&format!("{:.4} {:.4} m\n", x + r, y));
        s.push_str(&format!("{:.4} {:.4} l\n", x1 - r, y));
        s.push_str(&format!("{:.4} {:.4} {:.4} {:.4} {:.4} {:.4} c\n", x1 - r + k, y, x1, y + r - k, x1, y + r));
        s.push_str(&format!("{:.4} {:.4} l\n", x1, y1 - r));
        s.push_str(&format!("{:.4} {:.4} {:.4} {:.4} {:.4} {:.4} c\n", x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1));
        s.push_str(&format!("{:.4} {:.4} l\n", x + r, y1));
        s.push_str(&format!("{:.4} {:.4} {:.4} {:.4} {:.4} {:.4} c\n", x + r - k, y1, x, y1 - r + k, x, y1 - r));
        s.push_str(&format!("{:.4} {:.4} l\n", x, y + r));
        s.push_str(&format!("{:.4} {:.4} {:.4} {:.4} {:.4} {:.4} c\n", x, y + r - k, x + r - k, y, x + r, y));
        s.push_str("h");
        self.raw(&s);
    }

    pub fn fill(&mut self) {
        self.raw("f");
    }

    pub fn stroke(&mut self) {
        self.raw("S");
    }

    pub fn fill_and_stroke(&mut self) {
        self.raw("B");
    }

    pub fn image(&mut self, name: &str, x_pt: f64, y_pt: f64, w_pt: f64, h_pt: f64) {
        self.save();
        self.transform(w_pt, 0.0, 0.0, h_pt, x_pt, y_pt);
        self.raw(&format!("/{name} Do"));
        self.restore();
    }

    /// سطر من الحروف: (x, y) بداية السطر على الأساس بالنقاط، والحروف بمعرّفاتها.
    /// كل حرف ليه إزاحة (لعلامات التشكيل) بيتحط لوحده.
    pub fn glyph_run(
        &mut self,
        font_name: &str,
        size_pt: f64,
        glyphs: &[(u16, f64, f64, f64)], // (gid, x_off_pt, y_off_pt, x_pt_pen)
        x0_pt: f64,
        y0_pt: f64,
        fake_bold: bool,
    ) {
        if glyphs.is_empty() {
            return;
        }
        self.raw("BT");
        self.raw(&format!("/{font_name} {size_pt:.4} Tf"));
        if fake_bold {
            self.raw("2 Tr");
            // نفس kFakeBoldStroke في pdf_builder.dart: سماكة الحد 3% من حجم الخط
            self.line_width(size_pt * 0.03);
        }
        let mut i = 0usize;
        while i < glyphs.len() {
            let (_, xo, yo, _) = glyphs[i];
            if xo == 0.0 && yo == 0.0 {
                let mut hex = String::new();
                let start_x = glyphs[i].3;
                while i < glyphs.len() && glyphs[i].1 == 0.0 && glyphs[i].2 == 0.0 {
                    hex.push_str(&format!("{:04X}", glyphs[i].0));
                    i += 1;
                }
                self.raw(&format!(
                    "1 0 0 1 {:.4} {:.4} Tm",
                    x0_pt + start_x * MM,
                    y0_pt
                ));
                self.raw(&format!("<{hex}> Tj"));
            } else {
                let (gid, _, _, pen) = glyphs[i];
                self.raw(&format!(
                    "1 0 0 1 {:.4} {:.4} Tm",
                    x0_pt + (pen + xo) * MM,
                    y0_pt + yo * MM
                ));
                self.raw(&format!("<{:04X}> Tj", gid));
                i += 1;
            }
        }
        if fake_bold {
            self.raw("0 Tr");
        }
        self.raw("ET");
    }
}
