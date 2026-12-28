//! إعدادات المحلل: وكلاء تبويب "قوائم" وأرقامهم وقواعد الأرقام المدمجة.
//! الإعدادات بتوصل كبيانات عادية (من غير أي اعتماد على الواجهة أو المنصة).

use std::collections::HashMap;

use fancy_regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::block::is_coop_text;
use super::intent::{resolve_pre, tidy_side};
use super::intent::is_location_line;
use super::regexes;
use super::text::{cmp_text, norm, norm_ar};

/// وكيل من تبويب قوائم.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Agent {
    pub name: String,
    #[serde(default)]
    pub phones: Vec<String>,
    #[serde(default)]
    pub coop: String,
}

/// قاعدة رقم -> (الفئة، التعاون).
#[derive(Clone, Debug)]
pub struct PhoneRule {
    pub phone: String,
    pub category: String,
    pub coop: String,
}

/// إعدادات المحلل.
#[derive(Clone, Debug)]
pub struct ParseSettings {
    pub agents: Vec<Agent>,
    pub default_category: String,
    pub phone_rules: Vec<PhoneRule>,
    /// وكيل الباتش المختار من الواجهة: بيتحط ترويسة لكل سجل مالهوش ترويسة.
    pub batch_agent: String,
    /// «بالتعاون مع» بتاع الباتش.
    pub batch_coop: String,
    /// المستخدم حدّد «بالتعاون مع» بنفسه؟ (حتى لو فاضي = بدون تعاون).
    /// مش محدد = افتراضي الوكيل من القوائم.
    pub batch_coop_set: bool,
}

impl Default for ParseSettings {
    fn default() -> Self {
        ParseSettings {
            agents: Vec::new(),
            default_category: "ذبائح امه واحده".to_string(),
            phone_rules: vec![PhoneRule {
                phone: "01096795555".to_string(),
                category: "ذبائح ش/ايهاب".to_string(),
                coop: "جروب \"قوافل الخير\"".to_string(),
            }],
            batch_agent: String::new(),
            batch_coop: String::new(),
            batch_coop_set: false,
        }
    }
}

impl ParseSettings {
    /// بيبني الإعدادات من محتوى lists.json (تبويب قوائم) اللي الواجهة بتبعته.
    /// مفيش إعدادات = الافتراضي (نفس سلوك الكور قبل كده).
    pub fn from_options(options: &Value) -> ParseSettings {
        let mut settings = ParseSettings::default();
        settings.batch_agent = options
            .get("batch_agent")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        // موجود في الخيارات = المستخدم اختاره بنفسه (حتى لو سلسلة فاضية).
        settings.batch_coop_set = options
            .get("batch_coop")
            .map(|v| !v.is_null())
            .unwrap_or(false);
        settings.batch_coop = options
            .get("batch_coop")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let Some(map) = options.get("agent_settings").and_then(|v| v.as_object()) else {
            return settings;
        };
        for (name, body) in map {
            let name = name.trim();
            if name.is_empty() {
                continue;
            }
            let phones: Vec<String> = body
                .get("phones")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|p| p.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let coop = body
                .get("default_coop")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            settings.agents.push(Agent {
                name: name.to_string(),
                phones,
                coop,
            });
        }
        settings
    }
}

const PHONE_DIGITS: &str = "٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹";
const ASCII_DIGITS: &str = "01234567890123456789";

/// توحيد الرقم للمقارنة.
pub fn phone_key(value: &str) -> String {
    let mapped: String = value
        .chars()
        .map(|c| match PHONE_DIGITS.chars().position(|d| d == c) {
            Some(i) => ASCII_DIGITS.chars().nth(i).unwrap_or(c),
            None => c,
        })
        .collect();
    let mut d: String = mapped.chars().filter(|c| c.is_ascii_digit()).collect();
    if d.starts_with("00") {
        d = d[2..].to_string();
    }
    if d.starts_with("20") && d.chars().count() > 10 {
        d = d[2..].to_string();
    }
    let d = d.trim_start_matches('0').to_string();
    let chars: Vec<char> = d.chars().collect();
    if chars.len() > 10 {
        chars[chars.len() - 10..].iter().collect()
    } else {
        d
    }
}

fn agent_phone_re() -> &'static Regex {
    static CELL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    CELL.get_or_init(|| regexes::cached(r"\+?[\d\u0660-\u0669\u06F0-\u06F9][\d\u0660-\u0669\u06F0-\u06F9\s\-.()]{5,20}").unwrap().clone())
}

/// أرقام التليفون الموجودة في السطور دي (بعد التوحيد).
pub fn preamble_phone_keys(lines: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        for m in agent_phone_re().find_iter(line).flatten() {
            let k = phone_key(m.as_str());
            if k.chars().count() >= 9 && !out.contains(&k) {
                out.push(k);
            }
        }
    }
    out
}

impl ParseSettings {
    /// التعاون الافتراضي لوكيل من القوائم (فاضي لو مالوش).
    pub fn agent_coop(&self, name: &str) -> String {
        let n = norm_ar(name);
        for a in &self.agents {
            if norm_ar(&a.name) == n {
                return a.coop.clone();
            }
        }
        String::new()
    }

    /// {توحيد الرقم: (اسم الوكيل، التعاون الافتراضي)}
    pub fn agent_phone_index(&self) -> HashMap<String, (String, String)> {
        let mut index: HashMap<String, (String, String)> = HashMap::new();
        for a in &self.agents {
            for ph in &a.phones {
                let pk = phone_key(ph);
                if pk.chars().count() >= 9 && !index.contains_key(&pk) {
                    index.insert(pk, (a.name.clone(), a.coop.clone()));
                }
            }
        }
        index
    }
}

/// توحيد نص التعاون: أسماء الخيارات المعروفة، والباقي مسافات نضيفة.
fn tidy_coop(coop: &str) -> String {
    if coop.trim().is_empty() {
        return String::new();
    }
    let nc = norm(coop);
    for pair in regexes::COOP_OPTIONS {
        if nc.contains(&norm(pair[0])) {
            return pair[1].to_string();
        }
    }
    coop.replace('_', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// نتيجة قراءة ترويسة السجل.
#[derive(Clone, Debug, Default)]
pub struct Header {
    pub category: String,
    pub coop: String,
    /// الترويسة جت من وكيل الباتش المختار.
    pub from_batch: bool,
    /// فيه ترويسة (وكيل/تعاون/مؤسسة) مكتوبة في نص الرسالة.
    pub from_text: bool,
    /// اسم الوكيل نفسه مكتوب في نص الرسالة (اسم فئة أو رقم وكيل/قاعدة أرقام).
    pub name_from_text: bool,
    /// «بالتعاون مع» مكتوبة في نص الرسالة.
    pub coop_from_text: bool,
}

/// نفس parse_record_header بس بالتفصيل: الواجهة محتاجة تعرف هل الوكيل جاي من
/// نص الرسالة ولا لأ، عشان «تعديل» مايضيّعش الوكيل اللي في السجل القديم.
pub fn parse_record_header_full(
    pre_lines: &[String],
    settings: &ParseSettings,
    notes: &mut Vec<String>,
) -> Header {
    let mut category = settings.default_category.clone();
    let (cat_text, mut coop, coop_used) = resolve_pre(pre_lines);
    // ترويسة من نص الرسالة نفسها؟ (تعاون / وكيل معروف / رقم وكيل / مؤسسة)
    let mut coop_from_text = !coop.trim().is_empty();
    let mut name_from_text = false;
    let mut from_text = coop_from_text;
    let pre_joined = cmp_text(&cat_text);
    let mut cats: Vec<&str> = regexes::CATEGORIES.to_vec();
    cats.sort_by_key(|c| std::cmp::Reverse(c.chars().count()));
    for cat in cats {
        if pre_joined.contains(&cmp_text(cat)) {
            category = cat.to_string();
            from_text = true;
            name_from_text = true;
            break;
        }
    }

    // رقم وكيل في أول سطور المقدمة = الفئة والتعاون بتاعته
    let non_empty: Vec<&String> = pre_lines.iter().filter(|l| !l.trim().is_empty()).collect();
    let start = non_empty.len().saturating_sub(3);
    let top_pre: Vec<String> = non_empty[start..].iter().map(|l| (*l).clone()).collect();
    if !top_pre.is_empty() {
        let index = settings.agent_phone_index();
        for pk in preamble_phone_keys(&top_pre) {
            if let Some((name, agent_coop)) = index.get(&pk) {
                category = name.clone();
                if !agent_coop.is_empty() {
                    coop = agent_coop.clone();
                    coop_from_text = true;
                }
                from_text = true;
                name_from_text = true;
                break;
            }
        }
    }

    let joined: String = pre_lines.join("\n");
    let digits: String = joined
        .chars()
        .filter(|c| !" -+()".contains(*c))
        .collect();
    for rule in &settings.phone_rules {
        let tail: String = rule.phone.chars().skip(1).collect();
        if digits.contains(&tail) {
            category = rule.category.clone();
            coop = rule.coop.clone();
            from_text = true;
            name_from_text = true;
            coop_from_text = true;
        }
    }

    // مؤسسة أو «بالتعاون مع» مكتوبة في المقدمة = ترويسة، حتى لو الاسم مش في القوايم
    if !from_text {
        for l in pre_lines.iter() {
            let nl = norm(l);
            if regexes::org_re().is_match(&nl).unwrap_or(false)
                || regexes::coop_re().is_match(&nl).unwrap_or(false)
            {
                from_text = true;
                coop_from_text = true;
                break;
            }
        }
    }

    coop = tidy_coop(&coop);
    // العلم معناه «النص أدّى تعاون فعلي» — مش مجرد إن المقدمة فيها حاجة
    coop_from_text = coop_from_text && !coop.trim().is_empty();

    for (li, l) in pre_lines.iter().enumerate() {
        if coop_used.contains(&li) {
            continue;
        }
        let nl = norm(l);
        if regexes::has_letter().is_match(l).unwrap_or(false)
            && !regexes::org_re().is_match(&nl).unwrap_or(false)
            && !regexes::coop_re().is_match(&nl).unwrap_or(false)
            && !regexes::urgent_re().is_match(&nl).unwrap_or(false)
            && is_location_line(l)
        {
            notes.push(l.replace('_', " ").split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }

    // السجل اللي مالهوش ترويسة: وكيل الباتش المختار بيتحط ترويسة كأنها مكتوبة
    // في الرسالة (الوكيل + «بالتعاون مع» الافتراضي بتاعه).
    let mut from_batch = false;
    if !from_text && !settings.batch_agent.trim().is_empty() {
        let agent = settings.batch_agent.trim().to_string();
        // اختيار يدوي (حتى الفاضي) بيغلب افتراضي الوكيل.
        let c = if settings.batch_coop_set {
            settings.batch_coop.trim().to_string()
        } else {
            settings.agent_coop(&agent)
        };
        category = agent;
        coop = tidy_coop(&c);
        from_batch = true;
    }

    // "ذبائح نور البخاري" و"مؤسسة نور البخاري" = وكيل واحد
    if norm_ar(&category).contains(&norm_ar("نور البخاري")) {
        category = "ذبائح نور البخاري".to_string();
    }
    let _ = (&is_coop_text, &tidy_side);
    Header {
        category,
        coop,
        from_batch,
        from_text,
        name_from_text,
        coop_from_text,
    }
}

/// الشكل القديم (فئة، تعاون، من الباتش، فيه ترويسة في النص).
pub fn parse_record_header(
    pre_lines: &[String],
    settings: &ParseSettings,
    notes: &mut Vec<String>,
) -> (String, String, bool, bool) {
    let h = parse_record_header_full(pre_lines, settings, notes);
    (h.category, h.coop, h.from_batch, h.from_text)
}
