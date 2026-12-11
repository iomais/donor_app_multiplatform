part of state;

// ---------------------------------------------------------------------
// البيانات الثابتة (engine data) — ported verbatim from donor_patched8
// ---------------------------------------------------------------------

const String MODE_DHABAIH = "dhabaih";
const String MODE_ADAHI = "adahi";
const String ADAHI_DEFAULT_CATEGORY = "اضاحى أمه واحده";
const String ADAHI_DEFAULT_ANIMAL = "بقرة";
const String ADAHI_DEFAULT_PURPOSE = "أضحية";
const String DHABAIH_DEFAULT_CATEGORY = "ذبائح امه واحده";
const String DHABAIH_DEFAULT_ANIMAL = "خروف";
const String DHABAIH_DEFAULT_PURPOSE = "صدقة";

const Set<String> BLANK_FIRST_KEYS = {"coop_options", "intentions"};

// ---------------------------------------------------------------------
// قوائم التطبيق — المصدر الوحيد هو كور الراست (`donor_lists_api`، المنقول من
// السكريبت القديم). مفيش نسخة دارت من القوائم هنا: بتمتلي عند بدء التطبيق.
// ---------------------------------------------------------------------

/// القوائم (adahi_categories, categories, coop_options, intentions, titles, professions).
final Map<String, List<String>> DEFAULTS = <String, List<String>>{};

/// الوكلاء: الكود + أرقام التواصل + التعاون الافتراضي.
final Map<String, AgentDefault> AGENTS = <String, AgentDefault>{};

/// الألقاب الثانية (بتستخدمها initT2).
List<String> TITLE2_LIST = <String>[];

/// خرايط أرقام الموقع: اسم النوع/الغاية -> رقمه (من نفس السكريبت القديم).
final Map<String, String> ANIMAL_IDS = <String, String>{};
final Map<String, String> PURPOSE_IDS = <String, String>{};

/// بيملّي القوائم من الكور. بيرجع false لو المكتبة قديمة أو الرد غير صالح.
bool applyCoreLists(String raw) {
  try {
    final data = jsonDecode(raw);
    if (data is! Map) return false;
    List<String> strs(Object? v) =>
        ((v as List?) ?? const []).map((e) => e.toString()).toList();

    final codes = <String, String>{};
    final agents = data["agents"];
    if (agents is List) {
      for (final a in agents) {
        if (a is! Map) continue;
        final name = (a["name"] ?? "").toString().trim();
        final code = (a["code"] ?? "").toString().trim();
        if (name.isNotEmpty && code.isNotEmpty) codes[name] = code;
      }
    }
    // مفتاح القايمة في الدارت -> اسم القايمة في الكور.
    // "categories" هنا هي قايمة الفئات الأربعة (category_options)، مش قايمة
    // الـ34 المستخدمة في التحليل.
    for (final pair in [
      ("adahi_categories", "adahi_categories"),
      ("categories", "category_options"),
      ("coop_options", "coop_options"),
      ("intentions", "intentions"),
      ("titles", "titles"),
      ("professions", "professions"),
    ]) {
      final list = strs(data[pair.$2]);
      if (list.isNotEmpty) DEFAULTS[pair.$1] = list;
    }

    for (final pair in [
      (data["animals"], ANIMAL_IDS),
      (data["purposes"], PURPOSE_IDS),
    ]) {
      final src = pair.$1;
      final dst = pair.$2;
      if (src is List) {
        for (final e in src) {
          if (e is! Map) continue;
          final name = (e["name"] ?? "").toString().trim();
          final code = (e["code"] ?? "").toString().trim();
          if (name.isNotEmpty && code.isNotEmpty) dst[name] = code;
        }
      }
    }

    final t2 = strs(data["title2"]);
    if (t2.isNotEmpty) {
      TITLE2_LIST = t2;
      _T2_FULL.clear();
      _T2_BARE.clear();
    }

    final next = <String, AgentDefault>{};
    final phones = data["agent_phones"];
    if (phones is List) {
      for (final a in phones) {
        if (a is! Map) continue;
        final name = (a["name"] ?? "").toString().trim();
        final code = codes[name];
        if (name.isEmpty || code == null) continue;
        next[name] = AgentDefault(code, strs(a["phones"]), (a["coop"] ?? "").toString());
      }
    }
    if (next.isNotEmpty) {
      AGENTS
        ..clear()
        ..addAll(next);
    }
    return DEFAULTS.isNotEmpty && AGENTS.isNotEmpty;
  } catch (_) {
    return false;
  }
}

// قواعد حروف/أرقام الكود (بتتكتب في code_rules.json في بيانات التطبيق وتتعدل منه)
const Map<String, dynamic> CODE_RULES_DEFAULT = {
  "months": ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
  "animal_letter": {"خروف": "k", "جدي": "m", "ماعز": "m", "بقرة": "n", "عجل": "n"},
  "animal_default": "k",
  "purpose_digit": {"أضحية": "1", "صدقة": "2", "عقيقة": "3", "نذر": "4"},
  "purpose_default": "0",
  "arafa_animal": {"خروف": "خ", "ماعز": "م", "جدي": "م", "بقرة": "ب", "عجل": "ب"},
  "arafa_animal_default": "خ",
  "arafa_purpose": {"صدقة": "ص", "عقيقة": "ع", "نذر": "ن"},
  "arafa_purpose_default": "ص",
  "unknown_agent": "XX",
};
const String CODE_LINE_LABEL = "الكود:";

const String OUTPUT_FILE = "provisioned_records.txt";
const bool SACRIFICES_FORMAT = true;
const bool LOG_PURPOSE_FIXES = false;
const String DEFAULT_CATEGORY = "ذبائح امه واحده";

// مرادفات الوكيل: أي اسم من دول بيتحول للاسم الأساسي
const String NOOR_AGENT = "ذبائح نور البخاري";
const List<String> CATEGORY_ALIAS_TEXTS = ["مؤسسة نور البخاري", "مؤسسة نُور البُخاري"];

const Map<String, Map<String, String>> PHONE_RULES = {
  "01096795555": {"category": "ذبائح ش/ايهاب", "coop": 'جروب "قوافل الخير"'},
};

const Set<String> LOCATION_TOKENS = {
  "مصر", "المنصوره", "القاهره", "الجيزه", "الاسكندريه", "الدقهليه",
  "الغربيه", "الشرقيه", "المنوفيه", "القليوبيه", "البحيره", "طنطا",
  "دمياط", "بورسعيد", "السويس", "الاسماعيليه", "الفيوم", "اسيوط",
  "سوهاج", "قنا", "الاقصر", "اسوان", "المنيا", "السعوديه", "الكويت",
  "الامارات", "قطر", "البحرين", "ليبيا", "السودان", "تنزانيا", "فلسطين",
  "الاردن", "قريه", "بقريه", "محافظه", "مدينه", "المانيا", "امريكا",
  "كندا", "بريطانيا",
};

const List<String> NOTE_PATTERNS = [
  "اللهم", "الدعاء", "ادعي", "يارب", "نسال الله", "اسال الله", "مع تكثيف",
  "بارك الله", "حفظها الله", "حفظه الله", "اقاربهم", "شفاء لا يغادر",
  // مناسبة الميلاد: السطر ده ملاحظة، والتاريخ اللي تحته بيلحقها
  "يوم الميلاد", "يوم ميلاد", "تاريخ الميلاد", "تاريخ ميلاد",
];

const Map<String, String> NAME_TYPO_FIXES = {
  "رمحمود": "محمود", "عبدلله": "عبدالله", "آم": "أم", "أام": "أم"
};
final RegExp ABDULLAH_TYPO_RE = RegExp(r"^عبدلل[هة]$");

const Set<String> _ALLAH_COMPOUND = {
  "عبد", "عوض", "ضيف", "جاب", "عطا", "عطيه", "خلف", "حبيب",
  "نصر", "فتح", "كرم", "سيف", "جمال"
};
final RegExp _TRAIL_ALLAH_RE = RegExp(r"\s+الله\s*$");
final RegExp _TRAIL_SHUKR_RE = RegExp(r"\s+و?(?:ال)?شكرا[ًا]?\s*$");
final RegExp _ONE_LETTER_RE =
    RegExp(r"^[^ء-ي]*[ء-ي][^ء-ي]*$");

const Set<String> SUSPECT_NAME_TOKENS = {"ان", "وان", "ربنا", "يحفظه", "يبارك", "يارب"};
const Set<String> COOP_PREFIXES = {"فريق", "جروب", "مجموعه", "جمعيه"};
const Set<String> NOT_CONJ_WORDS = {
  "وقايه", "وفاه", "وفاء", "وقت", "وحده", "وظيفه", "وطن", "وعد", "وجه",
  "وسع", "وصيه", "وقف", "وفق", "وفره", "وسيله", "وحي", "وعي", "ورع",
};

final RegExp _STRIP_CHARS = RegExp(
    "[\u064B-\u065F\u0670\u0640\u200e\u200f\u202a-\u202e\u2066-\u2069\ufeff]");
final RegExp _BIDI_ONLY = RegExp("[\u200e\u200f\u202a-\u202e\u2066-\u2069\ufeff]");
const Map<String, String> _NORM_MAP = {
  "أ": "ا", "إ": "ا", "آ": "ا", "ة": "ه", "ى": "ي", "_": " ",
  "ھ": "ه", "ہ": "ه", "ۃ": "ه", "ک": "ك", "ی": "ي", "ې": "ي",
};
const Map<String, String> _FIX_CHARS = {
  "ھ": "ه", "ہ": "ه", "ۃ": "ة", "ک": "ك", "ی": "ي", "ې": "ي",
};
const String _AR = "ء-ي";
final RegExp HAS_LETTER = RegExp(r"[A-Za-zء-ي]");
final RegExp EMOJI_RE = RegExp(
    r"[\u{1F000}-\u{1FAFF}\u2600-\u27BF\u2B00-\u2BFF\u2190-\u21FF\ufe0f\u20e3]",
    unicode: true);
final RegExp POINTER_START = RegExp(
    r"^[\s\u{1F448}\u{1F449}\u27A1\u2B05\u2022\u25CF\u25AA]+", unicode: true);
final RegExp DONOR_SPLIT = RegExp(r"[\u{1F448}\u{1F449}\u2022\u25CF\u25AA]+", unicode: true);
final RegExp KEYCAP_RE = RegExp(r"([0-9\u0660-\u0669])\ufe0f?\u20e3");

// قبول كل صيغ هيدر النسخ من واتساب: يوم/شهر أو يوم/شهر/سنة، فاصلة عربية،
// أرقام عربية، 24 ساعة، ص/م أو AM/PM، ثواني، وعلامات اتجاه حول الرقم.
const String _hd = r"[0-9\u0660-\u0669]";
final RegExp HEADER_RE = RegExp(
    "\\[\\s*(?:"
    "$_hd{1,2}[:.]$_hd{2}[^\\]\\n]{0,25}$_hd{2,4}"
    "|$_hd{1,4}[/.\\-]$_hd{1,2}(?:[/.\\-]$_hd{1,4})?"
    "\\s*[,\\u060c]?\\s*$_hd{1,2}:$_hd{2}(?::$_hd{2})?"
    "\\s*(?:[APap]\\.?[Mm]\\.?|[صم])?"
    ")\\]\\s*[^:\\n\\[\\]]{1,60}?:[ \\t]*");
final RegExp FORWARDED_RE =
    RegExp(r"^\s*\[Forwarded\][ \t]*", caseSensitive: false);
final RegExp SYSTEM_RE = RegExp(
    r"<[^>\n]*omitted>|Waiting for this message|This message was deleted"
    r"|^\s*\[Forwarded\]\s*$|end-to-end encrypted"
    r"|^\s*\[\d{1,2}/\d{1,2}/\d{2,4},[^\]]*\]",
    caseSensitive: false);
final RegExp DATE_ONLY_RE = RegExp(
    r"\s*[0-9\u0660-\u0669]{1,4}\s*[/\-.]\s*[0-9\u0660-\u0669]{1,2}\s*[/\-.]\s*[0-9\u0660-\u0669]{2,4}\s*");
const List<(String, String)> NOTE_FIXES = [("الدعاء لسه", "الدعاء له")];
final RegExp SHAFAH_TAIL_RE = RegExp(
    r"(?<![ء-ي])و?\s*(?:شفاه|شفاها|شفاهم|شفاني)\s+الله"
    r"(?:\s+و(?:عافاه|عافاها|عافاهم|عافاني))?(?![ء-ي])");
final RegExp SADAQA_TYPO_RE = RegExp(r"(?<![ء-ي])صدقي(?![ء-ي])");
final RegExp FIDA_PURPOSE_RE = RegExp(r"(?<![ء-ي])(?:فدو|فداء|فديه)(?![ء-ي])");
final RegExp FIDYA_SIYAM_RE = RegExp(r"(?<![ء-ي])فديه\s+صيام(?![ء-ي])");
final RegExp NOTE_SINGLE_RE = RegExp(
    r"لنذر|تاريخ\s+ميلاد|^\s*هديه\s+(?:في|بمناسبه|ليوم|يوم)(?![ء-ي])"
    r"|(?<![ء-ي])(?:الفرقه|كليه|جامعه)(?![ء-ي])"
    r"|^\s*و?(?:ال|اهل)\s+بيت");
final RegExp GROUP_LABEL_RE = RegExp(
    r"^\s*(?:الطيب(?:ين|ات)(?:\s+ابناء\s+الطيبين)?|روح|عقيقه|صدقه|نذر"
    r"|الاولاد|الابناء|البنات|الاهل)\s*$");
final RegExp REL_LINE_RE =
    RegExp(r"^\s*(?:خالته|خالتها|عمته|عمتها|خاله|عمه)\s*[/:]\s*\S");
const Set<String> INTENT_START_WORDS = {
  "الشفاء", "شفاء", "الصحه", "صحه", "فك", "تفريج", "تيسير", "تيسر", "رفع",
  "الحفظ", "حفظ", "البركه", "بركه", "الفداء", "فداء", "الستر", "ستر",
  "الفرج", "فرج", "قضاء", "سداد", "الرزق", "زوال", "الهدايه", "هدايه",
  "شكر", "الحمد", "رجوع", "الرجوع", "صرف", "تمام", "النجاح", "نجاح",
  "الذريه", "الزواج", "الرحمه", "المغفره", "العافيه", "السلامه", "الهم",
  "الكرب", "التوفيق", "توفيق", "دفع", "لدفع", "للشفاء", "لفك", "لتفريج",
  "ان", "وان", "ربنا",
};
const String _PUNCT = r"[\s:：.,،؛;\-–—]*";
final RegExp KULLA_RE = RegExp(
    r"^[\s:：.,،؛;\-–—]*(?:عن\s+)?(?:كلا|كل)\s+من\s+"
    r"(المغفور\s+(?:لهم|لهما|لها|له))"
    r"(?:\s+باذن\s+الله(?:\s+تعالي)?)?[\s:：.,،؛;\-–—]*$");
final RegExp OCCASION_RE = RegExp(
    r"^\s*(بمناسب[هة]\s+\S.*?)(?:\s+عن(?=[\s/:]|$)|\s*$)");
final RegExp PURPOSE_CLAUSE_RE =
    RegExp(r"^\s*و?(صدقه|فدو|فداء)\s+عن(?=[\s/:]|$)");
final RegExp GIFT_LINE_RE = RegExp(r"^\s*(?:هديه|هدايه)\s+عن\s*$");
final RegExp ABBR_TITLE_RE = RegExp(
    r"^\s*(?:([دأإا])(?:\s*[./]\s*|\.\s*|\s+)|(م)\s*[./]\s*)(?=\S)");
const Map<String, String> ABBR_TITLES = {
  "د": "الدكتور", "أ": "الأستاذة", "إ": "الأستاذة", "ا": "الأستاذة",
  "م": "المهندس"
};
const Map<String, String> FEM_TITLE = {
  "الدكتور": "الدكتورة", "الأستاذ": "الأستاذة",
  "المهندس": "المهندسة", "الحاج": "الحاجة"
};
final Map<String, String> MALE_TITLE = {
  for (final e in FEM_TITLE.entries) e.value: e.key
};

const Map<String, String> INT_WORD_FIX = {
  "السلامه": "السلامة", "بالسلامه": "بالسلامة", "العافيه": "العافية",
  "الصحه": "الصحة", "الحاجه": "الحاجة", "الحمايه": "الحماية",
  "البركه": "البركة", "الرحمه": "الرحمة", "المغفره": "المغفرة",
  "مغفره": "مغفرة", "الامور": "الأمور", "الامر": "الأمر",
  "الفدو": "الفداء", "فدو": "الفداء",
};

final RegExp _PRON_NOUN_RE = RegExp(
    r"(?<![ء-ي])(?:(صحت)|(رزق)|(عمر)|(حياة|حيات))"
    r"(?:هم|ها|ه|هما|نا|ي|ك)(?![ء-ي])");
final RegExp _TAYSEER_RE = RegExp(r"(?<![ء-ي])تيسير\s+(زواج|رزق|حال|سفر)(?![ء-ي])");
final RegExp _SHIFA_PRON_RE = RegExp(
    r"(?<![ء-ي])(?:ال)?شفا(?:ء)?(?:ه|ها|هم|هما|ي|نا|ك|ئي)(?![ء-ي])");

const Map<String, String> _INT_MASDAR = {
  "شفاء": "الشفاء", "فداء": "الفداء", "فدو": "الفداء", "هدايه": "الهداية",
  "نجاح": "النجاح", "حفظ": "الحفظ", "شكر": "الشكر", "شكرا": "الشكر",
  "ستر": "الستر", "توفيق": "التوفيق", "كفاره": "الكفارة", "فرج": "الفرج",
  "نجاه": "النجاة"
};
const Set<String> _INT_MASDAR_BARE_OK = {
  "فداء", "فدو", "نجاح", "ستر", "توفيق", "فرج", "كفاره", "نجاه"
};
const Map<String, String> _INT_PHRASE_FIX = {
  "مباركه فيه": "المباركة فيه", "فك ضيقه": "فك الضيق", "فك ضيق": "فك الضيق",
  "سعه في الرزق": "سعة الرزق", "سعه فى الرزق": "سعة الرزق"
};
final RegExp _INT_DATIVE_TAIL = RegExp(r"^(?:ل(?:ي|ى|ه|ها|هم|هما|نا|ك)|ول\S*)$");
final RegExp _INT_TAYSEER_RE =
    RegExp(r"^تيسير\s+(?:ال)?(?:امور|امر)(?:ها|ه|هم|هما|ي|نا|ك)?(?:\s|$)");

const Map<(String, String), String> INTENT_PHRASES = {
  ("الصحه", "العافيه"): "الصحة والعافية"
};
final List<(List<String>, String, int)> DUA_INTENT_MAP = [
  (["شفاء", "يشفي", "شفا", "يشاف"], "الشفاء", 0),
  (["يحفظ", "حفظ"], "الحفظ", 1),
  (["ينجي", "نجاه"], "النجاة", 2),
  (["ينجح", "نجاح"], "النجاح", 2),
  (["يفك كرب", "فك الكرب", "يفرج عنها كرب", "يفرج عنه كرب", "يفرج كرب"], "فك الكرب", 2),
  (["يفرج هم", "تفريج الهم"], "تفريج الهم", 2),
  (["ييسر امر", "ييسر امور", "يسر امر", "تيسير امور"], "تيسير الأمور", 2),
  (["يهدي", "هدايه"], "الهداية", 2),
  (["يرزق", "رزق"], "زيادة الرزق", 3),
  (["يبارك", "بركه", "بارك"], "البركة", 3),
];

final RegExp ANIMAL_RE = RegExp(
    r"(?<![ء-ي])(خرفان|خراف|خروف|خاروف|ماعز|معزه|بقرتين|بقرتان|بقره|بقر|عجول|عجل)"
    r"(?:ين|ان)?(?![ء-ي])");
const Map<String, String> ANIMAL_CANON = {
  "خاروف": "خروف", "خروف": "خروف", "ماعز": "ماعز", "معزه": "ماعز",
  "بقره": "بقرة", "بقر": "بقرة", "عجل": "عجل", "عجول": "عجل",
  "بقرتين": "بقرة", "بقرتان": "بقرة", "خرفان": "خروف", "خراف": "خروف"
};
final RegExp ANIMAL_DUAL_RE = RegExp(
    r"(?<![ء-ي])(?:(?:خروف|خاروف|ماعز|عجل|بقر)(?:ين|ان)|بقرتين|بقرتان)(?![ء-ي])");
final RegExp PURPOSE_RE = RegExp(r"(?<![ء-ي])(صدقه|عقيقه|نذر)(?![ء-ي])");
const Map<String, String> PURPOSE_CANON = {
  "صدقه": "صدقة", "عقيقه": "عقيقة", "نذر": "نذر"
};
final RegExp PURPOSE_START_RE = RegExp(r"(?<![ء-ي])و?(صدقه|عقيقه|نذر)(?![ء-ي])");
const Map<String, String> PURPOSE_ALIAS = {
  "ندر": "نذر", "وندر": "نذر", "بندر": "نذر", "عقيقيه": "عقيقه",
  "عقيفه": "عقيقه", "عقبقه": "عقيقه", "عقيقى": "عقيقه"
};

const String _EAT_WORDS =
    "بالاطعام|بلاطعام|باطعام|بالطعام|الاطعام|الطعام|اطعام"
    "|بالافطار|بلافطار|بافطار"
    "|بالحبوب|بلحبوب|بحبوب|الحبوب";
final RegExp EAT_RE = RegExp(r"(?<![ء-ي])(?:بالاطعام|بلاطعام|باطعام|بالطعام|الاطعام|الطعام|اطعام|بالافطار|بلافطار|بافطار|بالحبوب|بلحبوب|بحبوب|الحبوب)(?![ء-ي])");
final RegExp EAT_WITH_PREFIX_RE = RegExp(
    r"(?<![ء-ي])مع\s+(?:بالاطعام|بلاطعام|باطعام|بالطعام|الاطعام|الطعام|اطعام|بالافطار|بلافطار|بافطار|بالحبوب|بلحبوب|بحبوب|الحبوب)(?![ء-ي])");
final RegExp EAT_WITH_RE = RegExp(
    r"(?<![ء-ي])(?:بالاطعام|بلاطعام|باطعام|بالطعام|الاطعام|الطعام|اطعام|بالافطار|بلافطار|بافطار|بالحبوب|بلحبوب|بحبوب|الحبوب)\s+(مع)(?![ء-ي])");
final RegExp ORG_RE = RegExp(r"امه\s*واحده");
final RegExp MARHOUM_RE =
    RegExp(r"(?<![ء-ي])و?(?:ال)?مرحوم(?:ين|ات|[هة])?(?![ء-ي])");
const Set<String> _MULTI_WORDS = {
  "اسرته", "اسرتها", "اسرتهم", "عائلته", "عائلتها", "اولاده",
  "اولادها", "ابنائه", "ابنائها", "اهله", "اهلها", "والديه",
  "والديها", "اخوته", "اخواته", "بيته", "بيتها", "بيتهم",
  "زوجاتهم", "ال"
};
const Set<String> _SINGLE_REL = {
  "زوجته", "زوجها", "اخوه", "اخته", "ابنه", "ابنته", "امه", "ابوه"
};
const Set<String> _NAMES_WAW = {
  "وليد", "وائل", "وسام", "وجدي", "وسيم", "وحيد", "وداد", "ورده",
  "وجيه", "وفيق", "ولاء", "وعد", "وفاء", "وسن", "وضحي", "وهبه"
};

final RegExp FILLER_RE = RegExp(r"(?<![ء-ي])(?:وفاءا?|فاء|صيام)(?![ء-ي])");
final RegExp URGENT_RE = RegExp(r"ضروري");
final RegExp INT_RE = RegExp(r"بن[يب][هك]");
final RegExp AN_TOKEN = RegExp(r"(?<!\S)عن(?=[\s/:.…،,؛]|$)");
final RegExp COOP_RE = RegExp(r"بالتعاون\s+مع");
final RegExp BIDN_RE =
    RegExp(r"ب[اأإ]ذن\s+الله(?:\s+تعال[يى])?|بفضل\s+(?:ربه|الله|ربنا)");
final RegExp FROM_RE = RegExp(r"(?<![ء-ي])مقدم(?:ه|ة|ين)?[ \t]+من(?![ء-ي])");
const String _ANON = "المتصدقه?|المتبرعه?|صاحب\\s+الصدقه";
final RegExp ANON_ONLY_RE =
    RegExp(r"^\s*(?:المتصدقه?|المتبرعه?|صاحب\s+الصدقه)\s*$");
final RegExp ANON_CLAUSE_RE = RegExp(
    r"^\s*(\S.*?)\s+عن\s+(المتصدقه?|المتبرعه?|صاحب\s+الصدقه)\s*[.،,]*\s*$");
final RegExp INTENT_SPLIT_RE = RegExp(r"[،,؛;+]+");
final RegExp CHILD_LABEL_RE = RegExp(
    r"^\s*(?:ال)?اسم(?![ء-ي])\s*"
    r"((?:الطفله?|المولود[ه]?|الابنه?|البنت|الولد)(?![ء-ي]))?"
    r"\s*[:：\-–]*\s*");

const Set<String> RELATION_WORDS = {
  "زوجته", "زوجها", "ابنائه", "ابنائها", "اولاده", "اولادها",
  "ابناءه", "و", "اسرته", "اسرتها", "عائلته", "عائلتها", "اهله",
  "اهلها", "بيته", "بيتها"
};
const Set<String> REL_PEOPLE = {
  "والديه", "والديها", "والده", "والدته", "والدها", "اخوه", "اخته",
  "اخواته", "اخوته", "ابنه", "ابنته", "جده", "جدته"
};
const List<String> DUA_STEMS = [
  "يذهب", "يفتح", "يفرج", "يكفي", "يوفق", "ينزل", "ييسر", "يصرف", "يدفع",
  "يقضي", "يهدي", "يشرح",
  "ربنا", "يبارك", "يحفظ", "ينبت", "يجعل", "يرزق", "يشفي", "يرحم",
  "يغفر", "يتقبل", "اللهم", "يارب", "بارك", "نباتا",
  "اسكن", "ارزق", "ارفع", "ارحم", "اغفر",
  "يدعو", "يسدد", "يسعد", "يصلح", "يمتع", "يجبر", "يتم", "يعطي", "يقر",
  "يزيح", "يمسح", "يحمل", "يوسع", "يجمع", "يرضي", "يديم", "يعافي", "يكتب",
  "شفاه", "شفاها", "شفاهم", "عافاه", "عافاها", "عافاهم",
  "حفظهم", "حفظها", "حفظه", "حفظك", "حفظنا", "حفظني", "واسرهم", "اسرهم",
];

const Map<String, String> KIN_PREFIX = {
  "ابناء": "أبناء", "اولاد": "أولاد", "بنات": "بنات",
  "ابن": "ابن", "ابنه": "ابنة", "بنت": "بنت", "زوجه": "زوجة",
  "زوج": "زوج", "احفاد": "أحفاد", "اخوه": "إخوة"
};

final RegExp _FAMILY_SPLIT_RE = RegExp(
    r"^(.+?)\s+(و(?:أسرته|اسرته|أسرتها|اسرتها|أهله|اهله|عائلته|عائلتها)"
    r"\s+(?:الطيبة|الطيبه|الطيبين|الطاهرة|الكريمة|الكريمين|الغالية))\s*$");
final RegExp _SPOUSE_SPLIT_RE = RegExp(
    r"^(.*?\S)\s+(و(?:زوجته|زوجها)\s+([^\sو/()0-9٠-٩]\S*"
    r"(?:\s+[^\sو/()0-9٠-٩]\S*){0,3}))\s*$");

const List<String> DUA_PHRASES = [
  "اهل القران", "نباتا حسنا", "رحمه واسعه", "فسيح جناته",
  "عليين", "جنات النعيم", "الفردوس"
];
const List<String> RAHMA_STARTS = [
  "رحمه الله", "رحمها الله", "رحمهم الله", "رحمهما الله", "رحم الله"
];
const Set<String> DUA_FIRST_WORDS = {
  "الله", "اللهم", "ربنا", "يارب", "اسال", "نسال", "ادعو", "توسلا", "تقبل",
  "بارك", "ان", "وان", "خليهم", "تيسير", "تفريج", "موكل", "لما",
};
const Set<String> DUA_PAST_VERBS = {
  "شفاه", "شفاها", "شفاهم", "شفاني", "حفظه", "حفظها", "حفظهم", "حفظك",
  "عافاه", "عافاها", "عافاهم", "رعاه", "رعاها", "رعاهم", "جزاه", "جزاها",
  "جزاهم", "بارك", "ايده", "ايدها", "ايدهم",
};
const Set<String> DUA_BA_WORDS = {
  "بتيسير", "بتفريج", "بالشفاء", "بشفاء", "بفك", "برفع", "بالتوفيق",
  "بالنجاح", "بالستر", "بالصحه", "بالعافيه", "بزياده", "بسعه", "ببركه",
  "بدفع", "بالهدايه", "بالفرج",
};
final RegExp _THANKS_RE = RegExp(
    r"^و?((?:ال)?(?:حمد|شكر)ا?)(?![ء-ي])\s+"
    r"(?:(و?(?:ال)?(?:حمد|شكر)ا?)(?![ء-ي])|لله|ع|علي|على|ل)(?![ء-ي])");
final RegExp _LINE_PUNCT = RegExp(r"[.,،؛:\-–—…]+");

const List<String> INTENT_LINE_PHRASES = [
  "صلاح الحال", "اصلاح الحال", "اصلاح ذات البين", "فك الكرب", "تفريج الكرب",
  "رفع البلاء", "دفع البلاء", "تيسير الامور", "تيسير الحال", "قضاء الحاجه",
  "سعه الرزق", "زياده الرزق", "الشفاء", "الفداء", "الشكر", "الستر",
  "الصحه", "العافيه", "البركه", "الهدايه", "التوفيق", "السداد", "النجاح",
];

const Set<String> SENT_WORDS = {
  "مع", "على", "في", "الى", "لانه", "لان", "اللي", "الذي", "التي",
  "ايضا", "حتى", "قد", "بمناسبه", "يمناسبه"
};
const Set<String> DETAIL_FIRST_WORDS = {
  "تاريخ", "بتاريخ", "مواليد", "ميلاد", "موعد", "لافطار", "افطار",
  "هديه", "ملاحظه", "الذكري", "ذكري"
};
const Set<String> PAYMENT_FIRST_WORDS = {
  "الدفع", "كاش", "فودافون", "انستاباي", "التحويل", "حواله"
};
const Set<String> REASON_FIRST_WORDS = {"شراء", "بناء", "تخرج"};
const Set<String> _PURPOSE_ONLY = {
  "نذر", "صدقه", "عقيقه", "فدو", "فداء", "اضحيه", "عن", "ب", "بنذر",
  "بصدقه", "بعقيقه"
};
const Set<String> PLACE_FIRST_WORDS = {
  "مركز", "قريه", "قرية", "مدينه", "محافظه", "منطقه", "شارع",
  "مديريه", "ناحيه", "عزبه"
};
const Set<String> GOVERNORATES = {
  "دقهليه", "الدقهليه", "القاهره", "الجيزه", "الاسكندريه", "الغربيه",
  "الشرقيه", "المنوفيه", "القليوبيه", "دمياط", "بورسعيد", "الاسماعيليه",
  "السويس", "البحيره", "الفيوم", "المنيا", "اسيوط", "سوهاج", "قنا",
  "الاقصر", "اسوان", "مطروح", "سيناء"
};
final RegExp EXEC_TAIL_RE =
    RegExp(r"\s+(?:تذبح|يذبح|تنفذ|ينفذ|للذبح)(?=\s|$).*$", dotAll: true);

const String MEMORY_FILE = "gender_by_name.json";
final RegExp RAHMA_RE = RegExp(r"\(?\s*(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله\s*\)?");
final RegExp RAHMA_PRON_RE = RegExp(
    r"(رحمه|رحمها|رحمهم|رحمهما)\s+الله\s*\)?\s*"
    r"(?:علي(هما|هم|ها|ه))?(?![ء-ي])");
final RegExp ALAYHA_RE = RegExp(r"(?<![ء-ي])علي(?:هما|هم|ها|ه)(?![ء-ي])");
const Map<String, String> _RAHMA_PRON_MAP = {
  "ه": "له", "ها": "لها", "هم": "لهم", "هما": "لهما"
};

final Map<String, String> _T2_FULL = {};
final Map<String, String> _T2_BARE = {};


void initT2() {
  if (_T2_FULL.isNotEmpty) return;
  for (final t in TITLE2_LIST) {
    _T2_FULL[norm(t)] = t;
  }
  for (final t in TITLE2_LIST) {
    final n = norm(t);
    if (const {
      "الدكتور", "الدكتوره", "المهندس", "المهندسه",
      "الاستاذ", "الاستاذه", "الكابتن",
      "المستشار", "المستشاره"
    }.contains(n)) {
      _T2_BARE[n.substring(2)] = t;
    }
  }
  _T2_FULL["الحج"] = "الحاج";
  _T2_FULL["الحجه"] = "الحاجة";
  for (final w in const ["بشمهندس", "باشمهندس"]) {
    _T2_FULL["ال$w"] = "المهندس";
    _T2_FULL["ال${w}ه"] = "المهندسة";
    _T2_BARE[w] = "المهندس";
    _T2_BARE["${w}ه"] = "المهندسة";
  }
  _T2_FULL["للطفل"] = "الطفل";
  _T2_FULL["للطفله"] = "الطفلة";
  _T2_FULL["الاطفال"] = "الأطفال";
  _T2_FULL["للاطفال"] = "الأطفال";
  _T2_FULL["اطفال"] = "الأطفال";
}

final List<List<String>> TITLE1_PATTERNS = () {
  final patterns = [
    ["صاحب", "الدين"],
    ["المغفور", "لهم"], ["المغفور", "لها"], ["المغفور", "له"],
    ["المغفور", "لهما"],
    ["المرحوم"], ["المرحومه"],
    ["الطيب", "بن", "الطيبين"], ["الطيب", "ابن", "الطيبين"],
    ["الطيبه", "بن", "الطيبين"], ["الطيبه", "بنت", "الطيبين"],
    ["الطيبه", "ابنه", "الطيبين"],
    ["الطيبه", "ابن", "الطيبين"], ["الطيب", "بنت", "الطيبين"],
    ["الطيب", "ابنه", "الطيبين"],
    ["الطيبه"], ["الطيب"],
    ["الشهيد"], ["الشهيده"], ["زوجه"],
    ["عريس", "الجنه", "ان", "شاء", "الله"], ["عريس", "الجنه"],
    ["عروس", "الجنه", "ان", "شاء", "الله"], ["عروس", "الجنه"],
    ["فقيد", "الشباب"], ["فقيد", "الشاب"],
    ["فقيده", "الشباب"], ["فقيده", "الشاب"],
    ["الغفور", "لهم"], ["الغفور", "لها"], ["الغفور", "له"],
    ["الغفور", "لهما"],
    ["اسره"], ["عائله"],
    ["الشيخ"], ["الشيخه"], ["السيده"],
    ["معلمه", "القران"], ["معلم", "القران"],
    ["شريكه", "الخير", "الطيبه"], ["شريك", "الخير", "الطيب"],
    ["شريكه", "الخير"], ["شريك", "الخير"],
  ];
  stableSort<List<String>>(patterns,
      (a, b) => b.length.compareTo(a.length));
  return patterns;
}();
const Map<String, String> TITLE1_CANON = {"زوجه": "زوجة"};
final RegExp GHALI_HEAD = RegExp(r"^ال(?:ام|اب|ابن|ابنه|بنت|اخ|اخت|زوجه|زوج|جده|جد)$");

final Set<String> KNOWN_TITLE_TOKENS = () {
  initT2();
  return Set<String>.from(_T2_FULL.keys)
    ..addAll(TITLE1_PATTERNS.map((p) => p[0]))
    ..addAll({"الام", "الابن", "الابنه"});
}();

const Set<String> FEM_TOKENS = {
  "لها", "الحاجه", "الاستاذه", "الدكتوره", "المهندسه", "الطفله",
  "الطيبه", "السيده", "الشهيده", "الغاليه", "الابنه", "الام", "البنت",
  "الشيخه", "المرحومه", "بنت", "عروس", "فقيده",
};
const Set<String> MALE_TOKENS = {
  "له", "الحاج", "الاستاذ", "الدكتور", "المهندس", "الكابتن", "الطفل",
  "الطيب", "السيد", "الشهيد", "الابن", "الاب", "الشيخ", "المرحوم",
  "الغالي", "عريس", "فقيد",
};
const Set<String> _PLURAL_T1_WORDS = {
  "لهم", "لهما", "ابناء", "اولاد", "بنات", "احفاد", "اخوه",
  "اهل", "اصحاب", "عائله", "اسره", "كلا", "جميع"
};

final RegExp DESC_T1_RE = RegExp(
    r"(?<![ء-ي])(?:عريس|عروس|فقيده?|(?:ال)?شهيده?|شريكه?\s+الخير)(?![ء-ي])");
const Set<String> OBJECT_T1_WORDS = {"سياره"};
final RegExp COMBINE_T1_RE = RegExp(r"^(?:ال)?(?:اخ|اخت|والد|والده)$");
const Set<String> REL_T1_WORDS = {
  "والد", "والده", "زوجه", "زوج", "ابن", "ابنه", "بنت", "اخ", "اخت", "ام", "اب",
  "جد", "جده", "عم", "عمه", "خال", "خاله", "منزل", "بيت", "اسره", "ابناء", "اولاد"
};
final RegExp DESC_FLAG_RE = RegExp(r"(?<![ء-ي])(?:عريس|عروس|فقيده?)(?![ء-ي])");
final RegExp DECEASED_T1_RE = RegExp(r"^(?:ال)?(?:مغفور|مرحوم)");
final RegExp SHAA_ALLAH_RE = RegExp(r"\s+ان\s+شاء\s+الله(?![ء-ي])");

final List<(RegExp, String?)> _T1_FIXES = [
  (RegExp(r"(?<![ء-ي])(الغفور)(\s+(?:له|لها|لهم|لهما))(?![ء-ي])"), "المغفور"),
  (RegExp(r"(?<![ء-ي])(الطيبه)(\s+(?:ابن|بن)\s+الطيبين)(?![ء-ي])"), "الطيب"),
  (RegExp(r"(?<![ء-ي])(الطيب)(\s+(?:بنت|ابنه)\s+الطيبين)(?![ء-ي])"), "الطيبة"),
  (RegExp(r"(?<![ء-ي])(فقيده?)(\s+)(الشاب)(?![ء-ي])"), null),
];

const Map<String, String> T1_REPLACE = {
  "امي الغاليه": "الأم الغالية", "ابي الغالي": "الأب الغالي",
  "ابني الغالي": "الابن الغالي", "المولده": "المولوده"
};

final RegExp TAYYIB_GROUP_RE = RegExp(
    r"^\s*الطيب(?:ين|ات|ان)"
    r"(?:\s+(?:ابناء|بن|ابن|بنات|بنت|اولاد)\s+الطيبين)?\s*$");
final RegExp MARHOUM_AND_RE = RegExp(
    r"(\s+)و(?=(?:ال)?(?:مرحوم[ه]?|مغفور\s+(?:له|لها|لهم|لهما))"
    r"(?![ء-ي]))");
final RegExp MARHOUM_HEAD_RE = RegExp(
    r"^\s*(?:ال)?(?:مرحوم[ه]?|مغفور\s+(?:له|لها|لهم|لهما))(?![ء-ي])\s*");
final RegExp ALAYHA_BEFORE_RAHMA_RE = RegExp(
    r"\(?\s*علي(?:ه|ها|هم|هما)\s+(?=(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله)");

final RegExp _SHUKR_START_RE =
    RegExp(r"(?<![ء-ي])(?:ال)?(?:شكر|حمد)ا?\s+لله(?![ء-ي])");

final RegExp RAHMA_SFX_RE =
    RegExp(r"\s+-\s+(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله\s*$");
const List<(String, String)> _DEC_KIND = [
  ("لهم", "pl"), ("لهما", "pl"), ("لها", "f"), ("له", "m")
];
final RegExp DEC_PLUS_T2_RE = RegExp(
    r"^((?:ال)?(?:مغفور|مرحوم)[ةه]?(?:\s+(?:لهم|لهما|لها|له))?)\s+"
    r"(السيد[ةه]?|الشيخ[ةه]?)$");
final RegExp _DESC_SPLIT_RE = RegExp(
    r"^((?:ال)?(?:مغفور|مرحوم)[ةه]?(?:\s+(?:لهم|لهما|لها|له))?)\s+"
    r"((?:فقيده?|عريس|عروس|شريكه?)\s+\S+.*)$");

const Set<String> SENTENCE_NAME_VERBS = {
  "يكون", "تكون", "يجعل", "يرزق", "يشفي", "يحفظ", "يبارك", "ييسر", "يفك",
  "يهدي", "يتمم", "ربنا", "اللهم"
};
const Set<String> START_DROP_WORDS = {
  "كبير", "صغير", "وكيره", "وكيل", "اقرن", "هديه", "لله", "عجل", "روح",
  "فدو", "وفدو", "ذكر", "فاء", "ونذر", "وشكر"
};
const List<List<String>> START_DROP_PHRASES = [
  ["في", "سيبل", "الله"], ["في", "سبيل", "الله"], ["وشكر", "لله"]
];
final RegExp _START_THANKS_RE = RegExp(r"^(?:ال)?شكرا?(?:\s+لله)?$");
final RegExp _START_KAFFARA_RE = RegExp(r"^(?:ال)?كفار[هة]$");

final RegExp _INT_REASON_LINE_RE = RegExp(
    r"^\s*(و?(?:فداء|فدو|فديه|بركه|ستر|حفظ|شفاء)(?:\s+و?(?:فداء|فدو|فديه|بركه|ستر|حفظ|شفاء))*)"
    r"(?:\s+(?:باذن الله|بإذن الله|ان شاء الله))?\s+عن\s+(.+)$");
const Map<String, String> _INT_REASON_CANON = {
  "فداء": "الفداء", "فدو": "الفداء", "فديه": "الفداء", "بركه": "البركة",
  "ستر": "الستر", "حفظ": "الحفظ", "شفاء": "الشفاء"
};

final RegExp GLUED_ANIMAL_PURPOSE_RE = RegExp(
    r"(?<![ء-ي])(خرفان|خراف|خروف|خاروف|ماعز|معزه|بقره|بقر|عجول|عجل)"
    r"(صدقه|عقيقه|نذر|فدو|فداء|وفاء)(?![ء-ي])");
final RegExp EAT_MIN_RE = RegExp(
    r"((?:بالاطعام|بلاطعام|باطعام|بالطعام|الاطعام|الطعام|اطعام|بالافطار|بلافطار|بافطار|بالحبوب|بلحبوب|بحبوب|الحبوب))\s+من\s*$");

final RegExp _LATE_TAIL_RE = RegExp(r"(?<![ء-ي])عن(?:ه|ها|هم|هما)?(?![ء-ي])");

final RegExp _URGENT_CLEAN =
    RegExp(r"ضرور[يى](?:\s+(?:غدا|اليوم|جدا|بكره|بكرة))?");

const Map<String, String> DUALS = {"خروف": "خروفان", "ماعز": "ماعزان", "بقرة": "بقرتان"};
const Map<String, String> PLURALS = {"خروف": "خراف", "ماعز": "ماعز", "بقرة": "أبقار"};

const String CONTACT_LABEL = "للتواصل واتس";
const List<String> PHONES = ["01000374776", "01030542544"];
const List<String> PHONES_NOOR_ELBOKHARY = ["01559881414"];
const String CATEGORY_NOOR_KEYWORD = "نور البخاري";
const List<String> PHONES_QAWAFEL = ["01096795555"];
const String COOP_QAWAFEL_KEYWORD = "قوافل الخير";
const String CATEGORY_QAWAFEL_KEYWORD = "ش/ايهاب";
const String ORG_NAME = "مؤسسة أمة واحدة";
const String ORG_NAME_NOOR = "مؤسسة نور البخاري";
const String COOP_LABEL = "بالتعاون مع:";
const String NOTES_EMOJI = "🤲 ";
const String MARTYR_SUFFIX = " بإذن الله";
const String TITLE2_SEPARATOR = "/ ";

const Set<String> DATIVE_PRON = {"له", "لها", "لهم", "لهما", "لي", "لك", "لنا"};

final List<String> _FEMALE_SEED = """ابتسام اجلال ازهار اسراء اسماء الاء الهام امال اماني امل امنيه اميره امينه انتصار ايمان ايناس
ايه اية بسمه بسنت بشري بدريه تبارك تقي تهاني ثريا ثناء جميله جني جيهان حبيبه حسناء حنان حنين حياه خديجه خلود
داليا دعاء دنيا ديانا رابعه رانيا رحمه رزان رشا رضوي رنا رودينا روضه ريم ريهام زبيده زهره زينب ساره سارة سالي
ساميه سحر سعاد سعديه سلمي سلوي سمر سميه سميره سميحه سناء سهام سهي سهير سوسن شروق شهد شيرين شيماء صباح صفاء
صفيه ضحي عائشه عبير عزه عفاف علا علياء غاده غزل فاطمه فايزه فريده فيفي قمر كريمه كوثر لبني لمي لما لميس لينا
ليلي ليان ماجده ماريه مني منه منال مها مروه مريم مرفت ملكه منار ميار ميادة ميرنا مي ناديه نادين ناهد نجلاء
نجوي ندي نرمين نشوي نعمه نعمات نهله نهي نورا نورهان نيفين نيره هاجر هاله هبه هدي هدير هنا هند هيام هويدا وداد
وردة وفاء ولاء ياسمين يمني يسرا اروي ارويه امنية رقيه رقية سجي سديم سندس شذي شهيره شمس صبا عهد غدير فرح فداء
فريال لجين لارا لانا مايا مودة ميرفت نانسي نسمه نسمة نسرين هالة همس وسام""".split(RegExp(r"\s+"));
final List<String> _MALE_SEED = """محمد احمد محمود مصطفي علي عمر عثمان ابراهيم اسماعيل اسلام ياسين يوسف يحيي زياد كريم خالد حسن حسين
سعد سعيد سيد صلاح طارق عادل عاطف عصام عماد عمرو عوض فتحي فؤاد فارس فهد قاسم ماجد مازن مالك مجدي مدحت مراد
مروان مسعد معتز مؤمن مهند مهدي موسي نبيل نصر نظير هادي هاني هشام هيثم وائل وليد ياسر يونس ادهم اسامه اشرف
ايمن ايهاب بدر بلال بهاء تامر تميم توفيق ثروت جمال جمعه حازم حامد حاتم حسام حمدي حمزه رامي رجب رمضان رياض
زكريا سامح سامي سليم سليمان شادي شريف شعبان صبحي طه عزت علاء عمار غانم فاروق كمال لؤي متولي مجاهد محسن مختار
مصباح منصور منير ناصر نادر وجدي ادم آدم اياد ايهم باسل باسم بشير جاسر جلال جهاد حبيب حذيفه خليل
داود دياب رائد رفعت رافت سفيان سراج سلطان سيف شهاب صابر صالح صفوت ضياءالدين طلحه عامر عباس عبدالله عبدالرحمن
عبدالعزيز عبدالكريم عبدالمجيد عبدالمنعم عدنان عرفه عزيز عطيه علوي عيسي غريب فادي فرج فيصل قطب لطفي ماهر
مبارك محب مرتضي معاذ مكرم ممدوح منذر موافي نجيب هلال همام وسيم يزن يعقوب يسري"""
    .split(RegExp(r"\s+"));

// القواعد المحمّلة من lists.json (تملأها طبقة التخزين)
Map<String, dynamic> RULES = <String, dynamic>{};


// ---------- أكواد الوكلاء + الأرقام والمتعاون الافتراضيين (مدمجة) ----------
const String ARAFA_AGENT_CODE = "عرفة";
const String COOP_QAWAFEL_FULL = 'جروب "قوافل الخير"';

class AgentDefault {
  final String code;
  final List<String> phones;
  final String coop;
  const AgentDefault(this.code, [this.phones = const [], this.coop = ""]);
}

