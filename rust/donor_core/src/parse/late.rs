//! استخراج الغرض/النية اللي اتأخروا في الملاحظات (نقل `pull_late_purpose_intention`).

use fancy_regex::Regex;

use super::post_lines::late_int_nouns;
use super::regexes;
use super::text::norm;

fn re(pattern: &str) -> Option<Regex> {
    regexes::cached(pattern).cloned()
}

fn trim_punct(s: &str) -> &str {
    s.trim_matches(|c| ".,،:;".contains(c))
}

/// يرجّع الغرض اللي لقاه (أو فاضي).
pub fn pull_late_purpose_intention(
    notes: &mut Vec<String>,
    int_groups: &mut Vec<String>,
    purpose_missing: bool,
) -> String {
    let mut purpose = String::new();
    if purpose_missing {
        for i in 0..notes.len() {
            let nt = notes[i].clone();
            let mut it = nt.split_whitespace();
            let first = match it.next() {
                Some(f) => f.to_string(),
                None => continue,
            };
            let rest = it.collect::<Vec<_>>().join(" ");
            let n0 = trim_punct(&norm(&first)).to_string();
            let mut canon = String::new();
            if let Ok(Some(c)) = regexes::purpose_start_re().captures(&n0) {
                let full = c.get(0).map(|m| m.as_str().to_string()).unwrap_or_default();
                if full == n0 {
                    if let Some(g) = c.get(1) {
                        canon = regexes::PURPOSE_CANON
                            .iter()
                            .find(|(k, _)| *k == g.as_str())
                            .map(|(_, v)| v.to_string())
                            .unwrap_or_default();
                    }
                }
            }
            if canon.is_empty() {
                continue;
            }
            purpose = canon;
            if rest.is_empty() {
                notes.remove(i);
            } else {
                notes[i] = rest;
            }
            break;
        }
    }
    if int_groups.is_empty() {
        let nouns = late_int_nouns();
        for i in 0..notes.len() {
            let nt = notes[i].trim().to_string();
            let first = nt.split_whitespace().next().unwrap_or("").to_string();
            let w0 = trim_punct(&norm(&first)).to_string();
            if !w0.starts_with("بال") {
                continue;
            }
            let with_al = format!("ال{}", w0.chars().skip(3).collect::<String>());
            if !nouns.contains(&with_al) {
                continue;
            }
            let body = if nt.starts_with('ب') {
                nt.chars().skip(1).collect::<String>()
            } else {
                nt.clone()
            };
            let nb = norm(&body);
            let (int_text, tail) = match re(r"(?<![ء-ي])عن(?:ه|ها|هم|هما)?(?![ء-ي])")
                .and_then(|rx| rx.find(&nb).ok().flatten())
            {
                Some(m) => {
                    let ci_s = nb[..m.start()].chars().count();
                    (
                        body.chars().take(ci_s).collect::<String>(),
                        body.chars().skip(ci_s).collect::<String>(),
                    )
                }
                None => (body.clone(), String::new()),
            };
            let int_text = int_text.trim_matches(|c| " .,،:;-".contains(c)).to_string();
            if int_text.is_empty() {
                continue;
            }
            int_groups.push(int_text);
            let tail = tail.trim().to_string();
            if tail.is_empty() {
                notes.remove(i);
            } else {
                notes[i] = tail;
            }
            break;
        }
    }
    purpose
}
