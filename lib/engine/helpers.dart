part of state;

// ---------------------------------------------------------------------
// Python-semantics helpers: regex, slicing, strings, numbers
// ---------------------------------------------------------------------

/// Python re.search -> first match anywhere
RegExpMatch? reSearch(RegExp rx, String s) => rx.firstMatch(s);

/// Python re.match -> match anchored at start
RegExpMatch? reMatch(RegExp rx, String s) => rx.matchAsPrefix(s) as RegExpMatch?;

/// Python re.fullmatch
RegExpMatch? reFullmatch(RegExp rx, String s) {
  final m = rx.matchAsPrefix(s) as RegExpMatch?;
  return (m != null && m.end == s.length) ? m : null;
}

/// Python re.sub (count=0 means all)
String reSub(RegExp rx, String s, String Function(RegExpMatch) repl,
    {int count = 0}) {
  final matches = rx.allMatches(s).toList();
  if (matches.isEmpty) return s;
  final buf = StringBuffer();
  var last = 0, done = 0;
  for (final m in matches) {
    if (count > 0 && done >= count) break;
    buf.write(s.substring(last, m.start));
    buf.write(repl(m));
    last = m.end;
    done++;
  }
  buf.write(s.substring(last));
  return buf.toString();
}

/// Python re.sub with plain replacement; \1 style converted to $1 by caller.
String reSubPlain(RegExp rx, String s, String repl, {int count = 0}) {
  final dartRepl = repl.replaceAllMapped(
      RegExp(r"\\(\d)"), (m) => "\$${m.group(1)}");
  return reSub(rx, s, (m) {
    var r = dartRepl;
    for (var i = m.groupCount; i >= 1; i--) {
      r = r.replaceAll("\$$i", m.group(i) ?? "");
    }
    return r;
  }, count: count);
}

/// Python re.subn
(List<String>, int) reSubn(RegExp rx, String s, String repl) {
  final matches = rx.allMatches(s).toList();
  final out = reSubPlain(rx, s, repl);
  return ([out], matches.length);
}

/// Group span via sequential scan inside the overall match.
/// Groups appear left-to-right for the patterns used here.
(int, int) groupSpan(RegExpMatch m, int g) {
  final text = m.group(g);
  if (text == null) return (-1, -1);
  var cursor = m.start;
  for (var i = 1; i < g; i++) {
    final prev = m.group(i);
    if (prev == null) continue;
    final idx = m.input.indexOf(prev, cursor);
    if (idx >= 0 && idx + prev.length <= m.end) {
      cursor = idx + prev.length;
    }
  }
  var idx = m.input.indexOf(text, cursor);
  if (idx < 0 || idx + text.length > m.end) {
    idx = m.input.indexOf(text, m.start);
  }
  if (idx < 0 || idx + text.length > m.end) return (-1, -1);
  return (idx, idx + text.length);
}

(int, int) namedSpan(RegExpMatch m, String name) {
  final idx = m.groupNames.toList().indexOf(name);
  if (idx < 0) return (-1, -1);
  // group numbers follow declaration order of ALL groups in the pattern
  // so we map the named group to its positional index by counting.
  // Dart doesn't expose name->index; we reconstruct from the pattern is
  // unreliable, so callers pass positional index via groupSpan instead.
  return (-1, -1);
}

/// Python str slice with clamping + negative indices
String sl(String s, int a, [int? b]) {
  final n = s.length;
  var i = a < 0 ? n + a : a;
  var j = b == null ? n : (b < 0 ? n + b : b);
  if (i < 0) i = 0;
  if (j > n) j = n;
  if (j < 0) j = 0;
  if (i > j) i = j;
  return s.substring(i, j);
}

/// Python list slice
List<T> ll<T>(List<T> xs, int a, [int? b]) {
  final n = xs.length;
  var i = a < 0 ? n + a : a;
  var j = b == null ? n : (b < 0 ? n + b : b);
  if (i < 0) i = 0;
  if (j > n) j = n;
  if (j < 0) j = 0;
  if (i > j) i = j;
  return xs.sublist(i, j);
}

/// Python "".split() — whitespace run split, empties dropped
List<String> ws(String s) {
  final t = s.trim();
  if (t.isEmpty) return <String>[];
  return t.split(RegExp(r"\s+"));
}

/// Python s.split(sep) for a single-char/literal sep keeping empties
List<String> splitKeep(String s, String sep) => s.split(sep);

/// Python str.strip(chars)
String stripChars(String s, String chars) {
  var i = 0, j = s.length;
  while (i < j && chars.contains(s[i])) {
    i++;
  }
  while (j > i && chars.contains(s[j - 1])) {
    j--;
  }
  return s.substring(i, j);
}

String lstripChars(String s, String chars) {
  var i = 0;
  while (i < s.length && chars.contains(s[i])) {
    i++;
  }
  return s.substring(i);
}

/// Python str.translate with single-char map
String translateChars(String s, Map<String, String> map) {
  final buf = StringBuffer();
  for (final ch in s.split('')) {
    buf.write(map[ch] ?? ch);
  }
  return buf.toString();
}

/// Python int() — accepts Arabic-Indic digits; throws on bad input
int pyInt(String s) {
  var t = s.trim();
  final buf = StringBuffer();
  for (final ch in t.split('')) {
    final code = ch.codeUnitAt(0);
    if (code >= 0x0660 && code <= 0x0669) {
      buf.write(String.fromCharCode(0x30 + code - 0x0660));
    } else if (code >= 0x06F0 && code <= 0x06F9) {
      buf.write(String.fromCharCode(0x30 + code - 0x06F0));
    } else {
      buf.write(ch);
    }
  }
  t = buf.toString();
  return int.parse(t);
}

int safeInt(Object? value, [int default_ = 0]) {
  try {
    return pyInt(value.toString().trim());
  } catch (_) {
    return default_;
  }
}

bool startsWithAny(String s, Iterable<String> prefixes) {
  for (final p in prefixes) {
    if (s.startsWith(p)) return true;
  }
  return false;
}

bool endsWithAny(String s, Iterable<String> suffixes) {
  for (final p in suffixes) {
    if (s.endsWith(p)) return true;
  }
  return false;
}

/// Stable sort (Python sorted is stable; Dart's is not)
void stableSort<T>(List<T> xs, int Function(T, T) cmp) {
  final decorated = <(int, T)>[];
  for (var i = 0; i < xs.length; i++) {
    decorated.add((i, xs[i]));
  }
  decorated.sort((a, b) {
    final c = cmp(a.$2, b.$2);
    return c != 0 ? c : a.$1.compareTo(b.$1);
  });
  for (var i = 0; i < xs.length; i++) {
    xs[i] = decorated[i].$2;
  }
}

/// Ordered unique (dict.fromkeys)
List<T> orderedUnique<T>(Iterable<T> xs) {
  final seen = <T>{};
  final out = <T>[];
  for (final x in xs) {
    if (seen.add(x)) out.add(x);
  }
  return out;
}

// Dynamic record access helpers
String str_(Object? v, [String def = ""]) => v == null ? def : v.toString();

// التمييز بيتبع النوع: الدكتور -> الدكتورة (نفس جدول الكور)
const Map<String, String> kTitleFemOf = {
  "الدكتور": "الدكتورة",
  "الأستاذ": "الأستاذة",
  "المهندس": "المهندسة",
  "الحاج": "الحاجة",
  "المستشار": "المستشارة",
  "الطفل": "الطفلة",
};
final Map<String, String> kTitleMaleOf = {
  for (final e in kTitleFemOf.entries) e.value: e.key,
};

/// لاحقة الترحم بعد الاسم: « - رحمه الله» / « - رحمها الله».
/// بتتبع النوع الحالي، مش النوع اللي اتخمّن وقت التحليل.
final RegExp kRahmaSuffixRe =
    RegExp(r'\s+-\s+(?:رحمه|رحمها)\s+الله\s*$');

/// الاسم بلاحقة الترحم حسب النوع (الاسم اللي ملهوش لاحقة بيرجع زي ما هو).
String nameWithRahma(String name, String gender) {
  if (!kRahmaSuffixRe.hasMatch(name)) return name;
  final base = name.replaceFirst(kRahmaSuffixRe, '').trimRight();
  return '$base - ${gender == 'أنثى' ? 'رحمها الله' : 'رحمه الله'}';
}

/// «المغفور له» / «المغفور لها» حسب النوع. المثنى والجمع (لهما/لهم) بيفضلوا زي ما هم.
String matchDeceasedTitle(String title, String gender) {
  final m = RegExp(r'^(.*المغفور)\s+(له|لها)(\s+بإذن\s+الله.*)?$')
      .firstMatch(title.trim());
  if (m == null) return title;
  final tail = m.group(3) ?? '';
  return '${m.group(1)} ${gender == 'أنثى' ? 'لها' : 'له'}$tail';
}

/// كل كلام المتبرع اللي بيعتمد على النوع بيتظبط مرة واحدة:
/// الترحم بعد الاسم + اللقب الأول (المغفور له/لها) + التمييز (الحاج/الحاجة).
void applyDonorGenderTexts(Map<String, dynamic> d, String gender,
    [Map<String, dynamic>? record]) {
  d['gender'] = gender;
  // اللقب بقى على مستوى السجل، فبيتظبط هناك (لو السجل اتبعت معانا).
  if (record != null) {
    final t1 = str_(record['title']).trim();
    if (t1.isNotEmpty) record['title'] = matchDeceasedTitle(t1, gender);
  }
  final t2 = str_(d['profession']).trim();
  if (t2.isNotEmpty) d['profession'] = matchTitleGender(t2, gender);
  final nm = str_(d['name']);
  if (nm.isNotEmpty) d['name'] = nameWithRahma(nm, gender);
}

String matchTitleGender(String title, String gender) {
  final v = title.trim();
  if (v.isEmpty) return title;
  if (gender == "أنثى") return kTitleFemOf[v] ?? title;
  if (gender == "ذكر") return kTitleMaleOf[v] ?? title;
  return title;
}
List<dynamic> lst_(Object? v) => v is List ? v : <dynamic>[];
Map<String, dynamic> map_(Object? v) =>
    v is Map<String, dynamic> ? v : <String, dynamic>{};

List<Map<String, dynamic>> donorList(Map<String, dynamic> record) =>
    lst_(record["donors"]).map((d) => map_(d)).toList();

String reversedStr(String s) => s.split('').reversed.join();

/// count of regex matches
int countMatches(RegExp rx, String s) => rx.allMatches(s).length;


// ---------------------------------------------------------------------
// التطبيع والمقارنة (كانت في ملفات التحليل، لازمة للتخزين والعرض)
// ---------------------------------------------------------------------

final Map<String, String> _normCache = {};

String norm(String s) {
  final cached = _normCache[s];
  if (cached != null) return cached;
  final out = translateChars(s, _NORM_MAP);
  if (_normCache.length > 20000) _normCache.clear();
  _normCache[s] = out;
  return out;
}

String _cmp(String s) => ws(norm(s.replaceAll(_STRIP_CHARS, ""))).join(" ");

int _rulesVersion = 0;
