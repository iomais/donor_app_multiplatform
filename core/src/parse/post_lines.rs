//! تصنيف السطور اللي بعد سطر البداية (نقل `_parse_record_post_lines`).

use fancy_regex::Regex;

use super::ctx::RecordCtx;
use super::donor_lines::split_dua_tail;
use super::intent::{is_intention_line, starts_dua, thanks_intention};
use super::notes::is_detail_line as is_detail;
use super::notes::{is_paren_note, looks_like_prose_line, looks_like_sentence};
use super::regexes;
use super::text::norm;

/// أول `n` حرف من النص (زي شرائح بايثون بالحروف).
fn cut(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((b, _)) => &s[..b],
        None => s,
    }
}

/// النص من الحرف رقم `n` (زي شرائح بايثون بالحروف).
fn cut_from(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((b, _)) => &s[b..],
        None => "",
    }
}

/// تحويل موضع بالبايت (من fancy_regex) لعدد حروف، عشان نشرح زي بايثون.
fn ci(s: &str, byte: usize) -> usize {
    let mut b = byte.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    s[..b].chars().count()
}

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

fn re(pattern: &str) -> Option<Regex> {
    regexes::cached(pattern).cloned()
}

fn has_letter(s: &str) -> bool {
    is_match(regexes::has_letter(), s)
}

fn is_note_line(nl: &str) -> bool {
    regexes::NOTE_PATTERNS.iter().any(|p| nl.contains(p))
}

fn is_dua_text(s: &str) -> bool {
    super::intent::is_dua_text(s)
}

pub fn late_int_nouns() -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for ph in regexes::INTENT_LINE_PHRASES {
        for w in ph.split_whitespace() {
            if !words.iter().any(|x| x == w) {
                words.push(w.to_string());
            }
        }
    }
    for (k, _) in regexes::_INT_MASDAR {
        let with_al = format!("ال{}", k);
        if !words.iter().any(|x| x == &with_al) {
            words.push(with_al);
        }
    }
    words
}

fn has_digit(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit() || ('\u{0660}'..='\u{0669}').contains(&c))
}

/// تصنيف الأسطر اللي بعد سطر البداية.
pub fn parse_record_post_lines(
    post_lines: &[String],
    ctx: &mut RecordCtx,
    add_donor: &mut dyn FnMut(&mut RecordCtx, &str),
) {
    ctx.state.in_notes = false;
    ctx.state.blank_seen = false;
    let nouns = late_int_nouns();

    for idx in 0..post_lines.len() {
        let mut s = post_lines[idx].trim().to_string();
        if s.is_empty() {
            continue;
        }
        // تاريخ تحت "تاريخ الوفاة"
        if ctx.state.await_date
            && !has_letter(&s)
            && re(r"[\d\u0660-\u0669/\-. ]+").map(|rx| is_match(&rx, &s)).unwrap_or(false)
            && has_digit(&s)
        {
            ctx.note_add(&s);
            ctx.state.await_date = false;
            continue;
        }
        if !ctx.donors.is_empty()
            && is_match(regexes::date_only_re(), &s)
            && !is_match(regexes::system_re(), &s)
        {
            ctx.note_add(&s);
            continue;
        }
        if !has_letter(&s) || is_match(regexes::system_re(), &s) {
            if ctx.state.in_int && !has_letter(&s) {
                ctx.state.blank_seen = true;
            }
            continue;
        }
        let mut nl = norm(&s);
        if is_match(regexes::urgent_re(), &nl) || is_match(regexes::org_re(), &nl) {
            continue;
        }
        if nl.contains("ورقتين") {
            ctx.flags
                .push("فيه ملاحظة \"ورقتين منفصلين\" - راجعها".to_string());
            continue;
        }
        // سطر «لتفريج الكرب» بعد اسم المتبرع = النية، مش اسم متبرع تاني ومش ملاحظة
        if !ctx.state.in_int && !ctx.donors.is_empty() && nl.trim_start().starts_with('ل') {
            if let Some(it) = super::intent_extra::intention_only_note(&nl) {
                ctx.int_new_r(&it);
                continue;
            }
        }
        let pointer = is_match(regexes::pointer_start(), &s)
            && (s.chars().take(6).collect::<String>().contains('\u{1F448}')
                || s.chars().take(6).collect::<String>().contains('\u{1F449}'));
        if ctx.state.in_notes && !pointer {
            let toks: Vec<String> = nl
                .split_whitespace()
                .map(|t| t.trim_matches(|c| ".,،:;".contains(c)).to_string())
                .filter(|t| !t.is_empty())
                .collect();
            let looks_donor = !toks.is_empty()
                && regexes::KNOWN_TITLE_TOKENS.contains(&toks[0].as_str())
                && toks.len() <= 5
                && !is_dua_text(&s)
                && !starts_dua(&s)
                && !is_note_line(&nl)
                && !is_detail(&s, !ctx.donors.is_empty())
                && !is_match(regexes::int_re(), &nl);
            if looks_donor {
                ctx.state.in_notes = false;
            } else {
                ctx.note_add(&s);
                continue;
            }
        }
        if ctx.state.in_notes && pointer {
            ctx.state.in_notes = false;
        }
        if nl.starts_with("اهداء") {
            ctx.note_add(&s);
            continue;
        }
        // "صدقة بالشفاء ..." = ملاحظة
        if !ctx.state.in_int && !pointer {
            let tk: Vec<String> = nl.split_whitespace().map(|t| t.to_string()).collect();
            if tk.len() >= 2 {
                let first = tk[0].trim_matches(|c| ".,،:;".contains(c)).to_string();
                if is_match(regexes::purpose_start_re(), &first)
                    && tk[1].starts_with("بال")
                {
                    let with_al = format!("ال{}", cut_from(&tk[1], 3));
                    if nouns.contains(&with_al) {
                        ctx.note_add(&s);
                        continue;
                    }
                }
            }
        }
        // "(رحمه الله)" لوحدها = بداية ملاحظات
        if !ctx.state.in_int && !pointer {
            if let Some(rx) = re(r"^\(?\s*(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله(?:\s+علي(?:ه|ها|هم|هما))?(?:\s+و?عن)?\s*\)?[\s.]*$") {
                if is_match(&rx, &nl) {
                    ctx.state.in_notes = true;
                    ctx.state.in_notes_flag = true;
                    ctx.note_add(&s);
                    continue;
                }
            }
            if let Some(rx) = re(r"^(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله(?:\s+(?:علي(?:ه|ها|هم|هما)|رحمه|واسعه|وعن))*\s*[.]*(?:\s|$)") {
                if is_match(&rx, &nl) {
                    if let Some(neg) = re(r"(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله\s+(?!علي|رحمه|واسعه|وعن)\S") {
                        if !is_match(&neg, &nl) {
                            ctx.state.in_notes = true;
                            ctx.state.in_notes_flag = true;
                            ctx.note_add(&s);
                            continue;
                        }
                    }
                }
            }
        }
        if !ctx.state.in_int && !pointer {
            if starts_dua(&s) {
                let th = thanks_intention(&s);
                if !th.is_empty() {
                    ctx.thanks_int.push(th);
                }
                if ctx.donors.len() == 1 && !looks_like_prose_line(&s) {
                    ctx.name_tails.push(s.trim().to_string());
                    if let Some(last) = ctx.donors.last() {
                        let nm = last.name.clone();
                        ctx.name_tails_heads.insert(s.trim().to_string(), nm);
                    }
                }
                ctx.state.in_notes = true;
                ctx.note_add(&s);
                continue;
            }
            // نية + شيء مملوك = مش متبرع
            if !ctx.donors.is_empty() {
                if let Some((what, owned)) = super::intent::object_intention_line(&s) {
                    ctx.int_new(&what);
                    ctx.note_add(&s);
                    ctx.flags.push(format!(
                        "السطر \"{}\" اتفهم كنية \"{}\" عن {} مش اسم متبرع - راجعه",
                        s.split_whitespace().collect::<Vec<_>>().join(" "),
                        what,
                        owned
                    ));
                    continue;
                }
                if is_intention_line(&s) {
                    ctx.int_new(&s);
                    ctx.state.in_notes = true;
                    ctx.note_add(&s);
                    continue;
                }
            }
        }
        if !ctx.state.in_int && !pointer {
            if let Some(rx) = re(r"^\s*(?:ملحوظ[هة]|ملاحظ[هة])\s*[:：\-–.]?\s*") {
                if let Ok(Some(m)) = rx.find(&s) {
                    if ci(&s, m.end()) < s.chars().count() {
                        let rest = cut_from(&s, ci(&s, m.end())).trim().to_string();
                        let rt: Vec<String> = norm(&rest)
                            .split_whitespace()
                            .map(|t| t.trim_matches(|c| ".,،:;".contains(c)).to_string())
                            .filter(|t| !t.is_empty())
                            .collect();
                        if !rt.is_empty()
                            && regexes::KNOWN_TITLE_TOKENS.contains(&rt[0].as_str())
                            && !is_dua_text(&rest)
                        {
                            s = rest;
                            nl = norm(&s);
                        } else {
                            ctx.note_add(&s);
                            continue;
                        }
                    } else {
                        ctx.note_add(&s);
                        continue;
                    }
                }
            }
        }
        if !ctx.state.in_int
            && !pointer
            && !is_match(regexes::int_re(), &nl)
            && (is_paren_note(&s)
                || (!ctx.donors.is_empty() && looks_like_sentence(&s))
                || is_detail(&s, !ctx.donors.is_empty()))
        {
            ctx.note_add(&s);
            let first = nl.split_whitespace().next().unwrap_or("").to_string();
            if !first.is_empty() && regexes::DETAIL_FIRST_WORDS.contains(&first.as_str()) && !has_digit(&s) {
                ctx.state.await_date = true;
            }
            continue;
        }
        // سطر يبدأ بـ«و» + حرف/فعل («وأن يكفيهم الله…») = دعاء كامل، مش اسم ولا تكملة نية
        {
            let first_w = nl.split_whitespace().next().unwrap_or("");
            const WAW_STARTS: [&str; 10] = [
                "وان", "واذا", "وادعو", "وادعوا", "وندعو", "وندعوا", "ونسال", "ونسأل", "ويقول",
                "وتقول",
            ];
            if WAW_STARTS.contains(&first_w) {
                ctx.note_add(&s);
                continue;
            }
        }

        // اسم + دعاء في نفس السطر
        if !ctx.state.in_int && !is_match(regexes::int_re(), &nl) {
            let (head, tail) = split_dua_tail(&s);
            if !tail.is_empty() && has_letter(&head) && !is_dua_text(&head) && !is_note_line(&norm(&head)) {
                ctx.name_tails.push(tail.trim().to_string());
                ctx.name_tails_heads
                    .insert(tail.trim().to_string(), head.trim().to_string());
                ctx.note_add(&tail);
                s = head;
                nl = norm(&s);
            }
        }
        if is_note_line(&nl) && !(ctx.state.in_int && is_match(regexes::an_token(), &nl)) {
            ctx.state.in_notes = true;
            ctx.state.in_notes_flag = true;
            ctx.note_add(&s);
            continue;
        }

        if ctx.state.in_int {
            // سطر بيبدأ بشرطة «/» = اسم متبرع، مش تكملة نية
            if s.trim_start().starts_with('/') && !ctx.int_groups.is_empty() {
                ctx.state.in_int = false;
                add_donor(ctx, &s);
                continue;
            }
            if pointer {
                ctx.state.in_int = false;
                continue;
            }
            let toks: Vec<(usize, usize)> = regexes::an_token()
                .find_iter(&nl)
                .flatten()
                .map(|m| (m.start(), m.end()))
                .collect();
            if let Some(&(ts, te)) = toks.last() {
                ctx.int_cont(cut(&s, ci(&nl, ts)));
                ctx.state.in_int = false;
                if !cut_from(&s, ci(&nl, te)).trim().is_empty() {
                    add_donor(ctx, cut_from(&s, ci(&nl, te)).trim());
                }
                continue;
            }
            let first_word = norm(&s)
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            let later_has_an = post_lines[idx + 1..]
                .iter()
                .any(|x| is_match(regexes::an_token(), &norm(x)));
            if ctx.int_groups.is_empty()
                && !first_word.is_empty()
                && !regexes::INTENT_START_WORDS.contains(&first_word.as_str())
                && !later_has_an
            {
                ctx.state.in_int = false;
                add_donor(ctx, &s);
                continue;
            }
            if ctx.state.blank_seen && !ctx.int_groups.is_empty() && !later_has_an {
                ctx.state.in_int = false;
                ctx.state.blank_seen = false;
                add_donor(ctx, &s);
                continue;
            }
            ctx.state.blank_seen = false;
            ctx.int_cont(&s);
            continue;
        }

        if let Some(mi) = regexes::int_re().find(&nl).ok().flatten() {
            let head_txt = cut(&s, ci(&nl, mi.start())).to_string();
            let name_before = re(r"[\u0621-\u064A]{2,}")
                .map(|rx| is_match(&rx, &head_txt))
                .unwrap_or(false);
            let n_before = ctx.donors.len();
            if !ctx.donors.is_empty() && !name_before {
                let only_waw = re(r"^[\s\-\u2013\u2014]*و[\s\-\u2013\u2014]*$")
                    .map(|rx| is_match(&rx, &head_txt))
                    .unwrap_or(false);
                if only_waw {
                    let seg = cut_from(&s, ci(&nl, mi.end())).to_string();
                    let seg_nl = cut_from(&nl, ci(&nl, mi.end())).to_string();
                    let seg_toks: Vec<(usize, usize)> = regexes::an_token()
                        .find_iter(&seg_nl)
                        .flatten()
                        .map(|m| (m.start(), m.end()))
                        .collect();
                    if let Some(&(ts, te)) = seg_toks.last() {
                        let before = cut(&seg, ci(&seg_nl, ts));
                        let after = cut_from(&seg, ci(&seg_nl, te));
                        if has_letter(before) && has_letter(after) {
                            let gi = ctx.int_new_idx(before);
                            add_donor(ctx, after);
                            if ctx.donors.len() == n_before + 1 {
                                if let Some(gi) = gi {
                                    let di = ctx.donors.len() - 1;
                                    ctx.int_owner.insert(gi, di);
                                }
                                if n_before == 1 {
                                    let keys: Vec<usize> = (0..ctx.int_groups.len()).collect();
                                    for g in keys {
                                        ctx.int_owner.entry(g).or_insert(0);
                                    }
                                }
                            }
                            continue;
                        }
                    }
                } else if !ctx.int_groups.is_empty() {
                    ctx.note_add(&s);
                    continue;
                }
            }
            if name_before {
                // «اسم ( بنية الشفاء)»: النية بتاعة المتبرع ده بس، بتتحط في آخر سطره.
                let pbidn = re(r"\(\s*(بني[هتة][^)]*)\)\s*$")
                    .and_then(|rx| rx.captures(s.trim()).ok().flatten());
                if let Some(caps) = pbidn {
                    let nm = re(r"\(\s*$")
                        .map(|rx| rx.replace(&head_txt, "").trim().to_string())
                        .unwrap_or_else(|| head_txt.trim().to_string());
                    if !nm.is_empty() {
                        add_donor(ctx, &nm);
                    }
                    if ctx.donors.len() == n_before + 1 {
                        let btxt = caps
                            .get(1)
                            .map(|m| m.as_str().split_whitespace().collect::<Vec<_>>().join(" "))
                            .unwrap_or_default();
                        if let Some(last) = ctx.donors.last_mut() {
                            last.paren_int = btxt;
                        }
                    }
                    continue;
                }
            }
            if name_before {
                add_donor(ctx, &head_txt);
            }
            let seg = cut_from(&s, ci(&nl, mi.end())).to_string();
            let seg_nl = cut_from(&nl, ci(&nl, mi.end())).to_string();
            if name_before && !is_match(regexes::an_token(), &seg_nl) {
                let gi = ctx.int_new_idx(&seg);
                if let Some(gi) = gi {
                    if ctx.donors.len() == n_before + 1 {
                        let di = ctx.donors.len() - 1;
                        ctx.int_owner.insert(gi, di);
                    }
                }
                continue;
            }
            if ctx.donors.is_empty() {
                let toks: Vec<(usize, usize)> = regexes::an_token()
                    .find_iter(&seg_nl)
                    .flatten()
                    .map(|m| (m.start(), m.end()))
                    .collect();
                if let Some(&(ts, te)) = toks.last() {
                    ctx.int_new(cut(&seg, ci(&seg_nl, ts)));
                    if !cut_from(&seg, ci(&seg_nl, te)).trim().is_empty() {
                        add_donor(ctx, cut_from(&seg, ci(&seg_nl, te)).trim());
                    }
                } else {
                    ctx.int_new(&seg);
                    ctx.state.in_int = true;
                }
            } else {
                let gi = ctx.int_new_idx(&seg);
                ctx.state.int_seen = true;
                ctx.state.int_pos = Some(ctx.notes.len());
                let bad = seg.contains('/')
                    && match gi {
                        None => true,
                        Some(i) => ctx.int_groups.get(i).map(|g| g.contains('/')).unwrap_or(false),
                    };
                if bad {
                    ctx.flags
                        .push("النية جت بعد الأسماء وفيها \"/\" - راجعها".to_string());
                }
            }
            continue;
        }

        let digits = s
            .chars()
            .filter(|c| c.is_ascii_digit() || ('\u{0660}'..='\u{0669}').contains(c))
            .count();
        if digits >= 9 {
            if is_match(regexes::system_re(), &s) {
                continue;
            }
            ctx.note_add(&s);
            continue;
        }
        let ft: Vec<String> = nl
            .split_whitespace()
            .map(|t| t.trim_matches(|c| ".,،:;".contains(c)).to_string())
            .filter(|t| !t.is_empty())
            .collect();
        if !ft.is_empty() && regexes::PAYMENT_FIRST_WORDS.contains(&ft[0].as_str()) {
            ctx.note_add(&s);
            continue;
        }
        add_donor(ctx, &s);
    }
}
