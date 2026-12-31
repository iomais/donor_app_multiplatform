//! التجميع النهائي: بلوكات -> سجلات -> استبعاد (نقل `parse_block_records` و`rescue_donors` و`parse_all`).

use fancy_regex::Regex;

use super::block::{find_cut, join_late_purpose, join_split_start};
use super::donor::parse_donor_text;
use super::donor_extra::gender_hint;
use super::intent::is_dua_text;
use super::intent::is_location_line;
use super::message::{clean_text, drop_chatter, is_chatter_line, is_start_line, split_messages};
use super::notes::{remember_original_lines, restore_name_harakat};
use super::record::{is_anonymous_donor, memory_gender, split_name_gender, Corrections, Donor, Memory};
use super::record_parse::{parse_record, ParsedRecord};
use super::regexes;
use super::settings::ParseSettings;
use super::text::norm;

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn has_letter(s: &str) -> bool {
    is_match(regexes::has_letter(), s)
}

fn is_note_line(nl: &str) -> bool {
    regexes::NOTE_PATTERNS.iter().any(|p| nl.contains(p))
}

/// سجل مع رقمه (زي مخرجات `parse_all`).
#[derive(Clone, Debug, Default)]
pub struct Record {
    pub no: i64,
    pub category: String,
    pub coop: String,
    pub quantity: String,
    pub animal: String,
    pub purpose: String,
    pub intention: String,
    pub donors: Vec<Donor>,
    pub notes: Vec<String>,
    pub flags: Vec<String>,
    pub slaughter: Vec<String>,
    /// نص الجزء اللي طلّع السجل ده من الرسالة (سطر البداية وسطوره لحد بداية السجل
    /// اللي بعده) — الواجهة بتفتحه في «تعديل» عشان تعدّل سجل واحد بس.
    pub source: String,
    /// الوكيل/التعاون جايين من وكيل الباتش المختار (مش من ترويسة الرسالة).
    pub agent_from_batch: bool,
    /// الترويسة (وكيل/تعاون/مؤسسة) مكتوبة في نص الرسالة نفسها.
    pub agent_from_text: bool,
    /// اسم الوكيل نفسه مكتوب في نص الرسالة.
    pub agent_name_from_text: bool,
    /// «بالتعاون مع» مكتوبة في نص الرسالة.
    pub agent_coop_from_text: bool,
}

impl Record {
    fn from_parsed(p: ParsedRecord) -> Record {
        Record {
            no: 0,
            category: p.category,
            coop: p.coop,
            quantity: p.quantity,
            animal: p.animal,
            purpose: p.purpose,
            intention: p.intention,
            donors: p.donors,
            notes: p.notes,
            flags: p.flags,
            slaughter: p.slaughter,
            source: String::new(),
            agent_from_batch: p.agent_from_batch,
            agent_from_text: p.agent_from_text,
            agent_name_from_text: p.agent_name_from_text,
            agent_coop_from_text: p.agent_coop_from_text,
        }
    }
}

/// بلوك واحد -> سجلاته.
pub fn parse_block_records(
    lines: &[String],
    settings: &ParseSettings,
    mem: &Memory,
) -> Vec<Record> {
    let lines = join_split_start(&join_late_purpose(lines));
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| is_start_line(l))
        .map(|(i, _)| i)
        .collect();
    if starts.is_empty() {
        return Vec::new();
    }
    let mut records: Vec<Record> = Vec::new();
    let mut pre: Vec<String> = lines[..starts[0]].to_vec();
    for (k, si) in starts.iter().enumerate() {
        let ei = if k + 1 < starts.len() {
            starts[k + 1]
        } else {
            lines.len()
        };
        let mut seg: Vec<String> = lines[si + 1..ei].to_vec();
        let mut next_pre: Vec<String> = Vec::new();
        if k + 1 < starts.len() {
            let cut = find_cut(&seg);
            next_pre = seg[cut.min(seg.len())..].to_vec();
            seg = seg[..cut.min(seg.len())].to_vec();
        }
        let parsed = parse_record(&pre, &lines[*si], &seg, settings, mem);
        let mut rec = Record::from_parsed(parsed);
        // نص السجل: سطر البداية + سطوره لحد ما يبدأ سطر السجل اللي بعده (من غير
        // هيدرات السجل الجاي اللي بتتحسب في pre بتاعه).
        let mut own: Vec<String> = Vec::with_capacity(seg.len() + 1);
        own.push(lines[*si].clone());
        own.extend(seg.iter().cloned());
        rec.source = own.join("\n");
        records.push(rec);
        pre = next_pre;
    }
    records
}

/// لو السجل مفيهوش متبرعين: نجرب نطلّع أسماء من سطور الملاحظات.
pub fn rescue_donors(r: &mut Record, mem: &Memory) -> bool {
    let mut taken: Vec<(String, Donor)> = Vec::new();
    let mut rest: Vec<String> = Vec::new();
    // سطور «أهل بيت …» / «ال بيت …»: في الأصل ملاحظة، وممكن تبقى المتبرع في الحالة
    // الضيقة اللي تحت (سطر واحد بس ومفيش أي اسم متبرع تاني في السجل).
    let mut ahl_bayt: Vec<String> = Vec::new();
    for n in r.notes.clone() {
        let nn = norm(&n).trim().to_string();
        if is_match(regexes::ahl_bayt_re(), &nn) {
            ahl_bayt.push(n.clone());
            rest.push(n);
            continue;
        }
        let long_sentence = nn.split_whitespace().count() >= 8
            && nn
                .split_whitespace()
                .any(|t| regexes::SENTENCE_NAME_VERBS.contains(&t));
        if !has_letter(&n)
            || is_dua_text(&n)
            || is_note_line(&nn)
            || is_match(regexes::note_single_re(), &nn)
            || is_match(regexes::group_label_re(), &nn)
            || is_location_line(&n)
            || long_sentence
        {
            rest.push(n);
            continue;
        }
        let d = parse_donor_text(&n, mem);
        if d.name.is_empty() || is_truncated_name(&d.name) {
            rest.push(n);
            continue;
        }
        let hint = gender_hint(&d.t1, &d.t2);
        taken.push((
            n.clone(),
            Donor {
                title1: d.t1.clone(),
                title2: d.t2.clone(),
                name: d.name.clone(),
                hint,
                ..Default::default()
            },
        ));
    }
    // الاستثناء الضيق: لو مفيش أي اسم متبرع تاني، وسطر «أهل بيت …» هو الوحيد،
    // يبقى هو المتبرع باسمه زي ما اتكتب. لو فيه اسم تاني، بيفضل ملاحظة.
    if taken.is_empty() && ahl_bayt.len() == 1 {
        let raw = ahl_bayt[0].trim().to_string();
        let name = raw.trim_start_matches('و').trim().to_string();
        if !name.is_empty() {
            taken.push((
                raw.clone(),
                Donor {
                    name,
                    ..Default::default()
                },
            ));
            rest.retain(|x| x.trim() != raw);
        }
    }
    if taken.is_empty() {
        return false;
    }
    r.donors = taken.iter().map(|(_, d)| d.clone()).collect();
    r.notes = rest;
    r.flags.retain(|f| f != "مفيش أسماء متبرعين");
    let names = taken
        .iter()
        .map(|(n, _)| format!("\"{}\"", n))
        .collect::<Vec<_>>()
        .join(" / ");
    r.flags.push(format!(
        "مفيش أسماء متبرعين في الرسالة - الأسماء دي اتاخدت من الملاحظات، راجعها: {}",
        names
    ));
    let mut corr = Corrections::default();
    let _ = &mut corr;
    r.flags.extend(corr.flags());
    true
}

/// اسم متبرع ناقص: حرف عربي واحد بس بعد التطبيع (زي «ا» في «خروف صدقة بالاطعام عن ا»)
/// = نص مقطوع مش اسم. بيتشال ويتحط عليه flag مراجعة بدل ما يتسجل متبرع وهمي.
fn is_truncated_name(name: &str) -> bool {
    let n = norm(name);
    let mut letters = n
        .chars()
        .filter(|c| !c.is_whitespace() && !".,،:;-–—…()\"'".contains(*c));
    match (letters.next(), letters.next()) {
        (Some(c), None) => matches!(c as u32, 0x0621..=0x064A),
        _ => false,
    }
}

/// يشيل أسماء المتبرعين المقطوعة من السجل، وبيرجع true لو شال حاجة.
fn drop_truncated_donors(r: &mut Record) -> bool {
    let before = r.donors.len();
    r.donors.retain(|d| !is_truncated_name(&d.name));
    if r.donors.len() != before {
        r.flags
            .push("نص ناقص: اسم المتبرع مقطوع - راجعه".to_string());
        return true;
    }
    false
}

/// النتيجة النهائية لرسالة كاملة.
pub struct ParseAllResult {
    pub records: Vec<Record>,
    pub excluded: Vec<Record>,
    pub ignored: usize,
}

/// يحلل نص رسالة/محادثة كاملة (نقل `parse_all`).
pub fn parse_all(
    text: &str,
    start_no: i64,
    settings: &ParseSettings,
    mem: &Memory,
) -> ParseAllResult {
    // لازم قبل التنظيف: بيحفظ السطور الأصلية والتشكيل عشان نرجّعهم بعد التحليل.
    remember_original_lines(text);
    let text = clean_text(text);
    let mut raw: Vec<Record> = Vec::new();
    let mut ignored = 0usize;
    for blk in split_messages(&text) {
        let (lines, _dropped) = drop_chatter(&blk.split('\n').map(|s| s.to_string()).collect::<Vec<_>>());
        let mut recs = parse_block_records(&lines, settings, mem);
        if !recs.is_empty() {
            // سطر جوه رسالة سجل شكله تعليق/سؤال: مابيتشالش، بس السجل يروح مراجعة
            if lines.iter().any(|l| is_chatter_line(l)) {
                for r in recs.iter_mut() {
                    r.flags
                        .push("سطر شكله تعليق/سؤال جوه رسالة سجل - راجعه".to_string());
                }
            }
            raw.extend(recs);
        } else if has_letter(&blk) {
            ignored += 1;
        }
    }

    let mut records: Vec<Record> = Vec::new();
    let mut excluded: Vec<Record> = Vec::new();
    let mut seen: Vec<((String, String, Vec<String>), i64)> = Vec::new();
    for mut r in raw {
        drop_truncated_donors(&mut r);
        if r.donors.is_empty() && !rescue_donors(&mut r, mem) {
            r.flags.push("اتشال: مفيش أسماء متبرعين".to_string());
            excluded.push(r);
            continue;
        }
        let mut names: Vec<String> = r.donors.iter().map(|d| norm(&d.name)).collect();
        names.sort();
        let key = (r.animal.clone(), r.purpose.clone(), names);
        // «فاعل خير» وأخواتها مش تكرار: كل واحد متبرع مختلف مش عايز يصرّح باسمه،
        // فبنعدّي فحص التكرار للسجلات اللي كل متبرعيها بالصيغة دي.
        let anonymous = r.donors.iter().all(|d| is_anonymous_donor(&d.name));
        if !anonymous {
            if let Some((_, no)) = seen.iter().find(|(k, _)| *k == key) {
                let no = *no;
                r.flags
                    .push(format!("اتشال: مكرر - نفس بيانات السجل رقم {}", no));
                excluded.push(r);
                continue;
            }
        }
        r.no = start_no + records.len() as i64;
        seen.push((key, r.no));
        records.push(r);
    }

    // «(انثى)» / «(ذكر)» في آخر الاسم: نوع مش جزء من الاسم
    for r in records.iter_mut() {
        for d in r.donors.iter_mut() {
            if let Some((clean, g)) = split_name_gender(&d.name) {
                d.name = clean;
                if d.gender.is_empty() {
                    d.gender = g.clone();
                }
                d.hint = g;
            }
        }
    }

    // apply_memory_hints + restore_name_harakat
    for r in records.iter_mut() {
        for d in r.donors.iter_mut() {
            if d.hint.is_empty() {
                d.hint = memory_gender(mem, &d.name);
            }
        }
    }
    for r in records.iter_mut() {
        for d in r.donors.iter_mut() {
            d.name = restore_name_harakat(&d.name);
        }
    }

    ParseAllResult {
        records,
        excluded,
        ignored,
    }
}
