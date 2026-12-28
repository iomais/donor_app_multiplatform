//! سياق تحليل سجل واحد: الحالة، الملاحظات، النوايا، والمتبرعين.

use std::collections::{HashMap, HashSet};

use fancy_regex::Regex;

use super::intent::is_location_line;
use super::notes::is_detail_line;
use super::record::{Corrections, Donor};
use super::regexes;
use super::text::norm;

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

/// حالة القراءة داخل السجل.
#[derive(Clone, Debug, Default)]
pub struct ParseState {
    pub in_int: bool,
    pub in_notes: bool,
    pub in_notes_flag: bool,
    pub blank_seen: bool,
    pub await_date: bool,
    pub from_pending: bool,
    pub int_pos: Option<usize>,
    pub int_seen: bool,
    pub open: bool,
}

/// كل اللي بيتغير جوه سجل واحد.
#[derive(Default)]
pub struct RecordCtx {
    pub flags: Vec<String>,
    pub notes: Vec<String>,
    pub donors: Vec<Donor>,
    pub corrections: Corrections,
    pub int_groups: Vec<String>,
    pub int_owner: HashMap<usize, usize>,
    pub name_tails: Vec<String>,
    pub name_tails_heads: HashMap<String, String>,
    pub rest_keys: Vec<String>,
    pub thanks_int: Vec<String>,
    /// نية صريحة اتكتبت بلام التعليل («لشفاء» / «للستر والتيسير والرزق الحلال»):
    /// بتفضل زي ما هي، من غير تقسيم ولا حد أقصى نيتين.
    pub pinned_intention: Option<String>,
    pub sticky_t1: String,
    pub sticky_t2: String,
    pub pending_t1: String,
    pub pending_rel: String,
    pub pending_rahim: String,
    /// ذاكرة الأسماء (الملف المولّد + اللي اتعلمناه): القوايم بس، للتحليل.
    pub mem_females: Vec<String>,
    pub mem_males: Vec<String>,
    pub mem_notes: HashSet<String>,
    pub mem_ignored: HashSet<String>,
    pub child_state: u8,
    pub child_last: Option<usize>,
    pub child_hint: String,
    pub child_t2: String,
    pub state: ParseState,
}

impl RecordCtx {
    /// إضافة ملاحظة بنفس قواعد البرنامج الأصلي.
    pub fn note_add(&mut self, s: &str) {
        let mut s = s.trim().trim_matches('-').trim().to_string();
        if self.state.from_pending
            && !s.is_empty()
            && (is_location_line(&s) || is_detail_line(&s, true))
        {
            s = format!("من {}", s);
            self.state.from_pending = false;
        }
        if let Some(rx) = regexes::cached(r"\s+عن\s*$") {
            s = rx.replace(&s, "").into_owned();
        }
        for (a, b) in [("الدعاء لسه", "الدعاء له")] {
            if s.contains(a) {
                self.corrections.log_fix("الملاحظات", a, b);
                s = s.replace(a, b);
            }
        }
        if is_match(regexes::system_re(), &s) {
            return;
        }
        if !s.is_empty() && !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }

    /// إضافة مجموعة نص للنية.
    pub fn int_new(&mut self, s: &str) {
        let t = s.trim().to_string();
        if t.is_empty() {
            return;
        }
        if self.int_groups.iter().any(|g| norm(g) == norm(&t)) {
            return;
        }
        self.int_groups.push(t);
    }

    /// إضافة مجموعة نص للنية وترجيع فهرستها (None لو مكررة).
    pub fn int_new_idx(&mut self, s: &str) -> Option<usize> {
        let t = s.trim().to_string();
        if t.is_empty() {
            return None;
        }
        if let Some(i) = self.int_groups.iter().position(|g| norm(g) == norm(&t)) {
            return Some(i);
        }
        self.int_groups.push(t);
        Some(self.int_groups.len() - 1)
    }

    /// تكملة نص النية الحالية.
    pub fn int_cont(&mut self, s: &str) {
        let t = s.trim().to_string();
        if t.is_empty() {
            return;
        }
        match self.int_groups.last_mut() {
            Some(last) => {
                last.push(' ');
                last.push_str(&t);
            }
            None => self.int_groups.push(t),
        }
    }
}
