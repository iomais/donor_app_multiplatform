//! نقل حرفي لتخطيط صفحة الطباعة من `lib/pdf_builder.dart` في تطبيق أندرويد:
//! نفس المقاسات والمسافات والأحجام والألوان ومربع الصكوك، والصفحة العرضية المتلفلفة.


use serde_json::Value;

use crate::fonts::{FontFace, MM_PER_PT};
use crate::pdf::{ImageFile, Page, MM};
use crate::texts;

pub const K_PX: f64 = 25.4 / 96.0;
pub const K_PT: f64 = MM_PER_PT;

pub const PAGE_W_MM: f64 = 210.0;
pub const PAGE_H_MM: f64 = 297.0;

const LOGO_WIDTH_MM: f64 = 40.0;
const LANDSCAPE_ENABLED: bool = true;
const LANDSCAPE_MAX_LINES: usize = 4;
const TITLE_SIZE_PT_LANDSCAPE_SHRINK: f64 = 32.0;
const LANDSCAPE_BOTTOM_RESERVE_MM: f64 = 21.78;
const LANDSCAPE_CENTER_INK_ADJUST_MM: f64 = 2.5;
const LANDSCAPE_BAND_HEIGHT_MM: f64 = 111.0;
const LANDSCAPE_ROTATED_ON_PORTRAIT: bool = true;

const CARD_OUTER_PADDING_PX: f64 = 5.0;
const FRAME_BORDER_COLOR: (u8, u8, u8) = (0x29, 0xA5, 0xD9);
const FRAME_BORDER_WIDTH_PX: f64 = 3.0;
const FRAME_RADIUS_PX: f64 = 15.0;
/// أعلى، يمين، أسفل، يسار (من "9mm 8mm 8mm 8mm")
const FRAME_PADDING_MM: [f64; 4] = [9.0, 8.0, 8.0, 8.0];

const CODE_SIZE_PT: f64 = 17.0;
const ORG_SIZE_PT: f64 = 30.0;
const CONTACT_SIZE_PT: f64 = 16.0;
const COOP_SIZE_PT: f64 = 20.0;
const TITLE_SIZE_PT: f64 = 30.0;
const NAME_SIZE_PT: f64 = 33.0;
const NOTES_SIZE_PT: f64 = 13.0;

const CODE_SIZE_PT_LAND: f64 = 15.0;
const ORG_SIZE_PT_LAND: f64 = 40.0;
const CONTACT_SIZE_PT_LAND: f64 = 16.0;
const COOP_SIZE_PT_LAND: f64 = 23.0;
const TITLE_SIZE_PT_LAND: f64 = 38.0;
const NAME_SIZE_PT_LAND: f64 = 42.0;
const NOTES_SIZE_PT_LAND: f64 = 13.0;

const CODE_MARGIN_BOTTOM_MM: f64 = 4.0;
const CODE_MARGIN_BOTTOM_MM_LAND: f64 = 1.4;
const NORMAL_LINE_HEIGHT: f64 = 2.5;
const CONTACT_LINE_HEIGHT: f64 = 1.9;
const CONTACT_FRAME_GAP_MM: f64 = 8.0;
const CONTACT_TOP_ADJUST_EM: f64 = -0.45;

const BODY_TOP_PADDING_MM: f64 = 14.0;
const BODY_TOP_PADDING_MM_LAND: f64 = 15.0;

const COOP_COLOR: (u8, u8, u8) = (0x77, 0x77, 0x77);
const COOP_LABEL_COLOR: (u8, u8, u8) = (0x22, 0x22, 0x22);
const COOP_MARGIN_BOTTOM_MM: f64 = 9.0;

const TITLE_COLOR: (u8, u8, u8) = (0x0e, 0x4d, 0x5c);
const TITLE_LINE_HEIGHT: f64 = 1.45;
const TITLE_MARGIN_BOTTOM_MM: f64 = 6.0;

const NAME_LINE_HEIGHT: f64 = 1.5;
const NAME_MARGIN_MM: f64 = 1.0;
const MALE_COLOR: (u8, u8, u8) = (0x00, 0x00, 0xff);
const FEMALE_COLOR: (u8, u8, u8) = (0xff, 0x00, 0x00);

const NOTES_COLOR: (u8, u8, u8) = (0x55, 0x55, 0x55);
const NOTES_LINE_HEIGHT: f64 = 1.8;
const NOTES_MARGIN_TOP_MM: f64 = 8.0;
const NOTES_MAX_WIDTH_PCT: f64 = 92.0;


const SOOK_BOX_ENABLED: bool = true;
const SOOK_BOX_SIDE_LEFT: bool = true; // "left" = على يسار الاسم
const SOOK_BOX_HEIGHT_EM: f64 = 0.94;
const SOOK_BOX_MIN_WIDTH_RATIO: f64 = 1.0;
const SOOK_BOX_PADDING_X_EM: f64 = 0.45;
const SOOK_BOX_RADIUS_RATIO: f64 = 0.25;
const SOOK_BOX_BORDER_WIDTH_PX: f64 = 2.0;
const SOOK_BOX_FILL_COLOR: (u8, u8, u8) = (0xff, 0xf8, 0xe1);
const SOOK_BOX_GAP_EM: f64 = 0.5;
const SOOK_BOX_Y_ADJUST_MM: f64 = 0.0;
const SOOK_FONT_SIZE_RATIO: f64 = 0.62;
const SOOK_TEXT_Y_ADJUST_MM: f64 = 0.35;

const TEXT_COLOR: (u8, u8, u8) = (0x22, 0x22, 0x22);

fn fsize(portrait: f64, landscape: f64, land: bool) -> f64 {
    if land {
        landscape
    } else {
        portrait
    }
}

// ------------------------------------------------------------------ الخطوط

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Ui,
    Org,
    Coop,
    Title,
    Name,
    Notes,
    Emoji,
}

pub const ROLES: [Role; 7] = [
    Role::Ui,
    Role::Org,
    Role::Coop,
    Role::Title,
    Role::Name,
    Role::Notes,
    Role::Emoji,
];

pub struct FontSet {
    pub ui: FontFace,
    pub org: FontFace,
    pub coop: FontFace,
    pub title: FontFace,
    pub name: FontFace,
    pub notes: FontFace,
    pub emoji: Option<FontFace>,
}

impl FontSet {
    pub fn get(&self, role: Role) -> Option<&FontFace> {
        match role {
            Role::Ui => Some(&self.ui),
            Role::Org => Some(&self.org),
            Role::Coop => Some(&self.coop),
            Role::Title => Some(&self.title),
            Role::Name => Some(&self.name),
            Role::Notes => Some(&self.notes),
            Role::Emoji => self.emoji.as_ref(),
        }
    }

    fn req(&self, role: Role) -> &FontFace {
        self.get(role).expect("خط مطلوب غير محمّل")
    }

    /// خط الإيموجي لو موجود وفيه كل رموز النص، وإلا None.
    fn emoji_for(&self, text: &str) -> Option<&FontFace> {
        let f = self.emoji.as_ref()?;
        if text.is_empty() {
            return None;
        }
        if f.supports_all(text) {
            Some(f)
        } else {
            None
        }
    }
}

// ------------------------------------------------------------------ أدوات

fn wrap(font: &FontFace, text: &str, size_pt: f64, max_w: f64) -> Vec<String> {
    // «\n» بيعمل قطع سطر إجباري (بيستخدمه عنوان «تعدد الأنواع»)، وبعد كده
    // كل جزء بيلف عادي لو أطول من العرض.
    let mut lines: Vec<String> = Vec::new();
    for seg in text.split('\n') {
        let words: Vec<&str> = seg.split_whitespace().collect();
        let mut cur = String::new();
        for w in words {
            let trial = if cur.is_empty() {
                w.to_string()
            } else {
                format!("{cur} {w}")
            };
            if !cur.is_empty() && font.width_mm(&trial, size_pt) > max_w {
                lines.push(cur.clone());
                cur = w.to_string();
            } else {
                cur = trial;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

fn content_width_mm(land: bool) -> f64 {
    let w = if land { PAGE_H_MM } else { PAGE_W_MM };
    let pad = CARD_OUTER_PADDING_PX * K_PX;
    let bw = FRAME_BORDER_WIDTH_PX * K_PX;
    let p = FRAME_PADDING_MM;
    w - 2.0 * pad - 2.0 * bw - p[3] - p[1]
}

fn sook_count(donor: &Value) -> Option<i64> {
    if !SOOK_BOX_ENABLED {
        return None;
    }
    let raw = texts::text_of(donor.get("sook"));
    if raw.is_empty() {
        return None;
    }
    let mut buf = String::new();
    for ch in raw.chars() {
        let c = ch as u32;
        if (0x0660..=0x0669).contains(&c) {
            buf.push(char::from_digit(c - 0x0660, 10).unwrap_or('0'));
        } else {
            buf.push(ch);
        }
    }
    buf.parse::<i64>().ok()
}

fn sook_label(n: i64) -> String {
    format!("{n}")
}

struct Sook {
    label: String,
    fs: f64,
    bw: f64,
    bh: f64,
    gap: f64,
}

fn sook_metrics(fonts: &FontSet, donor: &Value, name_size: f64) -> Option<Sook> {
    let n = sook_count(donor)?;
    let font = fonts.req(Role::Title); // Cairo Black زي _sookMetrics
    let disp = sook_label(n);
    let fs = name_size * SOOK_FONT_SIZE_RATIO;
    let tw = font.width_mm(&disp, fs);
    let bh = name_size * K_PT * SOOK_BOX_HEIGHT_EM;
    let bw = (bh * SOOK_BOX_MIN_WIDTH_RATIO).max(tw + 2.0 * SOOK_BOX_PADDING_X_EM * fs * K_PT);
    let gap = name_size * K_PT * SOOK_BOX_GAP_EM;
    Some(Sook { label: disp, fs, bw, bh, gap })
}

// ------------------------------------------------------------------ العناصر

enum Kind {
    Coop {
        size: f64,
        lh: f64,
        label_w: f64,
        val_w: f64,
        gap: f64,
        label: String,
        value: String,
    },
    Title {
        size: f64,
        lh: f64,
        lines: Vec<String>,
    },
    Donor {
        size: f64,
        lh: f64,
        lines: Vec<String>,
        color: (u8, u8, u8),
        sook: Option<Sook>,
    },
    Notes {
        size: f64,
        lh: f64,
        lines: Vec<String>,
        emoji: Option<(String, f64)>,
        prefix: f64,
    },
}

pub struct Item {
    pub mt: f64,
    pub mb: f64,
    pub h: f64,
    kind: Kind,
}

/// سطر عرض جاهز من الكور (card_lines) — الـPDF بيرسمه زي ما هو.
struct DLine {
    kind: String,
    text: String,
    donor: Option<usize>,
}

fn display_lines(record: &Value) -> Vec<DLine> {
    let arr = record
        .get("card_lines")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_else(|| donor_core::card::card_lines_json(record));
    arr.iter()
        .map(|l| DLine {
            kind: texts::text_of(l.get("kind")),
            text: texts::text_of(l.get("text")),
            donor: l.get("donor").and_then(|v| v.as_u64()).map(|n| n as usize),
        })
        .collect()
}

/// عنوان الطباعة: رقم العدد في أول السطر بيتحوّل لصيغته العربية بنفس جداول الـPDF
/// («2 خروف» -> «خروفان»، «3 خروف» -> «3 خراف»)، والرقم بيتشال لما يكون 1.
/// الكارت بيفضل يعرض الرقم زي ما هو («2 خروف»)؛ ده استثناء للطباعة بس.
fn print_count_line(s: &str) -> String {
    let t = s.trim_start();
    let mut digits = String::new();
    let mut used = 0usize;
    for (i, ch) in t.char_indices() {
        let d = match ch {
            '0'..='9' => ch,
            '\u{0660}'..='\u{0669}' => {
                char::from_u32('0' as u32 + (ch as u32 - 0x0660)).unwrap_or(ch)
            }
            _ => break,
        };
        digits.push(d);
        used = i + ch.len_utf8();
    }
    if digits.is_empty() {
        return t.to_string();
    }
    let after = t[used..].trim_start_matches(|c: char| {
        c.is_whitespace() || c == '.' || c == ',' || c == '،' || c == '-' || c == ')' || c == ':'
    });
    let n = digits.trim_start_matches('0').parse::<i64>().unwrap_or(0);
    if n <= 1 {
        return after.trim_start().to_string();
    }
    // أكبر من 1: الكلمة اللي بعد الرقم هي النوع، بنحوّلها لصيغة المثنى/الجمع
    let mut it = after.splitn(2, char::is_whitespace);
    let animal = it.next().unwrap_or("").trim();
    let tail = it.next().unwrap_or("").trim_start();
    if animal.is_empty() {
        return after.trim_start().to_string();
    }
    let q = Value::from(n);
    let head = texts::animal_text(animal, Some(&q));
    if tail.is_empty() {
        head
    } else {
        format!("{head} {tail}")
    }
}

fn body_items(
    fonts: &FontSet,
    record: &Value,
    land: bool,
    cwid: f64,
    title_size: Option<f64>,
) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    let donors: Vec<Value> = record
        .get("donors")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    // التعاون + العنوان + المتبرعين: كلهم سطور جاهزة من الكور، بنرسمها زي ما هي
    let display = display_lines(record);
    for dl in display.iter() {
        match dl.kind.as_str() {
            "coop" => {
                if dl.text.is_empty() {
                    continue;
                }
                let font = fonts.req(Role::Coop);
                let size = fsize(COOP_SIZE_PT, COOP_SIZE_PT_LAND, land);
                let lh = size * K_PT * NORMAL_LINE_HEIGHT;
                let label = texts::COOP_LABEL.to_string();
                let wl = font.width_mm(&label, size);
                let wv = font.width_mm(&dl.text, size);
                let gap = font.width_mm(" ", size);
                items.push(Item {
                    mt: 0.0,
                    mb: COOP_MARGIN_BOTTOM_MM,
                    h: lh,
                    kind: Kind::Coop { size, lh, label_w: wl, val_w: wv, gap, label, value: dl.text.clone() },
                });
            }
            "title" => {
                if dl.text.is_empty() {
                    continue;
                }
                let font = fonts.req(Role::Title);
                let size = title_size.unwrap_or(fsize(TITLE_SIZE_PT, TITLE_SIZE_PT_LAND, land));
                let lh = size * K_PT * TITLE_LINE_HEIGHT;
                let lines = wrap(font, &print_count_line(&dl.text), size, cwid);
                let n = lines.len().max(1) as f64;
                items.push(Item {
                    mt: 0.0,
                    mb: TITLE_MARGIN_BOTTOM_MM,
                    h: lh * n,
                    kind: Kind::Title { size, lh, lines },
                });
            }
            "donor" | "companion" => {
                if dl.text.is_empty() {
                    continue;
                }
                let font = fonts.req(Role::Name);
                let size = fsize(NAME_SIZE_PT, NAME_SIZE_PT_LAND, land);
                let lh = size * K_PT * NAME_LINE_HEIGHT;
                let d = dl
                    .donor
                    .and_then(|i| donors.get(i))
                    .map(|v| v.clone())
                    .unwrap_or(Value::Null);
                let female = texts::text_of(d.get("gender")) == "أنثى";
                let color = if female { FEMALE_COLOR } else { MALE_COLOR };
                let sook = if dl.kind == "donor" { sook_metrics(fonts, &d, size) } else { None };
                let avail = cwid - sook.as_ref().map(|s| s.bw + s.gap).unwrap_or(0.0);
                let lines = wrap(font, &dl.text, size, avail);
                let n = lines.len().max(1) as f64;
                let (mt, mb) = if dl.kind == "donor" {
                    (NAME_MARGIN_MM, NAME_MARGIN_MM)
                } else {
                    (0.0, NAME_MARGIN_MM)
                };
                items.push(Item { mt, mb, h: lh * n, kind: Kind::Donor { size, lh, lines, color, sook } });
            }
            _ => {}
        }
    }

    // الملاحظات / الدعاء
    let notes: Vec<String> = display
        .iter()
        .filter(|l| l.kind == "note")
        .map(|l| l.text.clone())
        .collect();
    if !notes.is_empty() {
        let font = fonts.req(Role::Notes);
        let size = fsize(NOTES_SIZE_PT, NOTES_SIZE_PT_LAND, land);
        let lh = size * K_PT * NOTES_LINE_HEIGHT;
        let max_w = cwid * NOTES_MAX_WIDTH_PCT / 100.0;
        let emoji_txt = texts::NOTES_EMOJI.trim().to_string();
        let efont = fonts.emoji_for(&emoji_txt);
        let ew = efont.map(|f| f.width_mm(&emoji_txt, size)).unwrap_or(0.0);
        let prefix = if efont.is_some() { ew + font.width_mm(" ", size) } else { 0.0 };
        let mut lines: Vec<String> = Vec::new();
        for (idx, note) in notes.iter().enumerate() {
            let mut wrapped = wrap(font, note, size, max_w);
            if idx == 0
                && efont.is_some()
                && !wrapped.is_empty()
                && font.width_mm(&wrapped[0], size) + prefix > max_w
            {
                wrapped = wrap(font, note, size, max_w - prefix);
            }
            lines.extend(wrapped);
        }
        let n = lines.len().max(1) as f64;
        items.push(Item {
            mt: NOTES_MARGIN_TOP_MM,
            mb: 0.0,
            h: lh * n,
            kind: Kind::Notes {
                size,
                lh,
                lines,
                emoji: efont.map(|_| (emoji_txt, ew)),
                prefix,
            },
        });
    }
    items
}

// ------------------------------------------------------------------ الصفحة

/// لوجوهات المؤسسة: الافتراضي ولوجو نور البخاري (نفس logo_default/logo_noor في الأصول).
#[derive(Default)]
pub struct Logos {
    pub default_logo: Option<Vec<u8>>,
    pub noor_logo: Option<Vec<u8>>,
}

pub struct Sheet<'a> {
    pub fonts: &'a FontSet,
    pub logos: &'a Logos,
    page: Page,
    pub pages: Vec<Page>,
    images: Vec<(String, ImageFile)>,
    cids: Vec<Vec<(u16, u16)>>,
    cid_text: Vec<Vec<(u16, String)>>,
    cid_index: Vec<std::collections::HashMap<(u16, Option<String>), u16>>,
    card_h: f64,
    pub warnings: Vec<String>,
}

impl<'a> Sheet<'a> {
    pub fn new(fonts: &'a FontSet, logos: &'a Logos) -> Self {
        Self {
            fonts,
            logos,
            page: Page::new(),
            pages: Vec::new(),
            images: Vec::new(),
            cids: vec![Vec::new(); ROLES.len()],
            cid_text: vec![Vec::new(); ROLES.len()],
            cid_index: vec![std::collections::HashMap::new(); ROLES.len()],
            card_h: 0.0,
            warnings: Vec::new(),
        }
    }

    pub fn images(&self) -> &[(String, ImageFile)] {
        &self.images
    }

    fn register_image(&mut self, img: ImageFile) -> String {
        let name = format!("Im{}", self.images.len() + 1);
        self.images.push((name.clone(), img));
        name
    }

    fn finish_page(&mut self) {
        let page = std::mem::replace(&mut self.page, Page::new());
        self.pages.push(page);
    }

    fn role_index(role: Role) -> usize {
        ROLES.iter().position(|r| *r == role).unwrap()
    }

    /// (المعرّف، رقم الحرف) لكل معرّف استخدم في الصفحات.
    pub fn cids(&self, role: Role) -> &Vec<(u16, u16)> {
        &self.cids[Self::role_index(role)]
    }

    /// النص الأصلي لكل معرّف (لخريطة ToUnicode).
    pub fn cid_text(&self, role: Role) -> &Vec<(u16, String)> {
        &self.cid_text[Self::role_index(role)]
    }

    pub fn has_glyphs(&self, role: Role) -> bool {
        !self.cids[Self::role_index(role)].is_empty()
    }

    /// معرّف (CID) لرقم حرف مع نص أصلي معيّن. نفس الحرف بشكله المشترك بياخد
    /// معرّفات مختلفة حسب الحرف اللي بيمثله، عشان النسخ يطلع صح.
    fn cid_for(&mut self, idx: usize, gid: u16, text: Option<&str>) -> u16 {
        let key = (gid, text.map(|s| s.to_string()));
        if let Some(cid) = self.cid_index[idx].get(&key) {
            return *cid;
        }
        let cid = (self.cids[idx].len() + 1) as u16;
        self.cids[idx].push((cid, gid));
        if let Some(t) = text {
            self.cid_text[idx].push((cid, t.to_string()));
        }
        self.cid_index[idx].insert(key, cid);
        cid
    }

    fn draw_text(
        &mut self,
        role: Role,
        size_pt: f64,
        text: &str,
        color: (u8, u8, u8),
        cx_mm: f64,
        y_top_mm: f64,
        line_h_mm: f64,
        fake_bold: bool,
    ) {
        let fonts = self.fonts;
        let font = match fonts.get(role) {
            Some(f) => f,
            None => return,
        };
        let shape = font.shape_line(text, size_pt);
        if shape.glyphs.is_empty() {
            return;
        }
        let idx = Self::role_index(role);
        let baseline = y_top_mm + line_h_mm / 2.0 + size_pt * K_PT * 0.3;
        let x0_mm = cx_mm - shape.width_mm / 2.0;
        let y_pt = (self.card_h - baseline) * MM;
        // كل مجموعة حروف: الحرف اللي شايل العرض هو اللي بيتسجّل له النص في خريطة
        // النسخ، والباقي (النقط أو الشكل الأساسي المشترك) بيتسجل من غير نص.
        let clusters: Vec<(Option<String>, Vec<usize>)> = if shape.clusters.is_empty() {
            vec![(None, (0..shape.glyphs.len()).collect())]
        } else {
            shape.clusters.clone()
        };
        let mut glyphs: Vec<(u16, f64, f64, f64)> = Vec::with_capacity(shape.glyphs.len());
        for (src, idxs) in &clusters {
            let carrier = idxs
                .iter()
                .copied()
                .max_by(|a, b| {
                    let wa = font.advance_units(shape.glyphs[*a].gid);
                    let wb = font.advance_units(shape.glyphs[*b].gid);
                    wa.partial_cmp(&wb).unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(0);
            for &i in idxs {
                let g = &shape.glyphs[i];
                let text = if i == carrier { src.as_deref() } else { None };
                let cid = self.cid_for(idx, g.gid, text);
                glyphs.push((cid, g.x_off_mm, g.y_off_mm, g.pen_mm));
            }
        }
        self.page.fill_color(color);
        if fake_bold {
            self.page.stroke_color(color);
        }
        self.page
            .glyph_run(&font.label, size_pt, &glyphs, x0_mm * MM, y_pt, fake_bold);
    }

    fn draw_sook_box(&mut self, sook: &Sook, cx_mm: f64, cy_mm: f64, name_color: (u8, u8, u8)) {
        let bw = sook.bw;
        let bh = sook.bh;
        let x = cx_mm - bw / 2.0;
        let y = cy_mm - bh / 2.0 + SOOK_BOX_Y_ADJUST_MM;
        let line_w = SOOK_BOX_BORDER_WIDTH_PX * K_PX;
        let inset = if line_w > 0.0 { line_w / 2.0 } else { 0.0 };
        let radius = (bh * SOOK_BOX_RADIUS_RATIO).min(bh / 2.0).min(bw / 2.0) - inset;
        let box_w = bw - 2.0 * inset;
        let box_h = bh - 2.0 * inset;
        self.page.save();
        self.page.fill_color(SOOK_BOX_FILL_COLOR);
        self.page.stroke_color(name_color);
        self.page.line_width(line_w * MM);
        self.page.rrect_path(
            (x + inset) * MM,
            (self.card_h - (y + inset + box_h)) * MM,
            box_w * MM,
            box_h * MM,
            radius.max(0.0) * MM,
        );
        self.page.fill_and_stroke();
        self.page.restore();
        let ty = cy_mm - bh / 2.0 + SOOK_TEXT_Y_ADJUST_MM;
        self.draw_text(Role::Title, sook.fs, &sook.label, name_color, cx_mm, ty, bh, true);
    }

    fn draw_header(
        &mut self,
        record: &Value,
        land: bool,
        cl: f64,
        cr: f64,
        top: f64,
    ) -> f64 {
        // التواصل (يسار)
        let c_size = fsize(CONTACT_SIZE_PT, CONTACT_SIZE_PT_LAND, land);
        let c_lh = c_size * K_PT * CONTACT_LINE_HEIGHT;
        let phones = texts::phones_for(record);
        let mut c_lines = vec![texts::CONTACT_LABEL.to_string()];
        c_lines.extend(phones);
        let c_margin_top = CONTACT_TOP_ADJUST_EM * c_size * K_PT;
        let gap = CONTACT_FRAME_GAP_MM;
        let c_w = {
            let ui = self.fonts.req(Role::Ui);
            c_lines
                .iter()
                .map(|t| ui.width_mm(t, c_size))
                .fold(0.0f64, f64::max)
        };
        let frame_inner_left = cl - FRAME_PADDING_MM[3];
        let c_cx = frame_inner_left + gap + c_w / 2.0;
        for (i, line) in c_lines.iter().enumerate() {
            self.draw_text(
                Role::Ui,
                c_size,
                line,
                TEXT_COLOR,
                c_cx,
                top + c_margin_top + i as f64 * c_lh,
                c_lh,
                false,
            );
        }

        // الوسط: الكود + اسم المؤسسة
        let code = texts::text_of(record.get("code"));
        let code_size = fsize(CODE_SIZE_PT, CODE_SIZE_PT_LAND, land);
        let org_size = fsize(ORG_SIZE_PT, ORG_SIZE_PT_LAND, land);
        let code_h = code_size * K_PT * NORMAL_LINE_HEIGHT;
        let org_h = org_size * K_PT * NORMAL_LINE_HEIGHT;
        let code_mb = if land { CODE_MARGIN_BOTTOM_MM_LAND } else { CODE_MARGIN_BOTTOM_MM };
        let center_h = org_h + if code.is_empty() { 0.0 } else { code_h + code_mb };

        // اللوجو (يمين)
        let mut logo_h = 0.0;
        if let Some(img) = self.logo_for(record) {
            let img_h = LOGO_WIDTH_MM * (img.height as f64 / img.width as f64);
            let name = self.register_image(img);
            self.page.image(
                &name,
                (cr - LOGO_WIDTH_MM) * MM,
                (self.card_h - top - img_h) * MM,
                LOGO_WIDTH_MM * MM,
                img_h * MM,
            );
            logo_h = img_h;
        }

        let header_h = logo_h
            .max(c_margin_top + c_lh * c_lines.len() as f64)
            .max(center_h);
        let mid = (cl + cr) / 2.0;
        let mut y = top + (header_h - center_h) / 2.0;
        if !code.is_empty() {
            self.draw_text(Role::Ui, code_size, &code, TEXT_COLOR, mid, y, code_h, false);
            y += code_h + code_mb;
        }
        let org = texts::org_name_for(record);
        self.draw_text(Role::Org, org_size, &org, TEXT_COLOR, mid, y, org_h, false);
        top + header_h
    }

    /// لوجو السجل: لوجو الوكيل لو مساره صالح، وإلا لوجو المؤسسة الافتراضي.
    pub fn logo_for(&self, record: &Value) -> Option<ImageFile> {
        if let Some(Value::String(path)) = record.get("logo_override_path") {
            let p = path.trim();
            if !p.is_empty() {
                if let Ok(bytes) = std::fs::read(p) {
                    if let Some(img) = ImageFile::from_bytes(&bytes) {
                        return Some(img);
                    }
                }
            }
        }
        let bytes = if texts::is_noor(record) {
            self.logos.noor_logo.as_ref().or(self.logos.default_logo.as_ref())
        } else {
            self.logos.default_logo.as_ref()
        }?;
        ImageFile::from_bytes(bytes)
    }

    fn draw_card(&mut self, record: &Value, land: bool, w: f64, h: f64) {
        let pad = CARD_OUTER_PADDING_PX * K_PX;
        let bw = FRAME_BORDER_WIDTH_PX * K_PX;
        let fx = pad;
        let fy = pad;
        let fw = w - 2.0 * pad;
        let fh = h - 2.0 * pad;
        self.page.save();
        self.page.stroke_color(FRAME_BORDER_COLOR);
        self.page.line_width(bw * MM);
        let r = (FRAME_RADIUS_PX * K_PX - bw / 2.0).max(0.0);
        self.page.rrect_path(
            (fx + bw / 2.0) * MM,
            (self.card_h - (fy + fh - bw / 2.0)) * MM,
            (fw - bw) * MM,
            (fh - bw) * MM,
            r * MM,
        );
        self.page.stroke();
        self.page.restore();

        let p = FRAME_PADDING_MM;
        let cl = fx + bw + p[3];
        let cr = fx + fw - bw - p[1];
        let ct = fy + bw + p[0];
        let cwid = cr - cl;

        let header_bottom = self.draw_header(record, land, cl, cr, ct);

        let top_pad = if land { BODY_TOP_PADDING_MM_LAND } else { BODY_TOP_PADDING_MM };
        let band_top = header_bottom + top_pad;
        let band_bottom = (fy + fh - bw) - LANDSCAPE_BOTTOM_RESERVE_MM;
        let mut items = body_items(self.fonts, record, land, cwid, None);
        let mut total: f64 = items.iter().map(|it| it.mt + it.h + it.mb).sum();
        if land && total > band_bottom - band_top {
            let shrunk = body_items(self.fonts, record, land, cwid, Some(TITLE_SIZE_PT_LANDSCAPE_SHRINK));
            let st: f64 = shrunk.iter().map(|it| it.mt + it.h + it.mb).sum();
            if st < total {
                items = shrunk;
                total = st;
            }
        }
        // لو المحتوى أطول من المساحة المتاحة (ملاحظات طويلة أو أسماء كتير)
        // بنصغّر بلوك المحتوى كله بنسبة واحدة لحد ما يدخل جوه الإطار — الكارت لازم يطبع كامل.
        let avail = band_bottom - band_top;
        if total > avail && total > 0.0 {
            let s = (avail / total).clamp(0.55, 1.0);
            if s < 1.0 {
                for it in items.iter_mut() {
                    it.mt *= s;
                    it.mb *= s;
                    it.h *= s;
                    match &mut it.kind {
                        Kind::Title { size, lh, .. } => {
                            *size *= s;
                            *lh *= s;
                        }
                        Kind::Donor { size, lh, sook, .. } => {
                            *size *= s;
                            *lh *= s;
                            if let Some(sk) = sook {
                                sk.fs *= s;
                                sk.bw *= s;
                                sk.bh *= s;
                                sk.gap *= s;
                            }
                        }
                        Kind::Notes { size, lh, emoji, prefix, .. } => {
                            *size *= s;
                            *lh *= s;
                            *prefix *= s;
                            if let Some((_, ew)) = emoji {
                                *ew *= s;
                            }
                        }
                        Kind::Coop { size, lh, label_w, val_w, gap, .. } => {
                            *size *= s;
                            *lh *= s;
                            *label_w *= s;
                            *val_w *= s;
                            *gap *= s;
                        }
                    }
                }
                total = items.iter().map(|it| it.mt + it.h + it.mb).sum();
            }
        }
        let mut y = band_top;
        if land {
            let free = band_bottom - y - total;
            if free > 0.0 {
                y += free / 2.0 - LANDSCAPE_CENTER_INK_ADJUST_MM;
            }
        }
        let cx = (cl + cr) / 2.0;
        for it in &items {
            y += it.mt;
            self.draw_item(it, cx, y);
            y += it.h + it.mb;
        }
    }

    fn draw_item(&mut self, item: &Item, cx: f64, y: f64) {
        match &item.kind {
            Kind::Coop { size, lh, label_w, val_w, gap, label, value } => {
                let total = label_w + gap + val_w;
                let right = cx + total / 2.0;
                self.draw_text(
                    Role::Coop,
                    *size,
                    label,
                    COOP_LABEL_COLOR,
                    right - label_w / 2.0,
                    y,
                    *lh,
                    false,
                );
                self.draw_text(
                    Role::Coop,
                    *size,
                    value,
                    COOP_COLOR,
                    right - label_w - gap - val_w / 2.0,
                    y,
                    *lh,
                    false,
                );
            }
            Kind::Title { size, lh, lines } => {
                for (i, line) in lines.iter().enumerate() {
                    self.draw_text(Role::Title, *size, line, TITLE_COLOR, cx, y + i as f64 * lh, *lh, false);
                }
            }
            Kind::Donor { size, lh, lines, color, sook } => {
                let last = lines.len().saturating_sub(1);
                for (j, line) in lines.iter().enumerate() {
                    let ly = y + j as f64 * lh;
                    match sook {
                        Some(sm) if j == last => {
                            let tw = self.fonts.req(Role::Name).width_mm(line, *size);
                            let total = tw + sm.gap + sm.bw;
                            let right = cx + total / 2.0;
                            let (name_cx, box_cx) = if SOOK_BOX_SIDE_LEFT {
                                (right - tw / 2.0, right - tw - sm.gap - sm.bw / 2.0)
                            } else {
                                (right - sm.bw - sm.gap - tw / 2.0, right - sm.bw / 2.0)
                            };
                            self.draw_text(Role::Name, *size, line, *color, name_cx, ly, *lh, true);
                            self.draw_sook_box(sm, box_cx, ly + lh / 2.0, *color);
                        }
                        _ => {
                            self.draw_text(Role::Name, *size, line, *color, cx, ly, *lh, true);
                        }
                    }
                }
            }
            Kind::Notes { size, lh, lines, emoji, prefix } => {
                for (j, line) in lines.iter().enumerate() {
                    let yy = y + j as f64 * lh;
                    match emoji {
                        Some((txt, ew)) if j == 0 => {
                            let tw = self.fonts.req(Role::Notes).width_mm(line, *size);
                            let right = cx + (tw + prefix) / 2.0;
                            self.draw_text(Role::Emoji, *size, txt, NOTES_COLOR, right - ew / 2.0, yy, *lh, false);
                            self.draw_text(
                                Role::Notes,
                                *size,
                                line,
                                NOTES_COLOR,
                                right - prefix - tw / 2.0,
                                yy,
                                *lh,
                                true,
                            );
                        }
                        _ => {
                            self.draw_text(Role::Notes, *size, line, NOTES_COLOR, cx, yy, *lh, true);
                        }
                    }
                }
            }
        }
    }

    pub fn is_landscape(&self, record: &Value) -> bool {
        if record.get("force_landscape") == Some(&Value::Bool(true)) {
            return true;
        }
        if record.get("force_portrait") == Some(&Value::Bool(true)) {
            return false;
        }
        if !LANDSCAPE_ENABLED {
            return false;
        }
        let n = self.landscape_line_count(record);
        if n > LANDSCAPE_MAX_LINES + 1 {
            return false;
        }
        let t_size = if n > LANDSCAPE_MAX_LINES {
            Some(TITLE_SIZE_PT_LANDSCAPE_SHRINK)
        } else {
            None
        };
        self.body_height_mm(record, t_size) <= LANDSCAPE_BAND_HEIGHT_MM
    }

    fn body_height_mm(&self, record: &Value, title_size: Option<f64>) -> f64 {
        let items = body_items(self.fonts, record, true, content_width_mm(true), title_size);
        items.iter().map(|it| it.mt + it.h + it.mb).sum()
    }

    fn landscape_line_count(&self, record: &Value) -> usize {
        let cwid = content_width_mm(true);
        let mut n = 0usize;
        let donors: Vec<Value> = record
            .get("donors")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let display = display_lines(record);
        let n_size = fsize(NAME_SIZE_PT, NAME_SIZE_PT_LAND, true);
        let t_size = fsize(TITLE_SIZE_PT, TITLE_SIZE_PT_LAND, true);
        for dl in display.iter() {
            match dl.kind.as_str() {
                "coop" if !dl.text.is_empty() => n += 1,
                "title" => {
                    n += wrap(self.fonts.req(Role::Title), &print_count_line(&dl.text), t_size, cwid)
                        .len();
                }
                "donor" | "companion" if !dl.text.is_empty() => {
                    let d = dl
                        .donor
                        .and_then(|i| donors.get(i))
                        .cloned()
                        .unwrap_or(Value::Null);
                    let sm = if dl.kind == "donor" { sook_metrics(self.fonts, &d, n_size) } else { None };
                    let avail = cwid - sm.as_ref().map(|s| s.bw + s.gap).unwrap_or(0.0);
                    n += wrap(self.fonts.req(Role::Name), &dl.text, n_size, avail).len();
                }
                _ => {}
            }
        }

        let notes: Vec<String> = display
            .iter()
            .filter(|l| l.kind == "note")
            .map(|l| l.text.clone())
            .collect();
        if !notes.is_empty() {
            let p_size = fsize(NOTES_SIZE_PT, NOTES_SIZE_PT_LAND, true);
            let max_w = cwid * NOTES_MAX_WIDTH_PCT / 100.0;
            let emoji_txt = texts::NOTES_EMOJI.trim().to_string();
            let notes_font = self.fonts.req(Role::Notes);
            let efont = self.fonts.emoji_for(&emoji_txt);
            let prefix = match efont {
                Some(ef) => ef.width_mm(&emoji_txt, p_size) + notes_font.width_mm(" ", p_size),
                None => 0.0,
            };
            let mut rendered = 0usize;
            for (i, note) in notes.iter().enumerate() {
                let mut w = wrap(notes_font, note, p_size, max_w);
                if i == 0
                    && efont.is_some()
                    && !w.is_empty()
                    && notes_font.width_mm(&w[0], p_size) + prefix > max_w
                {
                    w = wrap(notes_font, note, p_size, max_w - prefix);
                }
                rendered += w.len();
            }
            n += if rendered <= 2 { 1 } else { rendered };
        }
        n
    }

    pub fn add_record(&mut self, record: &Value) {
        let land = self.is_landscape(record);
        let rotated = land && LANDSCAPE_ROTATED_ON_PORTRAIT;
        let w = if land { PAGE_H_MM } else { PAGE_W_MM };
        let h = if land { PAGE_W_MM } else { PAGE_H_MM };
        self.card_h = if rotated { 0.0 } else { h };
        self.page = Page::new();
        if rotated {
            self.page.save();
            self.page.transform(0.0, 1.0, -1.0, 0.0, 0.0, 0.0);
        }
        self.draw_card(record, land, w, h);
        if rotated {
            self.page.restore();
        }
        self.finish_page();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rec_without_lines() -> serde_json::Value {
        json!({
            "category": "ذبائح امه واحده",
            "quantity": "1",
            "animal": "خروف",
            "purpose": "عقيقة",
            "donors": [
                {"name": "محمد السيد أحمد", "profession": "الحاج", "gender": "ذكر"}
            ]
        })
    }

    // التمييز لازم يظهر في سطر المتبرع اللي الـPDF بيرسمه
    #[test]
    fn the_discrimination_is_part_of_the_printed_donor_line() {
        let lines = display_lines(&rec_without_lines());
        let donor: Vec<&str> = lines
            .iter()
            .filter(|l| l.kind == "donor")
            .map(|l| l.text.as_str())
            .collect();
        assert_eq!(donor, vec!["الحاج/ محمد السيد أحمد"]);
    }

    // سطور محفوظة قديمة (من غير تمييز) هي اللي بتتطبع لو السجل ما اتحدّثش،
    // وده سبب إن print_pdf بيعيد حساب السطور قبل الرسم
    #[test]
    fn stored_lines_win_until_they_are_refreshed() {
        let mut rec = rec_without_lines();
        rec["card_lines"] = json!([{"kind": "donor", "text": "محمد السيد أحمد", "donor": 0}]);
        let donors = |lines: Vec<DLine>| -> Vec<String> {
            lines
                .iter()
                .filter(|l| l.kind == "donor")
                .map(|l| l.text.clone())
                .collect()
        };
        assert_eq!(donors(display_lines(&rec)), vec!["محمد السيد أحمد"]);

        donor_core::refresh_card_lines(&mut rec);
        assert_eq!(donors(display_lines(&rec)), vec!["الحاج/ محمد السيد أحمد"]);
    }
}
