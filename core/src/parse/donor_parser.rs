//! محلّل سطور المتبرعين (نقل `_make_donor_text_parser`).
//!
//! نفس تقسيم بايثون: تنظيف وتقسيم السطر، بعدين تحليل المرشح، بعدين إلحاقه بالسجل.

use fancy_regex::Regex;

use super::ctx::RecordCtx;
use super::donor::parse_donor_text;
use super::donor_extra::{gender_hint, rahim_suffix};
use super::donor_lines::{
    child_paren_to_title, is_deceased_t1, split_comma_and, split_dua_tail, split_marhoum_and,
};
use super::intent::{clean_intention_clause, is_dua_text, is_location_line, starts_dua, thanks_intention};
use super::notes::{is_detail_line, is_paren_note, looks_like_sentence};
use super::donor::DonorText;
use super::record::{deceased_kind, Donor};
use super::regexes;
use super::text::{cmp_text, norm, remove_norm};

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn m_start(rx: &Regex, s: &str) -> Option<(usize, usize)> {
    rx.find(s).ok().flatten().map(|m| (m.start(), m.end()))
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

fn ci(s: &str, byte: usize) -> usize {
    let mut b = byte.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    s[..b].chars().count()
}

fn join_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn has_letter(s: &str) -> bool {
    is_match(regexes::has_letter(), s)
}

fn has_digit(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit() || ('\u{0660}'..='\u{0669}').contains(&c))
}

fn split_by(rx: &Regex, s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut last = 0usize;
    for m in rx.find_iter(s).flatten() {
        out.push(s[last..m.start()].to_string());
        last = m.end();
    }
    out.push(s[last..].to_string());
    out
}

fn in_list(list: &[&str], w: &str) -> bool {
    list.iter().any(|x| *x == w)
}

fn re(pattern: &str) -> Option<Regex> {
    regexes::cached(pattern).cloned()
}

// ---- التعرف على "الطفل / الطفلة" حتى مع الأخطاء الإملائية ----
const CHILD_TARGETS: &[(&str, &str)] = &[
    ("الطفل", "الطفل"),
    ("للطفل", "الطفل"),
    ("الطفله", "الطفلة"),
    ("للطفله", "الطفلة"),
];
const CHILD_NOT_TYPO: &[&str] = &[
    "الطفيل", "الطفيله", "طفيل", "الطبل", "الطبله", "الطفلي", "الطفيلي", "الطيفل", "الطلق",
    "الطلل", "الطفح", "الطفره",
];
const CHILD_PUNCT: &str = ".,،:;-()؛*\"'«»";

/// مسافة التحرير (إضافة/حذف/استبدال/تبديل حرفين متجاورين = خطوة).
pub fn osa_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (la, lb) = (a.len(), b.len());
    let mut d = vec![vec![0usize; lb + 1]; la + 1];
    for i in 0..=la {
        d[i][0] = i;
    }
    for j in 0..=lb {
        d[0][j] = j;
    }
    for i in 1..=la {
        for j in 1..=lb {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[la][lb]
}

/// "تلطفله" / "الطفه" -> "الطفلة"؛ None لو مش شبه الطفل/الطفلة.
pub fn fuzzy_child_norm(n: &str) -> Option<&'static str> {
    let n = n.trim_matches(|c| CHILD_PUNCT.contains(c));
    let chars: Vec<char> = n.chars().collect();
    if chars.len() < 4 || chars.len() > 8 {
        return None;
    }
    if !chars.iter().all(|c| ('\u{0621}'..='\u{064A}').contains(c)) {
        return None;
    }
    if CHILD_TARGETS.iter().any(|(t, _)| *t == n) || CHILD_NOT_TYPO.contains(&n) {
        return None;
    }
    if regexes::_T2_FULL.iter().any(|(k, _)| *k == n)
        || regexes::_T2_BARE.iter().any(|(k, _)| *k == n)
        || regexes::KNOWN_TITLE_TOKENS.contains(&n)
    {
        return None;
    }
    let mut found: Vec<(usize, &'static str, &'static str)> = Vec::new();
    for (tgt, canon) in CHILD_TARGETS {
        let d = osa_distance(n, tgt);
        if d <= 1 || (d == 2 && chars.len() >= 6 && n.contains("طف")) {
            found.push((d, tgt, canon));
        }
    }
    if found.is_empty() {
        return None;
    }
    let best = found.iter().map(|(d, _, _)| *d).min().unwrap_or(0);
    let mut canons: Vec<&'static str> = Vec::new();
    for (_, _, c) in found.iter().filter(|(d, _, _)| *d == best) {
        if !canons.contains(c) {
            canons.push(c);
        }
    }
    if canons.len() == 1 {
        return Some(canons[0]);
    }
    let last = chars.last().copied().unwrap_or(' ');
    let mut same_end: Vec<&'static str> = Vec::new();
    for (d, t, c) in found.iter() {
        if *d == best && t.chars().last() == Some(last) && !same_end.contains(c) {
            same_end.push(c);
        }
    }
    if same_end.len() == 1 {
        Some(same_end[0])
    } else {
        None
    }
}

/// يصحح كلمة الطفل/الطفلة المكتوبة غلط قبل الشرطة المائلة.
pub fn fix_child_title_typos(text: &str, corr: &mut super::record::Corrections) -> String {
    if !text.contains('/') {
        return text.to_string();
    }
    let nt = norm(text);
    let mut spans: Vec<(usize, usize)> = regexes::_child_before_slash_re()
        .captures_iter(&nt)
        .flatten()
        .filter_map(|c| c.get(1).map(|m| (m.start(), m.end())))
        .collect();
    spans.reverse();
    let mut out = text.to_string();
    for (s, e) in spans {
        let (cs, ce) = (ci(&nt, s), ci(&nt, e));
        let old = cut(&out, ce).to_string();
        let old = cut_from(&old, cs).to_string();
        if let Some(fixed) = fuzzy_child_norm(&old) {
            corr.log_fix("اللقب الثاني", &old, fixed);
            let mut n = String::new();
            n.push_str(cut(&out, cs));
            n.push_str(fixed);
            n.push_str(cut_from(&out, ce));
            out = n;
        }
    }
    out
}

/// "اسامة ابوالخير وزوجته سارة محمد عادل" -> جزئين.
pub fn split_spouse_part(part: &str) -> Vec<String> {
    let p = part.trim();
    let caps = match regexes::_spouse_split_re().captures(p).ok().flatten() {
        Some(c) => c,
        None => return vec![part.to_string()],
    };
    let get = |i: usize| caps.get(i).map(|m| m.as_str().to_string()).unwrap_or_default();
    let (a, b, rest) = (get(1), get(2), get(3));
    let toks: Vec<String> = norm(&rest).split_whitespace().map(|t| t.to_string()).collect();
    if toks.len() < 2 {
        return vec![part.to_string()];
    }
    let bad_extra = [
        "رحمها", "رحمه", "رحمهم", "الله", "عليها", "عليه", "حفظها", "حفظه", "شفاها", "شفاه",
        "الحاجه", "الحاج",
    ];
    for t in &toks {
        let in_bad = in_list(regexes::RELATION_WORDS, t)
            || in_list(regexes::REL_PEOPLE, t)
            || bad_extra.contains(&t.as_str())
            || (t.starts_with('و')
                && t.chars().count() > 1
                && in_list(regexes::RELATION_WORDS, cut_from(t,1)))
            || regexes::DUA_STEMS.iter().any(|s| t.starts_with(s));
        if in_bad {
            return vec![part.to_string()];
        }
    }
    if a.split_whitespace().count() < 1 || !is_match(&re(r"[\u0621-\u064A]{2,}").unwrap(), &a) {
        return vec![part.to_string()];
    }
    vec![a, b]
}

/// سطر عليه 👈 وفيه كلمة مكان + كلمة مش مكان = اسم مش مكان.
pub fn name_after_pointer(s: &str) -> bool {
    let stop = [
        "من", "في", "ب", "محافظه", "مدينه", "قريه", "بقريه", "بمدينه", "بمحافظه",
    ];
    let toks: Vec<String> = norm(s)
        .split(|c: char| {
            c.is_whitespace() || matches!(c, '_' | '.' | ',' | '،' | '-' | ':' | '/')
        })
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .collect();
    toks.len() >= 2
        && toks
            .iter()
            .any(|t| !regexes::LOCATION_TOKENS.contains(&t.as_str()) && !stop.contains(&t.as_str()))
}

fn num_prefix_re() -> Option<Regex> {
    re(r"^\s*[0-9\u0660-\u0669]+\s*(?:[-\u2013).]+|//+)\s*")
}

fn child_slash_head_re() -> Option<Regex> {
    re(r"^\s*(?:للاطفال|الاطفال|للطفل|الطفل|للطفله|الطفله)(?![ء-ي])\s*/")
}

fn tayyib_only_re() -> Option<Regex> {
    re(r"^\s*الطيب(?:ين|ات)\s*$")
}

fn purpose_word_re() -> Option<Regex> {
    re(r"^(?:عقيقه|صدقه|نذر|روح)[\s.،:]*$")
}

fn marhoum_or_maghfoor_re() -> Option<Regex> {
    re(r"مغفور|مرحوم")
}

fn zawja_re() -> Option<Regex> {
    re(r"وزوجت")
}

impl RecordCtx {
    /// معالج نص متبرع كامل (نقل `add_donor_text`).
    pub fn add_donor_text(&mut self, text: &str, from_rest: bool) {
        let nt = norm(text);
        // سطر يبدأ بـ«و» + حرف/فعل («وأن يكفيهم الله…») = دعاء كامل في الملاحظات
        let first_tok = nt.split_whitespace().next().unwrap_or("");
        const WAW_STARTS: [&str; 10] = [
            "وان", "واذا", "وادعو", "وادعوا", "وندعو", "وندعوا", "ونسال", "ونسأل", "ويقول", "وتقول",
        ];
        if WAW_STARTS.contains(&first_tok) {
            let t = join_ws(text);
            if !t.is_empty() {
                self.note_add(&t);
            }
            return;
        }
        // سطر كله مرافق («وبيتهما واولادهما» / «وأسرته وأهله») = مرافق مش متبرع
        let ctoks: Vec<&str> = nt.split_whitespace().collect();
        let rel_word = |w: &str| -> bool {
            regexes::RELATION_WORDS.contains(&w)
                || w.strip_prefix('و')
                    .map(|r| r.chars().count() > 2 && regexes::RELATION_WORDS.contains(&r))
                    .unwrap_or(false)
        };
        if !ctoks.is_empty()
            && ctoks.len() <= 4
            && ctoks.iter().any(|w| w.chars().count() > 1)
            && ctoks.iter().all(|w| rel_word(w))
        {
            let t = join_ws(text);
            if !t.is_empty() {
                self.note_add(&t);
            }
            return;
        }
        if is_match(regexes::gift_line_re(), &nt) {
            return;
        }
        if is_match(regexes::rel_line_re(), &nt) {
            let t = join_ws(&text.replace('/', " "));
            if self.notes.last().map(|x| x == "من").unwrap_or(false) {
                if let Some(last) = self.notes.last_mut() {
                    *last = format!("من {}", t);
                }
            } else {
                self.note_add(&t);
            }
            return;
        }
        if let Some(caps) = regexes::kulla_re().captures(&nt).ok().flatten() {
            if let Some(m) = caps.name("t") {
                self.sticky_t1 = m.as_str().to_string();
            }
            return;
        }
        // «كلا من:» / «كل من» / «جميع» = كلام تجميع، مش اسم متبرع
        {
            let mut toks = nt.split_whitespace();
            let mut first = toks.next().unwrap_or("");
            if first == "عن" {
                first = toks.next().unwrap_or("");
            }
            if matches!(first, "كلا" | "كل" | "جميع") {
                return;
            }
        }
        let mut text = text.to_string();
        if let Some(caps) = regexes::occasion_re().captures(&nt).ok().flatten() {
            if let Some(m) = caps.name("occ") {
                let ci_ = ci(&nt, m.end());
                self.note_add(&join_ws(cut(&text, ci_)));
                text = cut_from(&text, ci_).to_string();
            } else {
                let e = ci(&nt, caps.get(0).map(|m| m.end()).unwrap_or(0));
                text = cut_from(&text, e).to_string();
            }
            if !has_letter(&text) {
                return;
            }
        }
        let nt = norm(&text);
        if let Some(caps) = regexes::purpose_clause_re().captures(&nt).ok().flatten() {
            let p = caps.name("p").map(|m| m.as_str().to_string()).unwrap_or_default();
            self.int_new(if p.starts_with("صدق") { "صدقة" } else { "الفداء" });
            let e = ci(&nt, caps.get(0).map(|m| m.end()).unwrap_or(0));
            text = cut_from(&text, e).to_string();
            if !has_letter(&text) {
                return;
            }
        }
        let nt = norm(&text);
        if let Some(caps) = regexes::anon_clause_re().captures(&nt).ok().flatten() {
            if let Some(what) = caps.name("what") {
                let e = ci(&nt, what.end());
                self.int_new(&clean_intention_clause(cut(&text, e)));
            }
            let (s, e) = match (caps.name("anon")) {
                Some(m) => (ci(&nt, m.start()), ci(&nt, m.end())),
                None => (0, text.chars().count()),
            };
            text = cut_from(&text, s).to_string();
            let want = e - s;
            text = cut(&text, want).to_string();
        }
        // "بالإطعام عن الطفل /" = "الطفل /"
        let nt = norm(&text);
        if let Some((_, e)) = m_start(regexes::eat_re(), &nt) {
            let after = cut_from(&nt, ci(&nt, e));
            let ok = after.is_empty()
                || after
                    .chars()
                    .next()
                    .map(|c| {
                        c.is_whitespace()
                            || matches!(c, '/' | ':' | '.' | '\u{2026}' | '،' | ',' | '؛')
                    })
                    .unwrap_or(true);
            if ok {
                let e2 = ci(&nt, e);
                let mut rest = cut_from(&text, e2).to_string();
                if let Some(rx) = re(r"^\s*عن(?=[\s/:.…،,؛]|$)") {
                    rest = rx.replace(&rest, " ").into_owned();
                }
                text = rest;
            }
        }
        let mut cur = text.clone();
        if let Some(rx) = re(r"^\s*عن(?=[\s/:.…،,؛]|$)") {
            cur = rx.replace(&cur, " ").into_owned();
        }
        if let Some(rx) = re(r"^\s*كل\s+من(?=\s|$)") {
            cur = rx.replace(&cur, " ").into_owned();
        }
        if from_rest {
            if let Some(rx) = re(r"^\s*عن\s+(?=\S)") {
                cur = rx.replace(&cur, "").into_owned();
            }
        }
        if let Some(rx) = re(r"^\s*من\s+(?=(?:ال)?(?:مغفور|مرحوم))") {
            cur = rx.replace(&cur, " ").into_owned();
        }
        let trimmed = norm(&cur).trim_matches(|c| " .،:/".contains(c)).to_string();
        if trimmed == "كل" || trimmed == "كلا" {
            return;
        }
        let pointer = is_match(regexes::donor_split(), &cur);
        let mut parts: Vec<String> = Vec::new();
        for p0 in split_by(regexes::donor_split(), &cur) {
            for sp in split_spouse_part(&p0) {
                parts.push(sp);
            }
        }
        for part in parts {
            self.process_donor_candidate(&part, from_rest, pointer);
        }
    }

    /// يعالج مرشح متبرع واحد (نقل `process_donor_candidate`).
    pub fn process_donor_candidate(&mut self, part: &str, from_rest: bool, pointer: bool) {
        let cleaned = regexes::emoji_re().replace_all(part, "").into_owned();
        let mut part = fix_child_title_typos(cleaned.trim(), &mut self.corrections);
        part = child_paren_to_title(&part);
        if let Some(rx) = num_prefix_re() {
            part = rx.replace(&part, "").into_owned();
        }
        if !has_letter(&part) {
            return;
        }
        let npart = norm(&part);
        if is_match(&child_slash_head_re().unwrap(), &npart) {
            let d = {
                let mem = super::record::Memory {
                    females: self.mem_females.clone(),
                    males: self.mem_males.clone(),
                    ..Default::default()
                };
                parse_donor_text(&part, &mem)
            };
            self.append_parsed_donor(d, from_rest);
            return;
        }
        // "حسن ذهب ،و الحاجة راندا" = متبرعين
        let pieces = split_comma_and(&part);
        if pieces.len() > 1 {
            for pc in pieces {
                self.add_donor_text(&pc, from_rest);
            }
            return;
        }
        // "سليم العوضى والمرحوم فؤاد العوضى" = متبرعين
        let mp = split_marhoum_and(&part);
        if mp.len() > 1 {
            let mut right = mp[1].clone();
            if is_deceased_t1(&self.sticky_t1) {
                self.sticky_t1 = "المغفور لهم".to_string();
                let rn = norm(&right);
                let cut_at = m_start(regexes::marhoum_head_re(), &rn)
                    .map(|(_, e)| ci(&rn, e))
                    .unwrap_or(0);
                if cut_at > 0 {
                    right = cut_from(&right, cut_at).trim().to_string();
                }
                self.flags.push(format!(
                    "السطر \"{}\" اتقسم لمتبرعين (\"و المرحوم\" = متبرع تاني) واتحط للاتنين اللقب الأول \"المغفور لهم\" - راجعه",
                    join_ws(&part)
                ));
            } else {
                self.flags.push(format!(
                    "السطر \"{}\" اتقسم لمتبرعين (\"و المرحوم\" = متبرع تاني) - راجعه",
                    join_ws(&part)
                ));
            }
            for pc in [mp[0].clone(), right] {
                self.add_donor_text(&pc, from_rest);
            }
            return;
        }
        let mut key = cmp_text(&part);
        if from_rest {
            if !self.rest_keys.contains(&key) {
                self.rest_keys.push(key.clone());
            }
        } else if self.rest_keys.contains(&key) {
            self.flags.push(format!(
                "الاسم \"{}\" متكرر في سطر العدد والنوع والغرض - اتحذف التكرار",
                part
            ));
            return;
        }
        if self.mem_ignored.contains(&key) || is_match(regexes::system_re(), &part) {
            return;
        }
        // سطر دعاء/شكر كامل: كله ملاحظة
        if starts_dua(&part) {
            let th = thanks_intention(&part);
            if !th.is_empty() {
                self.thanks_int.push(th);
            }
            self.note_add(&part);
            self.child_reset();
            return;
        }
        // سطر بين أقواس / جملة بعد أول متبرع: ملاحظة زي ما هي
        if !is_match(regexes::int_re(), &norm(&part))
            && (is_paren_note(&part)
                || (!self.donors.is_empty() && looks_like_sentence(&part))
                || is_detail_line(&part, !self.donors.is_empty()))
        {
            self.note_add(&part);
            let pn = norm(&part);
            let first = pn.split_whitespace().next().unwrap_or("").to_string();
            if !first.is_empty()
                && regexes::DETAIL_FIRST_WORDS.contains(&first.as_str())
                && !has_digit(&part)
            {
                self.state.await_date = true;
            }
            self.child_reset();
            return;
        }
        let pn = norm(&part);
        let pn_trim = pn.trim_matches(|c| " .،:/".contains(c));
        if pn_trim == "بنت" || pn_trim == "ولد" || pn_trim == "ابن" {
            return;
        }
        let pt: Vec<String> = pn.split_whitespace().map(|t| t.to_string()).collect();
        if !pt.is_empty()
            && pt.iter().any(|w| w == "عن")
            && pt.iter().all(|w| regexes::_PURPOSE_ONLY.contains(&w.as_str()))
        {
            return;
        }
        if !pt.is_empty() && regexes::REASON_FIRST_WORDS.contains(&pt[0].as_str()) {
            let pref = if from_rest { "عن " } else { "" };
            self.note_add(&format!("{}{}", pref, part));
            self.child_reset();
            return;
        }
        // "ل احمد هنداوي" -> الاسم من غير "ل"، و"اسم ل سبب..." -> السبب ملاحظة
        let tk: Vec<String> = part.split_whitespace().map(|t| t.to_string()).collect();
        if tk.len() >= 3 && norm(&tk[0]) == "ل" {
            part = tk[1..].join(" ");
            key = cmp_text(&part);
        } else {
            for i in 2..tk.len().saturating_sub(1) {
                if norm(&tk[i]) == "ل"
                    && (tk.len() - i >= 4
                        || tk[i..]
                            .iter()
                            .any(|w| regexes::SENT_WORDS.contains(&norm(w).as_str())))
                {
                    self.note_add(&tk[i..].join(" "));
                    part = tk[..i].join(" ");
                    key = cmp_text(&part);
                    break;
                }
            }
        }
        // "اسم / وفداء عن X": اللي بعد "/" وفيه "عن" ملاحظة
        if part.contains(" / ") {
            if let Some((l, r)) = part.split_once(" / ") {
                if has_letter(l) && norm(r).split_whitespace().any(|w| w == "عن") {
                    self.note_add(r.trim());
                    part = l.trim().to_string();
                    key = cmp_text(&part);
                }
            }
        }
        // تفاصيل تنفيذ في آخر الاسم
        let pn = norm(&part);
        if let Some((s, e)) = m_start(regexes::exec_tail_re(), &pn) {
            let (cs, ce) = (ci(&pn, s), ci(&pn, e));
            let before = cut(&part, cs).to_string();
            if has_letter(&before) {
                self.flags.push(format!(
                    "اتحذف من اسم \"{}\" الجزء \"{}\" (تفاصيل تنفيذ) - راجعه",
                    before.trim(),
                    cut(&part, ce).trim_start_matches(&before).trim()
                ));
                part = before.trim().to_string();
                key = cmp_text(&part);
            }
        }
        // "الطيبين" لوحدها: مش اسم ولا ملاحظة
        let pn = norm(&part);
        if is_match(regexes::tayyib_group_re(), &pn) {
            let toks: Vec<&str> = pn.split_whitespace().collect();
            if toks != ["الطيبين"] {
                self.flags.push(format!(
                    "اللقب الأول \"{}\" اتحول لـ \"الطيبين\" - راجعه",
                    join_ws(&part)
                ));
            }
            self.sticky_t1 = "الطيبين".to_string();
            return;
        }
        // اسم + دعاء في نفس السطر
        let (head, tail) = split_dua_tail(&part);
        if !tail.is_empty() && has_letter(&head) && !is_dua_text(&head) && !self.mem_notes.contains(&cmp_text(&head)) {
            self.name_tails.push(tail.trim().to_string());
            self.name_tails_heads
                .insert(tail.trim().to_string(), head.trim().to_string());
            self.note_add(&tail);
            part = head;
            key = cmp_text(&part);
            let pn = norm(&part);
            if is_match(&tayyib_only_re().unwrap(), &pn) {
                self.sticky_t1 = "الطيبين".to_string();
                return;
            }
        }
        // دعاء / ملاحظة (مبني على القواعد أو على اللي اتعلمه)
        let npart = norm(&part).trim().to_string();
        if self.mem_notes.contains(&key)
            || is_dua_text(&part)
            || is_match(regexes::note_single_re(), &npart)
            || is_match(regexes::group_label_re(), &npart)
            || npart == "و"
            || npart == "او"
        {
            if npart == "و" || npart == "او" {
                return;
            }
            if is_match(&purpose_word_re().unwrap(), &npart) {
                return;
            }
            let (cleaned, _) = remove_norm(&part, regexes::bidn_re());
            let t = cleaned.trim().to_string();
            self.note_add(if t.is_empty() { &part } else { &t });
            self.child_reset();
            return;
        }
        // عنوان "اسم الطفل" -> مش اسم، بس بيحدد النوع
        let mut part = part;
        let npart = norm(&part);
        if let Some(caps) = regexes::child_label_re().captures(&npart).ok().flatten() {
            let who = caps.name("who").map(|m| m.as_str().to_string()).unwrap_or_default();
            self.child_state = 1;
            self.child_hint = super::donor_lines::child_hint(&who);
            self.child_last = None;
            self.child_t2 = if who.starts_with("الطفل") {
                if who.ends_with('ه') {
                    "الطفلة".to_string()
                } else {
                    "الطفل".to_string()
                }
            } else {
                String::new()
            };
            let e = ci(&npart, caps.get(0).map(|m| m.end()).unwrap_or(0));
            part = cut_from(&part, e).trim().to_string();
            if !has_letter(&part) {
                return;
            }
        }
        if !self.donors.is_empty()
            && is_location_line(&part)
            && !(pointer && name_after_pointer(&part))
        {
            self.note_add(&join_ws(&part.replace('_', " ")));
            return;
        }
        let d = {
                let mem = super::record::Memory {
                    females: self.mem_females.clone(),
                    males: self.mem_males.clone(),
                    ..Default::default()
                };
                parse_donor_text(&part, &mem)
            };
        self.append_parsed_donor(d, from_rest);
    }

    fn child_reset(&mut self) {
        self.child_state = 0;
        self.child_hint.clear();
        self.child_last = None;
    }

    /// قواعد سياق الألقاب والترحم (نقل `apply_donor_title_rules`).
    pub fn apply_donor_title_rules(&mut self, d: &mut DonorText) -> String {
        let ctx_t1 = if !self.sticky_t1.is_empty() {
            self.sticky_t1.clone()
        } else {
            self.pending_t1.clone()
        };
        // "المغفور لها ... / السيده/ عائشه": السيدة بعد المتوفي = لقب تاني
        if !d.name.is_empty()
            && !ctx_t1.is_empty()
            && matches!(deceased_kind(&ctx_t1).as_str(), "m" | "f")
            && d.t2.is_empty()
        {
            let t1n = norm(&d.t1).trim().to_string();
            if ["السيده", "السيد", "الشيخ", "الشيخه"].contains(&t1n.as_str()) {
                d.t2 = match t1n.as_str() {
                    "السيده" => "السيدة".to_string(),
                    "الشيخه" => "الشيخة".to_string(),
                    _ => d.t1.trim().to_string(),
                };
                d.t1.clear();
            }
        }
        if !d.name.is_empty()
            && !d.t1.is_empty()
            && !d.t2.is_empty()
            && !is_match(regexes::desc_t1_re(), &norm(&d.t1))
        {
            let t1n = norm(&d.t1).trim().to_string();
            if regexes::REL_T1_WORDS.contains(&t1n.as_str())
                && !ctx_t1.is_empty()
                && !d.t1.starts_with("المغفور")
            {
                d.name = format!("{} {}/ {}", d.t1, d.t2, d.name);
                d.t1.clear();
                d.t2.clear();
            }
        }
        // "الأخ" / "الوالد" بعد "المغفور له": لقب أول واحد
        if !d.name.is_empty()
            && !d.t1.is_empty()
            && !ctx_t1.is_empty()
            && is_deceased_t1(&ctx_t1)
            && is_match(regexes::combine_t1_re(), norm(&d.t1).trim())
        {
            d.t1 = format!("{} {}", ctx_t1, d.t1);
        }
        if !d.t1.is_empty() && is_match(regexes::desc_t1_re(), &norm(&d.t1)) {
            if !(!d.name.is_empty() && !ctx_t1.is_empty() && is_deceased_t1(&ctx_t1)) {
                let (x, _) = remove_norm(&d.t1, regexes::shaa_allah_re());
                d.t1 = join_ws(&x);
            }
            if !d.name.is_empty()
                && !ctx_t1.is_empty()
                && is_deceased_t1(&ctx_t1)
                && !is_match(&marhoum_or_maghfoor_re().unwrap(), &norm(&d.t1))
            {
                let (desc, gone) = remove_norm(&d.t1, regexes::shaa_allah_re());
                d.t1 = join_ws(&format!("{} {}", ctx_t1, desc));
                if !gone.is_empty() {
                    self.flags.push(format!(
                        "اتشالت \"إن شاء الله\" من اللقب الأول \"{}\" لأنها مكررة مع \"بإذن الله\" - راجعه",
                        d.t1
                    ));
                }
            }
            if is_match(regexes::desc_flag_re(), &norm(&d.t1)) {
                self.flags.push(format!(
                    "\"{}\" لقب وصفي مش اسم متبرع - اتحط في اللقب الأول",
                    d.t1
                ));
            }
        }
        // "... رحمة الله عليها": اللقب الأول "المغفور لها"
        if !d.name.is_empty()
            && !d.rahma_pron.is_empty()
            && d.t1.is_empty()
            && !(!ctx_t1.is_empty() && !is_deceased_t1(&ctx_t1))
            && !(is_match(&zawja_re().unwrap(), &d.name) && norm(&d.rahma).contains("رحمها"))
        {
            d.t1 = format!("المغفور {}", d.rahma_pron);
            d.rt = d.rahma.clone();
            d.rahma.clear();
        }
        ctx_t1
    }

    /// يربط نتيجة تحليل الاسم بالسياق ويضيف المتبرع (نقل `append_parsed_donor`).
    pub fn append_parsed_donor(&mut self, mut d: DonorText, from_rest: bool) {
        if !d.dropped.is_empty() {
            let line = d.orig_line.clone();
            for w in d.dropped.clone() {
                self.corrections.log_fix("__drop__", w.trim(), &line);
            }
        }
        if d.from_tail && !d.name.is_empty() {
            self.state.from_pending = true;
        }
        let ctx_t1 = self.apply_donor_title_rules(&mut d);
        if d.name.is_empty() {
            if !d.marhoum.is_empty() {
                self.pending_rahim = d.marhoum.clone();
            }
            if !d.t1.is_empty() && norm(&d.t1) == "زوجه" {
                self.pending_t1 = d.t1.clone();
                if !d.t2.is_empty() {
                    self.sticky_t2 = d.t2.clone();
                }
                return;
            }
            if !d.t1.is_empty() {
                if matches!(deceased_kind(&d.t1).as_str(), "m" | "f") && !from_rest {
                    self.pending_t1 = d.t1.clone();
                } else {
                    self.sticky_t1 = d.t1.clone();
                }
            }
            if !d.t2.is_empty() {
                self.sticky_t2 = d.t2.clone();
            }
            return;
        }
        if regexes::OBJECT_T1_WORDS.contains(&norm(&d.name).trim()) && d.t1.is_empty() && d.t2.is_empty() {
            self.pending_t1 = d.name.trim().to_string();
            return;
        }
        let mut sfx = String::new();
        if !d.marhoum.is_empty() && !d.name.is_empty() {
            sfx = format!(" - {}", rahim_suffix(&d.marhoum, &d.name));
        }
        let ws: Vec<String> = norm(&d.name).split_whitespace().map(|t| t.to_string()).collect();
        let rel_only = !ws.is_empty()
            && ws.iter().all(|w| {
                let x = if w.starts_with('و') && w.chars().count() > 3 {
                    cut_from(w,1)
                } else {
                    w.as_str()
                };
                in_list(regexes::RELATION_WORDS, x)
            });
        if self.donors.is_empty() && rel_only && (!d.t1.is_empty() || !d.t2.is_empty()) {
            if !d.t1.is_empty() {
                self.sticky_t1 = d.t1.clone();
            }
            if !d.t2.is_empty() {
                self.sticky_t2 = d.t2.clone();
            }
            self.pending_rel = d.name.clone();
            return;
        }
        let t1n = norm(&d.t1);
        if !self.donors.is_empty()
            && (t1n.starts_with("المغفور") || t1n.starts_with("المرحوم"))
            && !ws.is_empty()
            && ws.iter().all(|w| {
                in_list(regexes::REL_PEOPLE, w)
                    || in_list(regexes::RELATION_WORDS, w)
                    || (w.starts_with('و') && in_list(regexes::REL_PEOPLE, cut_from(w,1)))
            })
        {
            let nm = join_ws(&format!("{} {}", d.t1, d.name));
            self.donors.push(Donor {
                name: nm.clone(),
                sook: d.sook.clone(),
                ..Default::default()
            });
            self.flags.push(format!(
                "السطر \"{}\" اتحط كمتبرع لوحده (مينفعش لقب أول لإنه بيعم على كل المتبرعين) - المتبرعين اللي بعده ممكن يكونوا هم المتوفين - راجعه",
                nm
            ));
            return;
        }
        // سطر كله علاقات من غير اسم: بيتضم للي قبله
        if !self.donors.is_empty()
            && d.t1.is_empty()
            && d.t2.is_empty()
            && ws.iter().all(|w| {
                let x = if w.starts_with('و') && w.chars().count() > 3 {
                    cut_from(w,1)
                } else {
                    w.as_str()
                };
                in_list(regexes::RELATION_WORDS, x)
            })
        {
            if let Some(last) = self.donors.last_mut() {
                last.name = format!("{} {}{}", last.name, d.name, sfx);
            }
            return;
        }
        // اسم الطفل على سطرين
        if self.child_state == 2 {
            let last_ok = self.child_last.is_some()
                && self.child_last == self.donors.len().checked_sub(1)
                && d.name.split_whitespace().count() <= 2
                && d.t1.is_empty()
                && d.t2.is_empty();
            if last_ok {
                if let Some(last) = self.donors.last_mut() {
                    last.name = format!("{} {}", last.name, d.name);
                }
                self.child_reset();
                return;
            }
            self.child_reset();
        }
        if d.t1.is_empty() && !self.pending_t1.is_empty() {
            d.t1 = std::mem::take(&mut self.pending_t1);
        }
        let mut from_sticky = false;
        if d.t1.is_empty() && !self.sticky_t1.is_empty() {
            d.t1 = self.sticky_t1.clone();
            from_sticky = true;
            if norm(&self.sticky_t1).starts_with('و') {
                self.sticky_t1.clear();
            }
        }
        if d.t2.is_empty() && !self.sticky_t2.is_empty() {
            d.t2 = self.sticky_t2.clone();
            if norm(&self.sticky_t2).starts_with('و') {
                self.sticky_t2.clear();
            }
        }
        if self.child_state == 1 && !self.child_t2.is_empty() && d.t2.is_empty() && d.t1.is_empty() {
            d.t2 = self.child_t2.clone();
        }
        if !self.pending_rahim.is_empty() && !d.name.is_empty() && sfx.is_empty() {
            let r = std::mem::take(&mut self.pending_rahim);
            sfx = format!(" - {}", rahim_suffix(&r, &d.name));
        }
        let rel_sfx = if !self.pending_rel.is_empty() && !d.name.is_empty() {
            format!(" {}", std::mem::take(&mut self.pending_rel))
        } else {
            String::new()
        };
        if self.state.int_seen && !self.state.in_notes_flag {
            self.flags
                .push(format!("المتبرع \"{}\" جه بعد سطر النية - راجعه", d.name));
        }
        let hint = {
            let g = gender_hint(&d.t1, &d.t2);
            if g.is_empty() && self.child_state == 1 {
                self.child_hint.clone()
            } else {
                g
            }
        };
        let mut donor = Donor {
            title1: d.t1.clone(),
            title2: d.t2.clone(),
            name: format!("{}{}{}", d.name, rel_sfx, sfx),
            hint,
            sook: d.sook.clone(),
            ..Default::default()
        };
        if from_sticky {
            donor.st = "1".to_string();
        }
        if !d.rt.is_empty() {
            donor.rahma_title = d.rt.clone();
        }
        self.donors.push(donor);
        if self.child_state == 1 {
            self.child_state = 2;
            self.child_last = self.donors.len().checked_sub(1);
        }
        if !d.rahma.is_empty() {
            let zawja = is_match(&zawja_re().unwrap(), &d.name) && norm(&d.rahma).contains("رحمها");
            let idx = self.donors.len() - 1;
            if zawja && self.donors[idx].title1.is_empty() {
                self.donors[idx].title1 = "المغفور لهما".to_string();
                self.donors[idx].rahma_title = d.rahma.clone();
            } else {
                let r = d.rahma.trim_matches(|c| " ()-".contains(c)).to_string();
                self.donors[idx].name = format!("{} - {}", self.donors[idx].name, r);
            }
        }
        let _ = ctx_t1;
    }
}
