//! سجل ومتبرع: بنية البيانات + مراجعة المتوفين والألقاب.

use fancy_regex::Regex;
use serde::{Deserialize, Serialize};

use super::donor_extra::{is_multi_person, rahim_suffix};
use super::regexes;
use super::text::{norm, norm_ar};

/// متبرع واحد في السجل.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Donor {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub title1: String,
    #[serde(default)]
    pub title2: String,
    #[serde(default)]
    pub gender: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub intention: String,
    #[serde(default)]
    pub sook: String,
    /// عبارة الترحم اللي كانت بعد الاسم في الأصل.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rahma_title: String,
    /// عنوان مشترك (المغفور له بإذن الله) اتقرأ فوق المتبرع.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub st: String,
    /// نية مكتوبة بين قوسين بعد الاسم («( بنية الشفاء)») — بتتحول لسطر صاحبها
    /// في السجل المختلط، أو لخانة النية فوق في السجل العادي. مش بتتحفظ.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub paren_int: String,
    /// مرافق المتبرع («و عائلته» / «وأسرته» / «وأهله» / «وال بيته») زي ما اتكتب،
    /// بيتعرض في سطر لوحده تحت الاسم.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub companion: String,
    /// المرافق كان على نفس سطر المتبرع في الرسالة (مش في سطر لوحده).
    #[serde(default, skip_serializing_if = "is_false")]
    pub companion_inline: bool,
    /// نوع المرافق لو المستخدم حدده بنفسه (فاضي = يتبع نوع المتبرع).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub companion_gender: String,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn rahma_sfx_re() -> &'static Regex {
    static CELL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    CELL.get_or_init(|| regexes::cached(r"\s+-\s+(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله\s*$").unwrap().clone())
}

fn desc_split_re() -> &'static Regex {
    static CELL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        regexes::cached(
            r"^(?P<d>(?:ال)?(?:مغفور|مرحوم)[ةه]?(?:\s+(?:لهم|لهما|لها|له))?)\s+(?P<x>(?:فقيده?|عريس|عروس|شريكه?)\s+\S+.*)$",
        )
        .unwrap()
        .clone()
    })
}

fn is_match(rx: &Regex, s: &str) -> bool {
    rx.is_match(s).unwrap_or(false)
}

/// نوع الترحم من اللقب الأول: m / f / pl (أو "" لو مش لقب متوفي).
pub fn deceased_kind(t1: &str) -> String {
    let n: Vec<String> = norm(t1).split_whitespace().map(|t| t.to_string()).collect();
    if n.is_empty() || !is_match(regexes::deceased_t1_re(), &n[0]) {
        return String::new();
    }
    if n.len() > 1 {
        for (w, k) in [("لهم", "pl"), ("لهما", "pl"), ("لها", "f"), ("له", "m")] {
            if n[1] == w {
                return k.to_string();
            }
        }
    }
    if n[0].ends_with('ه') {
        return "f".to_string();
    }
    "m".to_string()
}

fn is_dec_donor(d: &Donor) -> bool {
    !deceased_kind(&d.title1).is_empty() || is_match(rahma_sfx_re(), &norm(&d.name))
}

/// "المغفور لهم فقيدة الشباب": المتوفي في اللقب الأول والوصف في اللقب الثاني.
pub fn split_desc_titles(donors: &mut Vec<Donor>) {
    if donors.len() < 2 {
        return;
    }
    for d in donors.iter_mut() {
        let n = norm(&d.title1);
        let caps = match desc_split_re().captures(&n) {
            Ok(Some(c)) => c,
            _ => continue,
        };
        let dpart = caps.name("d").map(|m| m.as_str().to_string()).unwrap_or_default();
        let words: Vec<String> = d.title1.split_whitespace().map(|w| w.to_string()).collect();
        let k = dpart.split_whitespace().count();
        if k > words.len() {
            continue;
        }
        let mut desc = words[k..].join(" ");
        if let Some(rx) = regexes::cached(r"\bفقيده\b") {
            desc = rx.replace_all(&desc, "فقيدة").into_owned();
        }
        d.title1 = words[..k].join(" ");
        if d.title2.is_empty() {
            d.title2 = desc;
        } else {
            d.name = format!("{}/ {}", desc, d.name);
        }
    }
}

/// سياسة المتوفين في سجل فيه أكتر من متبرع.
pub fn apply_deceased_policy(donors: &mut Vec<Donor>, flags: &mut Vec<String>) {
    if donors.len() < 2 {
        return;
    }
    // "المغفور لها السيده" = لقب أول + لقب تاني
    for d in donors.iter_mut() {
        let n = norm(&d.title1);
        let caps = match regexes::dec_plus_t2_re().captures(&n) {
            Ok(Some(c)) => c,
            _ => continue,
        };
        if !d.title2.is_empty() {
            continue;
        }
        let t = caps.name("t").map(|m| m.as_str().to_string()).unwrap_or_default();
        let words: Vec<String> = d.title1.split_whitespace().map(|w| w.to_string()).collect();
        if words.len() < 2 {
            continue;
        }
        let last_word = words[words.len() - 1].clone();
        d.title1 = words[..words.len() - 1].join(" ");
        d.title2 = if t.starts_with("سيد") && (t.ends_with('ة') || t.ends_with('ه')) {
            "السيدة".to_string()
        } else {
            last_word
        };
    }
    let decs: Vec<usize> = donors
        .iter()
        .enumerate()
        .filter(|(_, d)| is_dec_donor(d))
        .map(|(i, _)| i)
        .collect();
    if decs.is_empty() {
        return;
    }
    if donors.iter().any(|d| deceased_kind(&d.title1) == "pl") {
        // لقب جماعي «المغفور لهم/لهما»: بيتشال من سطر كل متبرع ويتحول ترحم باسمه.
        // استثناء: لو كل المتبرعين متوفيين -> القاعدة القديمة زي ما هي (اللقب يفضل).
        if decs.len() == donors.len() {
            return;
        }
        let fem = norm("أنثى").trim().to_string();
        let male = norm("ذكر").trim().to_string();
        for d in donors.iter_mut() {
            if deceased_kind(&d.title1) != "pl" {
                continue;
            }
            let raw_g = if !d.hint.is_empty() { d.hint.clone() } else { d.gender.clone() };
            let g = norm(&raw_g).trim().to_string();
            let sfx = if g == fem { "رحمها الله" } else { "رحمه الله" };
            d.title1 = String::new();
            d.name = format!("{} - {}", d.name.trim(), sfx);
            let shown = d.name.clone();
            if g == fem || g == male {
                flags.push(format!(
                    "المتبرع \"{}\": اللقب الجماعي اتشال واتحط ترحم بعد الاسم حسب نوعه - راجعه",
                    shown
                ));
            } else {
                flags.push(format!(
                    "المتبرع \"{}\": اللقب الجماعي اتشال واتحط \"رحمه الله\" لأن نوعه مش معروف - حدد النوع قبل الاعتماد",
                    shown
                ));
            }
        }
        return;
    }
    if decs.len() == donors.len() {
        let all_st = donors.iter().all(|d| !d.st.is_empty());
        let same_t1 = {
            let first = norm(&donors[0].title1);
            donors.iter().all(|d| norm(&d.title1) == first)
        };
        if all_st && same_t1 {
            for (k, d) in donors.iter_mut().enumerate() {
                if k > 0 {
                    d.title1 = String::new();
                }
            }
            flags.push("اللقب الأول اتحط على أول متبرع بس (العنوان مفرد) - راجعه".to_string());
            return;
        }
        for (k, d) in donors.iter_mut().enumerate() {
            d.name = rahma_sfx_re().replace(&d.name, "").trim().to_string();
            d.title1 = if k == 0 { "المغفور لهم".to_string() } else { String::new() };
        }
        flags.push(
            "كل المتبرعين متوفيين - اتحط \"المغفور لهم\" على أول متبرع بس - راجعه".to_string(),
        );
        return;
    }
    for i in decs {
        let kind = deceased_kind(&donors[i].title1);
        if kind.is_empty() {
            continue;
        }
        if norm(&donors[i].title1).split_whitespace().count() > 2 {
            continue;
        }
        let name = donors[i].name.clone();
        let sfx = rahim_suffix(&kind, &name);
        donors[i].title1 = String::new();
        donors[i].name = format!("{} - {}", name, sfx);
        let shown = donors[i].name.clone();
        flags.push(format!(
            "المتبرع \"{}\": اتحط الترحم بعد الاسم بدل اللقب الأول لأن السجل فيه أكتر من متبرع ومش كلهم متوفيين - راجعه",
            shown
        ));
    }
}

/// «اسم ( بنية الشفاء)»: النية دي بتاعة المتبرع ده لوحده.
/// - سجل مختلط (أكتر من متبرع والنوايا أو حالة الوفاة مختلفة): بتتحط في آخر سطر صاحبها.
/// - غير كده (متبرع واحد أو نية واحدة للكل): بترجع خانة النية فوق زي الأول.
pub fn apply_paren_intentions(donors: &mut Vec<Donor>, intention: &mut String) {
    let mut pn: Vec<(usize, String)> = Vec::new();
    for (i, d) in donors.iter_mut().enumerate() {
        let t = std::mem::take(&mut d.paren_int).trim().to_string();
        if !t.is_empty() {
            pn.push((i, t));
        }
    }
    if pn.is_empty() {
        return;
    }
    let uniq: std::collections::BTreeSet<String> = pn.iter().map(|(_, t)| norm(t)).collect();
    let dec_flags: std::collections::BTreeSet<bool> = donors
        .iter()
        .map(|d| !deceased_kind(&d.title1).is_empty() || is_match(rahma_sfx_re(), &norm(&d.name)))
        .collect();
    let mixed = donors.len() > 1 && (pn.len() < donors.len() || uniq.len() > 1 || dec_flags.len() > 1);
    if mixed {
        for (i, t) in pn {
            donors[i].name = format!("{} - {}", donors[i].name.trim_end(), t);
        }
        return;
    }
    if intention.trim().is_empty() && uniq.len() == 1 {
        // «بنية الشفاء» -> «الشفاء» زي ما خانة النية بتتكتب
        let t = pn[0].1.trim().to_string();
        let words: Vec<&str> = t.split_whitespace().collect();
        let stripped = if words.len() > 1 && norm(words[0]) == norm("بنية") {
            words[1..].join(" ")
        } else {
            t.clone()
        };
        *intention = if stripped.is_empty() { t } else { stripped };
    }
}

/// لو اللقب الأول "المغفور له/لها/لهم" موجود، الترحم بعد الاسم تكرار.
pub fn drop_redundant_rahma(donors: &mut Vec<Donor>) {
    for d in donors.iter_mut() {
        if deceased_kind(&d.title1).is_empty() {
            continue;
        }
        if !is_match(rahma_sfx_re(), &norm(&d.name)) {
            continue;
        }
        let base = rahma_sfx_re().replace(&d.name, "").trim().to_string();
        if !base.is_empty() && !is_multi_person(&base, true) {
            d.name = base;
        }
    }
}

/// الذاكرة: أسماء اتعرفت إنها إناث/ذكور + قواعد المستخدم.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    pub females: Vec<String>,
    pub males: Vec<String>,
    /// من قواعد_التدريب.json (RULES.get("females") / ("males"))
    pub extra_females: Vec<String>,
    pub extra_males: Vec<String>,
    /// كلمات اتعلّمناها كملاحظات / كلام يتجاهل (MEMORY["notes"] / MEMORY["ignored"]).
    pub mem_notes: Vec<String>,
    pub mem_ignored: Vec<String>,
}

/// الاسم الأول للتذكر (عبد/ابو/ام بياخدوا الكلمة اللي بعدهم كمان).
pub fn first_name_key(name: &str) -> String {
    let toks: Vec<String> = super::text::cmp_text(name)
        .split_whitespace()
        .map(|t| t.to_string())
        .collect();
    if toks.is_empty() {
        return String::new();
    }
    if matches!(toks[0].as_str(), "عبد" | "ابو" | "ام" | "ابي") && toks.len() > 1 {
        return format!("{} {}", toks[0], toks[1]);
    }
    toks[0].clone()
}

/// الاسم الأول برسمه زي ما هو مكتوب (للمطابقة بالظبط قبل التطبيع).
pub fn first_name_raw(name: &str) -> String {
    let toks: Vec<&str> = name.split_whitespace().collect();
    if toks.is_empty() {
        return String::new();
    }
    let head = super::text::cmp_text(toks[0]);
    if matches!(head.as_str(), "عبد" | "ابو" | "ام" | "ابي") && toks.len() > 1 {
        return format!("{} {}", toks[0], toks[1]);
    }
    toks[0].to_string()
}

/// "ذكر" أو "أنثى" لو الاسم متسجل، وإلا "".
pub fn memory_gender(mem: &Memory, name: &str) -> String {
    word_gender(mem, &first_name_raw(name))
}

/// قوايم الأسماء برسمها زي ما هي مكتوبة (المطابقة بالظبط).
pub fn gender_exact_sets(mem: &Memory) -> (Vec<String>, Vec<String>) {
    let clean = |w: &String| w.trim().to_string();
    let fem: Vec<String> = mem
        .females
        .iter()
        .chain(mem.extra_females.iter())
        .map(clean)
        .filter(|w| !w.is_empty())
        .collect();
    let mal: Vec<String> = mem
        .males
        .iter()
        .filter(|w| !w.contains('('))
        .chain(mem.extra_males.iter())
        .map(clean)
        .filter(|w| !w.is_empty())
        .collect();
    (fem, mal)
}

/// "ذكر" أو "أنثى" لكلمة من الذاكرة: بالرسم بالظبط الأول، وبعدها بعد التطبيع
/// (ى/ي، أ/إ/ا، ة/ه، والتشكيل). لو الرسم بعد التطبيع موجود في القايمتين
/// (زي «تقى» أنثى و«تقي» ذكر) بيرجع فاضي واللقب هو اللي يحكم.
pub fn word_gender(mem: &Memory, word: &str) -> String {
    let raw = word.trim();
    if raw.is_empty() {
        return String::new();
    }
    let (fem_raw, mal_raw) = gender_exact_sets(mem);
    if fem_raw.iter().any(|f| f == raw) {
        return "أنثى".to_string();
    }
    if mal_raw.iter().any(|m| m == raw) {
        return "ذكر".to_string();
    }
    let k = super::text::cmp_text(raw);
    if k.is_empty() {
        return String::new();
    }
    let (fem, mal) = gender_sets(mem);
    if fem.contains(&k) {
        return "أنثى".to_string();
    }
    if mal.contains(&k) {
        return "ذكر".to_string();
    }
    String::new()
}

/// قوايم الأسماء اللي جاية من الذاكرة بس (الملف المولّد + اللي اتعلمناه).
/// مفيش أي أسماء مدمجة في البرنامج.
pub fn gender_sets(mem: &Memory) -> (Vec<String>, Vec<String>) {
    use super::text::cmp_text;
    let mut fem: Vec<String> = mem.females.iter().map(|w| cmp_text(w)).collect();
    fem.extend(mem.extra_females.iter().map(|w| cmp_text(w)));
    let mut mal: Vec<String> = mem
        .males
        .iter()
        .filter(|w| !w.contains('('))
        .map(|w| cmp_text(w))
        .collect();
    mal.extend(mem.extra_males.iter().map(|w| cmp_text(w)));
    fem.retain(|w| !w.is_empty());
    mal.retain(|w| !w.is_empty());
    let common: Vec<String> = fem.iter().filter(|w| mal.contains(w)).cloned().collect();
    fem.retain(|w| !common.contains(w));
    mal.retain(|w| !common.contains(w));
    (fem, mal)
}

/// نوع صاحب الاسم من أول كلمة.
pub fn name_gender(mem: &Memory, name: &str) -> String {
    let key = first_name_raw(name);
    if key.is_empty() {
        return String::new();
    }
    let g = word_gender(mem, &key);
    if !g.is_empty() {
        return g;
    }
    if key.starts_with("عبد") {
        return "ذكر".to_string();
    }
    String::new()
}

/// «(انثى)» / «(ذكر)» في آخر الاسم: نوع مش جزء من الاسم.
/// بترجع (الاسم من غيرها، النوع).
pub fn split_name_gender(name: &str) -> Option<(String, String)> {
    let rx = regexes::cached(r"\s*\(\s*(انثى|أنثى|ذكر)\s*\)\s*$")?;
    let caps = rx.captures(name).ok()??;
    let word = caps.get(1)?.as_str();
    let g = if norm(word).trim().starts_with("انث") { "أنثى" } else { "ذكر" };
    let clean = name[..caps.get(0)?.start()].trim().to_string();
    if clean.is_empty() {
        None
    } else {
        Some((clean, g.to_string()))
    }
}

/// لقب التمييز المذكر -> المؤنث والعكس (اللي ليه مؤنث).
fn fem_of_male(t: &str) -> Option<&'static str> {
    crate::tables::FEM_TITLE.iter().find(|(m, _)| *m == t).map(|(_, f)| *f)
}

fn male_of_fem(t: &str) -> Option<&'static str> {
    crate::tables::MALE_TITLE.iter().find(|(f, _)| *f == t).map(|(_, m)| *m)
}

/// «بإذن الله» بتتحط بعد «المغفور لها/له/لهما/لهم» مباشرة، مش في آخر اللقب
/// (المنطق نفسه في `crate::titles` عشان العرض والطباعة والرفع يستخدموه).
pub fn attach_bidn(donors: &mut [Donor]) {
    for d in donors.iter_mut() {
        d.title1 = crate::titles::with_bidn(&d.title1);
    }
}

/// توافق الألقاب مع النوع.
pub fn apply_title_agreement(donors: &mut Vec<Donor>, flags: &mut Vec<String>, mem: &Memory) {
    const T2_MALE: [&str; 6] = ["الأستاذ", "الدكتور", "المهندس", "الطفل", "الحاج", "الكابتن"];
    const T2_FEM: [&str; 5] = ["الأستاذة", "الدكتورة", "المهندسة", "الطفلة", "الحاجة"];
    for d in donors.iter_mut() {
        let g = name_gender(mem, &d.name);
        if g == "ذكر" && d.title2 == "الطفلة" {
            d.title2 = "الطفل".to_string();
            let n = d.name.clone();
            flags.push(format!(
                "اللقب \"الطفلة\" اتغير لـ \"الطفل\" لأن الاسم \"{}\" ولد - راجعه",
                n
            ));
        }
        // نوع الاسم من الذاكرة بيغلب اللقب: «د . ايمان عادل» -> «الدكتورة»
        // (تغيير متوقع، مش محتاج مراجعة)
        if g == "أنثى" {
            if let Some(f) = fem_of_male(&d.title2) {
                d.title2 = f.to_string();
            }
        } else if g == "ذكر" {
            if let Some(m) = male_of_fem(&d.title2) {
                d.title2 = m.to_string();
            }
        }
        if !g.is_empty() {
            // النوع اللي بيتحدد من قايمة الأسماء مش سبب مراجعة — بيكفي إنه اتحدد
            d.hint = g.clone();
        }
        let t1n = norm(&d.title1).trim().to_string();
        if t1n == "المغفور له" || t1n == "المغفور لها" {
            let t2 = d.title2.clone();
            let want = if T2_MALE.contains(&t2.as_str()) {
                "m"
            } else if T2_FEM.contains(&t2.as_str()) {
                "f"
            } else {
                ""
            };
            if want == "m" && t1n == "المغفور لها" {
                d.title1 = "المغفور له".to_string();
                flags.push(format!(
                    "\"المغفور لها\" اتغيرت لـ \"المغفور له\" لأن لقبه \"{}\" - راجعه",
                    t2
                ));
            } else if want == "f" && t1n == "المغفور له" {
                d.title1 = "المغفور لها".to_string();
                flags.push(format!(
                    "\"المغفور له\" اتغيرت لـ \"المغفور لها\" لأن لقبها \"{}\" - راجعه",
                    t2
                ));
            }
        }
    }
}

/// سجل التصحيحات الإملائية لسجل واحد.
#[derive(Clone, Debug, Default)]
pub struct Corrections {
    pub items: Vec<(String, String, String)>,
}

impl Corrections {
    pub fn log_fix(&mut self, field: &str, old: &str, new: &str) {
        let o = old.trim().to_string();
        let n = new.trim().to_string();
        if !o.is_empty() && !n.is_empty() && o != n {
            self.items.push((field.to_string(), o, n));
        }
    }

    /// تنبيهات المراجعة من التصحيحات.
    pub fn flags(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut seen: Vec<(String, String, String)> = Vec::new();
        for (field, old, new) in &self.items {
            let key = (field.clone(), old.clone(), new.clone());
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            if field == "__note__" {
                out.push(old.clone());
            } else if field == "__drop__" {
                out.push(format!(
                    "اتشالت كلمة \"{}\" من سطر المتبرع \"{}\" واتضافت عبارة الترحم بعد الاسم - راجعها",
                    old, new
                ));
            } else {
                out.push(format!(
                    "تصحيح إملائي في {}: \"{}\" اتصحح إلى \"{}\"",
                    field, old, new
                ));
            }
        }
        out
    }
}

/// كلمة مرافق (أسرة/عائلة/أهل/بيت...) سواء بدأت بـ«و» أو لا.
fn is_rel_word(w: &str) -> bool {
    let n = norm(w);
    if regexes::RELATION_WORDS.contains(&n.as_str()) {
        return true;
    }
    match n.strip_prefix('و') {
        Some(rest) => rest.chars().count() > 2 && regexes::RELATION_WORDS.contains(&rest),
        None => false,
    }
}

/// كلمة لقب/تمييز معروفة («الحاج» / «الحاجة» / «الدكتورة» …).
fn is_title2_word(w: &str) -> bool {
    let n = norm(w);
    regexes::TITLE2_LIST.iter().any(|t| norm(t) == n)
}

/// العبارة كلها مرافق واحد؟ («و عائلته» / «وال بيته» / «وأسرته وأهله»)
/// واللقب اللي جاي بعد كلمة القرابة بيفضل جزء من المرافق («وزوجته الحاجة»)،
/// بشرط وجود كلمة قرابة واحدة على الأقل — اللقب لوحده مش مرافق.
fn is_companion_phrase(toks: &[&str]) -> bool {
    if toks.is_empty() || toks.len() > 4 {
        return false;
    }
    let first = norm(toks[0]);
    let start = if first == "و" || first == "وال" { 1 } else { 0 };
    if start >= toks.len() {
        return false;
    }
    let body = &toks[start..];
    // «ال» لوحدها بعد «و» جزء من العبارة: «و ال بيته» = «وال بيته».
    // من غير كده كانت بتتقري «بيته» بس، والاسم يخلص بـ«و ال».
    let filler = |t: &str| norm(t) == "ال";
    if !body.iter().all(|t| is_rel_word(t) || is_title2_word(t) || filler(t)) {
        return false;
    }
    body.iter().any(|t| is_rel_word(t))
}

/// آخر جزء من الاسم شكله مرافق: (الاسم من غيره، المرافق زي ما اتكتب).
fn split_companion(name: &str) -> Option<(String, String)> {
    let toks: Vec<&str> = name.split_whitespace().collect();
    if toks.len() < 2 {
        return None;
    }
    for start in 1..toks.len() {
        if is_companion_phrase(&toks[start..]) {
            return Some((toks[..start].join(" "), toks[start..].join(" ")));
        }
    }
    None
}

/// السطر شكله جملة/دعاء مش اسم متبرع؟ («مغ الدعوات بنجاح عملية القلب المفتوح»)
fn looks_like_sentence(name: &str) -> bool {
    norm(name)
        .split_whitespace()
        .any(|t| regexes::SENTENCE_WORDS.contains(&t))
}

/// المرافق مكتوب لاتنين/جماعة («وبيتهما» / «وأولادهما» / «أحفادهما» / «وأولادهم»)؟
/// دي بتخص الاتنين اللي فوقه، فبتنزل في سطر لوحدها. المفرد («وزوجته» / «وأحفاده»)
/// بيخص المتبرع اللي فوقه هو، فبيقعد معاه في نفس السطر.
fn companion_is_pair(text: &str) -> bool {
    text.split_whitespace().any(|w| {
        let n = norm(w);
        let n = n.trim();
        n.ends_with("هما") || n.ends_with("هم") || n.ends_with("هن")
    })
}

/// ملاحظة كلها مرافق بس («وال بيته»).
fn companion_only(note: &str) -> Option<String> {
    let toks: Vec<&str> = note.split_whitespace().collect();
    if toks.is_empty() || !is_companion_phrase(&toks) {
        return None;
    }
    // «و» لوحدها مش مرافق
    if toks.iter().all(|t| matches!(norm(t).as_str(), "و" | "وال")) {
        return None;
    }
    Some(toks.join(" "))
}

/// كلمة بعد اللام مش بداية اسم متبرع: ضمائر وأدوات («له» / «لها» / «لجميع» / «لكل»).
fn lam_pronoun(rest: &str) -> bool {
    const IGNORE: [&str; 17] = [
        "ه", "ي", "ك", "ها", "هم", "هما", "نا", "كم", "كي", "ان", "كن", "من", "ما",
        "مرضي", "للمرضي", "جميع", "كل",
    ];
    let n = norm(rest);
    if IGNORE.contains(&n.as_str()) {
        return true;
    }
    // «للمرضي» / «بالمرضي»: بنقارن بعد ما نشيل «ال» أو لام تانية
    if let Some(t) = n.strip_prefix("ال") {
        if IGNORE.contains(&t) {
            return true;
        }
    }
    if let Some(t) = n.strip_prefix('ل') {
        if IGNORE.contains(&t) {
            return true;
        }
    }
    false
}

/// النية اللي فيها «لـ …» في آخرها ومفيش ولا اسم متبرع في الرسالة: اللي بعد اللام
/// هو المتبرع، والنية تفضل اللي قبله. بترجع (اسم المتبرع، النية بعد ما الاسم اتشال).
/// بتلف على الكلمات من الآخر، وأول كلمة تبدأ بـ«ل» وبعدها حرفين على الأقل هي الفاصل.
pub fn split_intention_beneficiary(intention: &str) -> Option<(String, String)> {
    let words: Vec<&str> = intention.split_whitespace().collect();
    if words.len() < 3 {
        return None;
    }
    for i in (1..words.len()).rev() {
        let rest = match words[i].strip_prefix('ل') {
            Some(r) => r,
            None => continue,
        };
        if rest.chars().count() < 2 || lam_pronoun(rest) {
            continue;
        }
        // لازم تفضل كلمة واحدة على الأقل في النية
        let before = words[..i].join(" ");
        if before.trim().is_empty() {
            continue;
        }
        let mut parts: Vec<&str> = vec![rest];
        parts.extend_from_slice(&words[i + 1..]);
        return Some((parts.join(" "), before));
    }
    None
}

/// «المولود» / «المولودة» (بنقطة أو من غيرها) في سطر لوحده قبل الاسم: لقب أول
/// بيتكتب في سطر العنوان، مش متبرع. كل واحد بيفضل على جنسه: المذكر «المولود»
/// والمؤنث «المولودة» بالتا المربوطة.
fn newborn_title(name: &str) -> Option<String> {
    let clean: String = norm_ar(name).chars().filter(|c| c.is_alphabetic()).collect();
    match clean.as_str() {
        "المولود" => Some("المولود".to_string()),
        "المولوده" => Some("المولودة".to_string()),
        _ => None,
    }
}

/// «فاعل خير» / «فاعلة خير» / «فاعل الخير» / «فاعلة الخير» (بتشكيل أو مسافات
/// زيادة): متبرع مش عايز يصرّح باسمه. سجلين من النوع ده مش تكرار — كل واحد
/// متبرع مختلف (قرار المستخدم 2026-12-16).
pub fn is_anonymous_donor(name: &str) -> bool {
    let clean: String = norm_ar(name).chars().filter(|c| c.is_alphabetic()).collect();
    matches!(
        clean.as_str(),
        "فاعلخير" | "فاعلهخير" | "فاعلالخير" | "فاعلهالخير"
    )
}

/// المرحلة الأخيرة: مراجعة الأسماء والألقاب وتسجيل التصحيحات.
#[allow(clippy::too_many_arguments)]
pub fn finalize_record_donors(
    donors: &mut Vec<Donor>,
    notes: &mut Vec<String>,
    flags: &mut Vec<String>,
    name_tails: &[String],
    intention: &mut String,
    st: &super::start::StartLine,
    mem: &Memory,
    corrections: &mut Corrections,
) {
    // المرافقين («و عائله» / «واسرته» / «واهله» / «وال بيته») في سطر لوحدهم:
    // بنفصلهم من آخر الاسم، وبنطلّعهم من الملاحظات لو الملاحظة كلها مرافق.
    for d in donors.iter_mut() {
        if let Some((name, comp)) = split_companion(&d.name) {
            d.name = name;
            d.companion = comp;
            d.companion_inline = true;
        }
    }
    // سطر شكله جملة/دعاء مش اسم (زي «مغ الدعوات بنجاح عملية القلب المفتوح»):
    // بيروح الملاحظات بدل ما يبقى متبرع تاني، بشرط يفضل متبرع واحد على الأقل.
    if donors.len() > 1 {
        let mut moved: Vec<String> = Vec::new();
        let mut kept: Vec<Donor> = Vec::with_capacity(donors.len());
        for d in donors.drain(..) {
            if looks_like_sentence(&d.name) {
                moved.push(d.name.clone());
            } else {
                kept.push(d);
            }
        }
        if kept.is_empty() {
            // كله جمل: نسيب السجل زي ما هو بدل ما يفضل من غير متبرعين
            donors.extend(kept);
        } else {
            donors.extend(kept);
            for m in moved {
                flags.push(format!(
                    "السطر \"{}\" شكله جملة/دعاء مش اسم متبرع - اتحط في الملاحظات",
                    m
                ));
                notes.push(m);
            }
        }
    }

    if !donors.is_empty() {
        let mut kept: Vec<String> = Vec::with_capacity(notes.len());
        for n in notes.iter() {
            match companion_only(n) {
                Some(comp) => {
                    let last = donors.len() - 1;
                    if donors[last].companion.is_empty() {
                        donors[last].companion = comp;
                    } else {
                        donors[last].companion = format!("{} {}", donors[last].companion, comp);
                    }
                }
                None => kept.push(n.clone()),
            }
        }
        *notes = kept;
    }

    // دعاء شفاء جنب الاسم ومفيش داعي له لو النية "الشفاء"
    if norm(intention).contains("شفاء") {
        notes.retain(|n| !(name_tails.iter().any(|t| t == n.trim()) && norm(n).contains("شفا")));
    }

    if st.purposes.is_empty() {
        flags.push("الغرض مش واضح".to_string());
    } else if st.purposes.len() > 1 {
        flags.push(format!(
            "فيه أكتر من غرض ({}) - اتاخد الأول",
            st.purposes.join(" / ")
        ));
    }
    if st.count_defaulted {
        flags.push("العدد مش متقرأ من الرسالة — اتحط 1 افتراضيًا - راجعه".to_string());
    }
    if st.animal.is_empty() {
        flags.push("النوع مش واضح".to_string());
    } else if st.animal_defaulted {
        flags.push("نوع الذبيحة مش مكتوب في الرسالة - اتحط خروف افتراضيًا - راجعه".to_string());
    }

    // جملة نية مكان الاسم = مفيش اسم متبرع
    if donors.len() == 1 && donors[0].intention.is_empty() {
        let stripped = rahma_sfx_re().replace(&donors[0].name, "").into_owned();
        let toks: Vec<String> = norm(&stripped)
            .split_whitespace()
            .map(|t| t.to_string())
            .collect();
        if toks.len() >= 8
            && toks
                .iter()
                .any(|t| regexes::SENTENCE_NAME_VERBS.contains(&t.as_str()))
        {
            let name = donors[0].name.clone();
            notes.insert(0, name);
            donors.clear();
        }
    }
    // نية فيها «لـ …» ومفيش ولا اسم متبرع: اللي بعد اللام بيتاخد متبرع والنية تفضل
    // اللي قبله، بدل ما السجل يتشال خالص. بتشتغل بس في الحالة اللي السجل كان هيتشال
    // فيها، فأي سجل شغال مش بيوصلها.
    if donors.is_empty() {
        if let Some((name, rest)) = split_intention_beneficiary(intention) {
            flags.push(format!(
                "مفيش اسم متبرع في الرسالة: اتاخد \"{}\" من النية \"{}\" كمتبرع - راجعه",
                name, rest
            ));
            *intention = rest;
            donors.push(Donor {
                name,
                ..Default::default()
            });
        }
    }
    if donors.is_empty() {
        flags.push("مفيش أسماء متبرعين".to_string());
    }

    for d in donors.iter() {
        if is_match(regexes::anon_only_re(), &norm(&d.name)) {
            flags.push(format!(
                "مفيش اسم متبرع - \"{}\" مش اسم متبرع، واتكتب مكان الاسم",
                d.name
            ));
        }
        let stripped = rahma_sfx_re().replace(&d.name, "").into_owned();
        let toks: Vec<String> = norm(&stripped)
            .split_whitespace()
            .map(|t| t.to_string())
            .collect();
        if toks.len() >= 7
            || toks
                .iter()
                .any(|t| regexes::SUSPECT_NAME_TOKENS.contains(&t.as_str()))
        {
            flags.push(format!("الاسم \"{}\" شكله مش اسم صافي - راجعه", d.name));
        }
        if toks
            .iter()
            .any(|t| matches!(t.as_str(), "زوجته" | "وزوجته" | "زوجها" | "وزوجها"))
        {
            flags.push(format!("\"{}\" فيه زوجة/زوج من غير اسم", d.name));
        }
    }

    // ترحم على متبرع واحد في سجل فيه أكتر من متبرع
    let multi = donors.len() > 1;
    for d in donors.iter_mut() {
        let rt = std::mem::take(&mut d.rahma_title);
        if !rt.is_empty() && multi && norm(&d.title1).starts_with("المغفور") {
            let clean = rt.trim_matches(|c| " ()-".contains(c)).to_string();
            flags.push(format!(
                "المتبرع \"{}\": اتحط \"- {}\" بعد الاسم بدل اللقب الأول لأن السجل فيه أكتر من متبرع - راجعه",
                d.name, clean
            ));
            d.title1 = String::new();
            d.name = format!("{} - {}", d.name, clean);
        }
    }

    apply_title_agreement(donors, flags, mem);
    split_desc_titles(donors);
    apply_deceased_policy(donors, flags);
    drop_redundant_rahma(donors);

    // "الطيب ابن الطيبين" لقب مفرد: لو المتبرعين جمع يبقى "الطيبين"
    let plural_rec = donors.len() > 1 || donors.iter().any(|d| is_multi_person(&d.name, false));
    if plural_rec {
        for d in donors.iter_mut() {
            let n1 = norm(&d.title1);
            if n1.starts_with("الطيب")
                && n1
                    .split_whitespace()
                    .any(|w| matches!(w, "ابن" | "بن" | "بنت" | "ابنه"))
            {
                flags.push(format!(
                    "اللقب الأول \"{}\" مفرد والمتبرعين جمع - اتغير لـ \"الطيبين\"",
                    d.title1
                ));
                d.title1 = "الطيبين".to_string();
            }
        }
    }

    if donors.len() > 1 {
        for d in donors.iter() {
            if norm(&d.name).contains("مغفور") || norm(&d.name).contains("مرحوم") {
                flags.push(format!(
                    "المتبرع \"{}\" فيه \"المغفور/المرحوم\" جوه الاسم - مينفعش يتحط لقب أول لإنه بيعم على كل المتبرعين (يبان إن الكل متوفي) - راجعه",
                    d.name
                ));
            }
        }
        for d in donors.iter_mut() {
            let t1 = d.title1.clone();
            if t1.is_empty()
                || super::donor_extra::is_plural_title(&t1)
                || is_match(regexes::desc_t1_re(), &norm(&t1))
            {
                continue;
            }
            if d.title2.is_empty() {
                d.title2 = t1;
                d.title1 = String::new();
                flags.push(format!(
                    "اللقب الأول \"{}\" مفرد والسجل فيه أكتر من متبرع - اتنقل للقب الثاني للمتبرع \"{}\"",
                    d.title2, d.name
                ));
            } else {
                flags.push(format!(
                    "اللقب الأول \"{}\" مفرد والسجل فيه أكتر من متبرع - راجع المتبرع \"{}\" (اللقب الثاني مشغول)",
                    t1, d.name
                ));
            }
        }
    }

    // «المولود»/«المولودة» في سطر لوحده قبل الاسم: لقب أول، مش متبرع — بس لما
    // يبقى هو الزيادة الوحيدة في السجل (متبرعين اتنين، واحد منهم الكلمة دي). لو
    // السجل فيه أكتر من متبرع غيرها، الكلمة بتفضل زي ما هي.
    if donors.len() == 2 {
        if let Some(i) = donors.iter().position(|d| newborn_title(&d.name).is_some()) {
            let title = newborn_title(&donors[i].name).unwrap_or_default();
            let other = 1 - i;
            let word = donors[i].name.clone();
            if donors[other].title1.is_empty() {
                donors[other].title1 = title.clone();
            }
            flags.push(format!(
                "\"{}\" اتحول للقب أول \"{}\" في سطر العنوان، مش متبرع - راجعه",
                word, title
            ));
            donors.remove(i);
        }
    }

    // «بإذن الله» في مكانها جوه اللقب الأول (آخر خطوة، عشان مفيش قاعدة تقارن النص بعده)
    attach_bidn(donors);

    // قاعدة شكل المرافق، وبتتحسم هنا مرة واحدة من صيغة الكلمة نفسها:
    // مفرد بيخص صاحبه («وزوجته» / «وأحفاده») = معاه في نفس السطر،
    // ومثنى/جمع بيخص الاتنين («وبيتهما» / «وأولادهما») = سطر لوحده.
    // الكارت والطباعة والإضافة والرفع كلهم بيقروا العلم ده وبس.
    let single = donors.len() == 1;
    for d in donors.iter_mut() {
        if !d.companion.trim().is_empty() {
            // سجل فيه متبرع واحد: المرافق سطر لوحده دايماً (مش متبرع تاني).
            // أكتر من متبرع: مفرد بيخص صاحبه = معاه، مثنى/جمع = سطر لوحده.
            d.companion_inline = !single && !companion_is_pair(&d.companion);
        }
    }

    // التصحيحات الإملائية بتتكتب في المراجعة
    flags.extend(corrections.flags());
}
