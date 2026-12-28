//! تحليل سجل واحد من أوله لآخره (نقل `parse_record`).

use fancy_regex::Regex;

use super::ctx::RecordCtx;
use super::donor_parser::fix_child_title_typos;
use super::duo::assign_dua_intentions;
use super::intent::{clean_intention_clause, is_location_line};
use super::intent_extra::resolve_intention;
use super::late::pull_late_purpose_intention;
use super::notes::{is_detail_line, process_start_leftover, restore_notes};
use super::post_lines::parse_record_post_lines;
use super::record::{finalize_record_donors, Donor, Memory};
use super::regexes;
use super::settings::{parse_record_header_full, ParseSettings};
use super::slaughter;
use super::start::parse_start;
use super::text::norm;

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn ci(s: &str, byte: usize) -> usize {
    let mut b = byte.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    s[..b].chars().count()
}

fn cut(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((b, _)) => &s[..b],
        None => s,
    }
}

fn cut_from(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((b, _)) => &s[b..],
        None => "",
    }
}

fn child_donor_in_int_re() -> Option<&'static Regex> {
    regexes::cached(
        r"(?<![ء-ي])(?P<title>للاطفال|الاطفال|للطفل|الطفل|للطفله|الطفله)(?![ء-ي])\s*/\s*(?P<name>[^،,؛;\n]+)",
    )
}

impl RecordCtx {
    /// إضافة نص نية بمعالجة لقب الطفل جوه النية (نقل `int_new` في parse_record).
    pub fn int_new_r(&mut self, s: &str) -> Option<usize> {
        let mut s = fix_child_title_typos(s.trim(), &mut self.corrections);
        let opens = s.matches('(').count();
        let closes = s.matches(')').count();
        if closes > opens && s.ends_with(')') {
            s = s
                .trim_end_matches(|c| c == ')' || c == ' ')
                .trim()
                .to_string();
        }
        if s.is_empty() {
            return None;
        }
        let ns = norm(&s);
        if let Some(rx) = child_donor_in_int_re() {
            if let Ok(Some(caps)) = rx.captures(&ns) {
                if let Some(m) = caps.get(0) {
                    let (cs, ce) = (ci(&ns, m.start()), ci(&ns, m.end()));
                    let donor_part = cut_from(&s, cs).to_string();
                    let donor_part = cut(&donor_part, ce - cs).to_string();
                    s = format!("{} {}", cut(&s, cs), cut_from(&s, ce))
                        .trim_matches(|c| " ،,؛;-".contains(c))
                        .to_string();
                    if !donor_part.trim().is_empty() {
                        self.add_donor_text(&donor_part, false);
                    }
                }
            }
        }
        if s.is_empty() {
            return None;
        }
        self.int_groups.push(s);
        Some(self.int_groups.len() - 1)
    }

    /// ملاحظة في مكان خانة النية (نقل `note_at_int`).
    pub fn note_at_int(&mut self, s: &str) {
        let strip = |x: &str| -> String {
            let n = norm(x);
            let n = match regexes::cached(r"^بني[هت]\s+") {
                Some(rx) => rx.replace(&n, "").into_owned(),
                None => n,
            };
            n.trim_matches(|c| c == ' ' || c == '.').to_string()
        };
        let core = strip(s);
        if self.notes.iter().any(|x| strip(x) == core) {
            return;
        }
        let n0 = self.notes.len();
        self.note_add(s);
        if self.notes.len() > n0 {
            if let Some(pos) = self.state.int_pos {
                if pos < n0 {
                    let item = self.notes.remove(self.notes.len() - 1);
                    self.notes.insert(pos, item);
                }
            }
        }
    }
}

/// سجل واحد بعد التحليل.
pub struct ParsedRecord {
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
    /// الترويسة (الوكيل/التعاون) جت من وكيل الباتش المختار، مش من نص الرسالة.
    pub agent_from_batch: bool,
    /// الترويسة (وكيل/تعاون/مؤسسة) مكتوبة في نص الرسالة نفسها.
    pub agent_from_text: bool,
    /// اسم الوكيل نفسه مكتوب في نص الرسالة (مش الافتراضي).
    pub agent_name_from_text: bool,
    /// «بالتعاون مع» مكتوبة في نص الرسالة.
    pub agent_coop_from_text: bool,
}

/// يحلل سجل واحد: سطور قبل سطر البداية، سطر البداية، والسطور اللي بعده.
pub fn parse_record(
    pre_lines: &[String],
    start_line: &str,
    post_lines: &[String],
    settings: &ParseSettings,
    mem: &Memory,
) -> ParsedRecord {
    let mut ctx = RecordCtx::default();
    ctx.mem_females = mem.females.clone();
    ctx.mem_females.extend(mem.extra_females.iter().cloned());
    ctx.mem_males = mem.males.clone();
    ctx.mem_males.extend(mem.extra_males.iter().cloned());
    ctx.mem_notes = mem.mem_notes.iter().cloned().collect();
    ctx.mem_ignored = mem.mem_ignored.iter().cloned().collect();

    // توصيات الذبح: بتتشال من السطور قبل التحليل، وبتتجمع في slaughter.
    let mut slaughter: Vec<String> = Vec::new();
    let pre_lines = slaughter::extract_lines(pre_lines, &mut slaughter);
    let post_lines = slaughter::extract_lines(post_lines, &mut slaughter);
    // سطر البداية: بنلقط "ضروري ..." بس من غير ما نغيّر السطر
    for f in slaughter::extract_from_line(start_line).1 {
        if !f.is_empty() && !slaughter.contains(&f) {
            slaughter.push(f);
        }
    }

    let header = parse_record_header_full(&pre_lines, settings, &mut ctx.notes);
    let category = header.category.clone();
    let coop = header.coop.clone();
    let agent_from_batch = header.from_batch;
    let agent_from_text = header.from_text;
    let agent_name_from_text = header.name_from_text;
    let agent_coop_from_text = header.coop_from_text;
    // الوكيل اللي مش متقرأ من ترويسة الرسالة = تخمين، لازم سبب مراجعة
    if agent_from_batch {
        ctx.flags.push(format!(
            "الوكيل «{}» اتحط من اختيار الباتش، مش مكتوب في ترويسة الرسالة - راجعه",
            category
        ));
    } else if !agent_from_text {
        ctx.flags.push(format!(
            "مفيش ترويسة وكيل في الرسالة — الوكيل اتحط «{}» افتراضيًا - راجعه",
            category
        ));
    }

    // ---------- سطر البداية ----------
    let st = parse_start(start_line);
    ctx.state.in_int = st.open;

    ctx.int_new_r(&st.intention);
    if !st.leftover.is_empty() {
        if !st.rest.trim().is_empty() && is_match(regexes::anon_only_re(), &norm(&st.rest)) {
            let c = clean_intention_clause(&st.leftover);
            ctx.int_new_r(&c);
        } else {
            let (left, left_int) = process_start_leftover(&st.leftover);
            if !left_int.is_empty() {
                // نية صريحة بلام التعليل: بتتثبّت زي ما هي
                ctx.pinned_intention = Some(left_int);
            }
            if !left.is_empty() {
                ctx.note_add(&left);
            }
        }
    }

    if !st.rest.trim().is_empty() {
        let r = st.rest.trim().to_string();
        ctx.add_donor_text(&r, true);
    }

    // ---------- باقي السطور ----------
    let post = post_lines;
    parse_record_post_lines(&post, &mut ctx, &mut |c: &mut RecordCtx, t: &str| {
        c.add_donor_text(t, false)
    });

    // ---------- التجميع والفحص ----------
    if ctx.state.in_int {
        ctx.flags
            .push("النية اتقرأت لآخر الرسالة من غير كلمة \"عن\" - راجعها".to_string());
    }
    if st.fida {
        ctx.int_groups.push("الفداء".to_string());
    }
    if !ctx.thanks_int.is_empty() && ctx.int_groups.is_empty() {
        let t = ctx.thanks_int[0].clone();
        ctx.int_groups.push(t);
    }

    let late_purpose = pull_late_purpose_intention(
        &mut ctx.notes,
        &mut ctx.int_groups,
        st.eat_default || st.purposes.is_empty(),
    );

    // ---- كل متبرع له نية مختلفة مكتوبة جنب اسمه؟ ----
    let mut owned: std::collections::HashMap<usize, Vec<String>> = std::collections::HashMap::new();
    for (gi, di) in ctx.int_owner.clone() {
        if let Some(g) = ctx.int_groups.get(gi) {
            owned.entry(di).or_default().push(g.clone());
        }
    }
    let mut distinct: Vec<String> = Vec::new();
    for txts in owned.values() {
        let joined = norm(&txts.join(" ")).split_whitespace().collect::<Vec<_>>().join(" ");
        if !distinct.contains(&joined) {
            distinct.push(joined);
        }
    }
    let heads: Vec<(String, String)> = ctx
        .name_tails
        .iter()
        .filter_map(|t| ctx.name_tails_heads.get(t).map(|h| (t.clone(), h.clone())))
        .collect();
    let owned_gi: std::collections::HashMap<usize, usize> = ctx
        .int_owner
        .iter()
        .map(|(gi, di)| (*gi, *di))
        .collect();
    let mut field_out: Vec<String> = Vec::new();
    let assigned = assign_dua_intentions(
        &mut ctx.donors,
        &ctx.int_groups,
        &mut ctx.notes,
        &heads,
        &mut ctx.flags,
        &owned_gi,
        Some(&mut field_out),
    );

    let mut intention;
    // ملاحظات "بنية …" اللي بتحل مكان خانة النية (زي note_at_int في البايثون):
    // بتتجمّع من حل النية وبتتحط في الملاحظات في مكان سطر النية.
    let mut at_int_all: Vec<String> = Vec::new();
    if assigned {
        let entries: Vec<(usize, Vec<String>)> = owned.iter().map(|(k, v)| (*k, v.clone())).collect();
        for (di, txts) in entries {
            if ctx.donors[di].intention.is_empty() {
                let r = resolve_intention(&txts, &mut ctx.flags, &mut ctx.notes, false);
                ctx.donors[di].intention = r.intention;
                at_int_all.extend(r.at_int);
            }
        }
        intention = field_out.first().cloned().unwrap_or_default();
    } else if owned.len() >= 2 && distinct.len() >= 2 {
        let entries: Vec<(usize, Vec<String>)> = owned.iter().map(|(k, v)| (*k, v.clone())).collect();
        for (di, txts) in entries {
            let r = resolve_intention(&txts, &mut ctx.flags, &mut ctx.notes, false);
            ctx.donors[di].intention = r.intention;
            at_int_all.extend(r.at_int);
        }
        let rest_groups: Vec<String> = ctx
            .int_groups
            .iter()
            .enumerate()
            .filter(|(gi, _)| !ctx.int_owner.contains_key(gi))
            .map(|(_, g)| g.clone())
            .collect();
        intention = if rest_groups.is_empty() {
            String::new()
        } else {
            let r = resolve_intention(&rest_groups, &mut ctx.flags, &mut ctx.notes, true);
            at_int_all.extend(r.at_int);
            r.intention
        };
    } else {
        let r = resolve_intention(&ctx.int_groups, &mut ctx.flags, &mut ctx.notes, true);
        at_int_all.extend(r.at_int);
        intention = r.intention;
    }
    for s in at_int_all {
        ctx.note_at_int(&s);
    }

    // النية المثبّتة (بلام التعليل) بتغلب أي اختيار تاني وبتفضل بنصها الكامل
    if let Some(p) = ctx.pinned_intention.clone() {
        if !p.trim().is_empty() {
            intention = p;
        }
    }
    // نية مكتوبة في سطر ملاحظة لوحدها («لتفريج الكرب»): تتحول للنية وتتشال من الملاحظات
    if intention.trim().is_empty() {
        let found = ctx
            .notes
            .iter()
            .position(|n| super::intent_extra::intention_only_note(n).is_some());
        if let Some(i) = found {
            let note = ctx.notes.remove(i);
            if let Some(t) = super::intent_extra::intention_only_note(&note) {
                intention = t;
                ctx.flags.push(format!(
                    "النية «{}» اتاخدت من سطر الملاحظة «{}» - راجعها",
                    intention,
                    note.trim()
                ));
            }
        }
    }

    finalize_record_donors(
        &mut ctx.donors,
        &mut ctx.notes,
        &mut ctx.flags,
        &ctx.name_tails,
        &mut intention,
        &st,
        mem,
        &mut ctx.corrections,
    );
    super::record::apply_paren_intentions(&mut ctx.donors, &mut intention);

    let mut purpose = if !late_purpose.is_empty() {
        late_purpose
    } else {
        st.purposes.first().cloned().unwrap_or_default()
    };
    let mut intention = intention;
    // «صدقة بالإطعام بنية النذر»: النذر غرض مش نية — الغرض بيبقى «نذر» والنية تفضل
    // فاضية. باقي الأغراض زي «عقيقة بنية …» مابتتغيّرش، و«نذر» المكتوبة غرض أصلًا
    // بتفضل زي ما هي.
    if norm(&purpose) == norm("صدقة")
        && matches!(norm(&intention).as_str(), "نذر" | "النذر")
    {
        purpose = "نذر".to_string();
        intention = String::new();
    }

    ParsedRecord {
        category,
        coop,
        agent_from_batch,
        agent_from_text,
        agent_name_from_text,
        agent_coop_from_text,
        quantity: st.count.to_string(),
        animal: st.animal.clone(),
        purpose,
        intention,
        notes: restore_notes(&ctx.notes),
        slaughter,
        donors: ctx.donors,
        flags: ctx.flags,
    }
}

/// للاستخدام الداخلي في الاختبارات: هل السطر تفاصيل؟
pub fn _unused_is_detail(s: &str, have: bool) -> bool {
    is_detail_line(s, have)
}

/// للاستخدام الداخلي: هل السطر مكان؟
pub fn _unused_is_location(s: &str) -> bool {
    is_location_line(s)
}
