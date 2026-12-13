part of state;

// ---------------------------------------------------------------------
// البيانات الثابتة (engine data) — ported verbatim from donor_patched8
// ---------------------------------------------------------------------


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

const bool SACRIFICES_FORMAT = true;


final RegExp _STRIP_CHARS = RegExp(
    "[\u064B-\u065F\u0670\u0640\u200e\u200f\u202a-\u202e\u2066-\u2069\ufeff]");
const Map<String, String> _NORM_MAP = {
  "أ": "ا", "إ": "ا", "آ": "ا", "ة": "ه", "ى": "ي", "_": " ",
  "ھ": "ه", "ہ": "ه", "ۃ": "ه", "ک": "ك", "ی": "ي", "ې": "ي",
};


const String MEMORY_FILE = "gender_by_name.json";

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


// القواعد المحمّلة من lists.json (تملأها طبقة التخزين)
Map<String, dynamic> RULES = <String, dynamic>{};


class AgentDefault {
  final String code;
  final List<String> phones;
  final String coop;
  const AgentDefault(this.code, [this.phones = const [], this.coop = ""]);
}

