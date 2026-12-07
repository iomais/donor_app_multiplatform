part of engine;

// ---------------------------------------------------------------------
// التصحيحات (corrections) — ContextVar replaced by a global slot
// ---------------------------------------------------------------------

final List<List<String>> CORRECTIONS = [];
List<List<String>>? _activeCorrections;

List<List<String>> _currentCorrections() => _activeCorrections ?? CORRECTIONS;

T isolatedCorrections<T>(T Function() func) {
  if (_activeCorrections != null) return func();
  final local = <List<String>>[];
  final prev = _activeCorrections;
  _activeCorrections = local;
  try {
    return func();
  } finally {
    _activeCorrections = prev;
  }
}

void addCorrection(String field, String old, String new_) {
  _currentCorrections().add([field, old, new_]);
}

void logFix(String field, String? old, String? new_, {String? kind}) {
  final o = (old ?? "").trim(), n = (new_ ?? "").trim();
  if (o.isNotEmpty && n.isNotEmpty && o != n) {
    _currentCorrections().add(
        kind == null ? [field, o, n] : [field, o, n, kind]);
  }
}

void addFlag(List<String> flags, String message) {
  flags.add(message);
}

List<String> correctionFlags() {
  final out = <String>[];
  final seen = <String>{};
  for (final f in _currentCorrections()) {
    final key = f.join("");
    if (seen.contains(key)) continue;
    seen.add(key);
    final field = f[0], old = f[1];
    if (field == "__note__") {
      out.add(old);
      continue;
    }
    if (field == "__drop__") {
      out.add('اتشالت كلمة "$old" من سطر المتبرع "${f[2]}" واتضافت '
          'عبارة الترحم بعد الاسم - راجعها');
      continue;
    }
    // التحويلات (زي "الطيب بن الطيبين" -> "الطيب") مش تصحيح إملائي
    if (f.length > 3 && f[3] == "تحويل") {
      out.add('تحويل في $field: "$old" اتحولت إلى "${f[2]}"');
      continue;
    }
    out.add('تصحيح إملائي في $field: "$old" اتصحح إلى "${f[2]}"');
  }
  return out;
}

// ---------------------------------------------------------------------
// أدوات التطبيع
// ---------------------------------------------------------------------

final Map<String, String> PERSIAN_FIXED = {};
const String _WORD_PUNCT = ".,،:;()-؛…\"'";

void logPersian(String? text, String field) {
  for (var w in ws(text ?? "")) {
    final k = stripChars(w, _WORD_PUNCT);
    if (PERSIAN_FIXED.containsKey(k)) {
      logFix(field, PERSIAN_FIXED[k], k);
    }
  }
}

String fixNameWord(String w) {
  String new_;
  if (reMatch(ABDULLAH_TYPO_RE, norm(w)) != null) {
    new_ = "عبدالله";
  } else {
    new_ = NAME_TYPO_FIXES[w] ?? w;
  }
  logFix("الاسم", w, new_);
  return new_;
}

String fixIbnSpelling(String name) {
  final toks = ws(name);
  for (var i = 0; i < toks.length; i++) {
    final w = toks[i];
    final bare = stripChars(w, ".,،:;-()");
    String? newW;
    if (i == 0 && (norm(bare) == "بن" || norm(bare) == "ابن") && bare != "ابن") {
      newW = w.replaceAll(bare, "ابن");
    } else if (i > 0 && (bare == "إبن" || bare == "أبن")) {
      newW = w.replaceAll(bare, "ابن");
    } else {
      continue;
    }
    logFix("الاسم", bare, "ابن");
    toks[i] = newW;
  }
  return toks.join(" ");
}

final Map<String, String> _normCache = {};

String norm(String s) {
  final cached = _normCache[s];
  if (cached != null) return cached;
  final out = translateChars(s, _NORM_MAP);
  if (_normCache.length > 20000) _normCache.clear();
  _normCache[s] = out;
  return out;
}

(String, List<String>) removeNorm(String text, RegExp rx) {
  final nt = norm(text);
  final out = StringBuffer();
  final found = <String>[];
  var last = 0;
  for (final m in rx.allMatches(nt)) {
    out.write(sl(text, last, m.start));
    out.write(" ");
    found.add(sl(text, m.start, m.end));
    last = m.end;
  }
  out.write(sl(text, last));
  return (out.toString(), found);
}

String eatWithToAn(String s) {
  var matches = EAT_WITH_PREFIX_RE.allMatches(norm(s)).toList();
  for (final m in matches.reversed) {
    s = sl(s, 0, m.start) + "بالاطعام" + sl(s, m.end);
  }
  matches = EAT_WITH_RE.allMatches(norm(s)).toList();
  for (final m in matches.reversed) {
    final span = groupSpan(m, 1);
    if (span.$1 < 0) continue;
    s = sl(s, 0, span.$1) + "عن" + sl(s, span.$2);
  }
  return s;
}

String cleanText(String s) {
  rememberOriginalLines(s);
  s = s.replaceAll(_STRIP_CHARS, "").replaceAll(" ", " ");
  s = s.replaceAll("\r\n", "\n").replaceAll("\r", "\n");
  s = s.replaceAll("*", "");
  PERSIAN_FIXED.clear();
  for (final w in ws(s)) {
    final f = translateChars(w, _FIX_CHARS);
    if (f != w) {
      PERSIAN_FIXED[stripChars(f, _WORD_PUNCT)] = stripChars(w, _WORD_PUNCT);
    }
  }
  s = translateChars(s, _FIX_CHARS);
  s = s.replaceAll(FROM_RE, "عن");
  return eatWithToAn(s);
}

// ---------------------------------------------------------------------
// الألقاب المختصرة / توافق اللقب
// ---------------------------------------------------------------------

String expandAbbrTitles(String text) {
  final found = <String>[];
  while (true) {
    final m = reMatch(ABBR_TITLE_RE, text);
    if (m == null) break;
    found.add(ABBR_TITLES[m.group(1) ?? m.group(2)]!);
    text = sl(text, m.end);
  }
  return found.isNotEmpty ? "${found.join(" ")} / $text" : text;
}

String matchTitleGender(String title2, String gender) {
  final table = gender == "أنثى" ? FEM_TITLE : MALE_TITLE;
  return ws(title2).map((w) => table[w] ?? w).join(" ");
}

// ---------------------------------------------------------------------
// النية
// ---------------------------------------------------------------------

String fixIntention(String t) {
  t = t.replaceAll(_SHIFA_PRON_RE, "الشفاء");
  t = reSub(_TAYSEER_RE, t, (m) => "تيسير ال${m.group(1)}");
  const pronNoun = ["الصحة", "الرزق", "العمر", "الحياة"];
  t = reSub(_PRON_NOUN_RE, t, (m) {
    for (var i = 1; i <= 4; i++) {
      if (m.group(i) != null) return pronNoun[i - 1];
    }
    return m.group(0)!;
  });
  t = ws(t).map((w) => INT_WORD_FIX[w] ?? w).join(" ");
  return t == "رجوع بالسلامة" ? "الرجوع بالسلامة" : t;
}

bool _isIntWord(String w) {
  final n = stripChars(norm(w), ".,،:;-()");
  if (n.isEmpty) return false;
  final bare = n.startsWith("ال") && n.length > 3 ? sl(n, 2) : n;
  return _INT_MASDAR.containsKey(bare) ||
      INTENT_START_WORDS.contains(n) ||
      INTENT_START_WORDS.contains(bare) ||
      _INT_PHRASE_FIX.containsKey(bare) ||
      const {"حمد", "شكر", "صحه", "عافيه", "فك", "دفع", "رفع", "رد"}.contains(bare);
}

(String, String) canonIntentionItem(String item, {bool first = true}) {
  var t = stripChars(ws(item).join(" "), " .,،:;-");
  var toks = ws(t);
  if (toks.isNotEmpty && (norm(toks[0]) == "بنيه" || norm(toks[0]) == "بنيت")) {
    toks = toks.sublist(1);
  }
  t = toks.join(" ");
  t = reSubPlain(RegExp(r"\s+لكل\s+من$"), t, "");
  final n = ws(t).map(norm).join(" ");
  if (n.isEmpty) return (t, "");
  final masdar = Map<String, String>.from(_INT_MASDAR);
  final rulesMasdar = RULES["intention_masdar"];
  if (rulesMasdar is Map) {
    rulesMasdar.forEach((k, v) => masdar[norm(k.toString())] = v.toString());
  }
  if (_INT_PHRASE_FIX.containsKey(n)) return (_INT_PHRASE_FIX[n]!, "");
  if (reFullmatch(RegExp(r"(?:فدو|فداء)\s+للشفاء"), n) != null) {
    return ("الفداء والشفاء", "");
  }
  if (first &&
      reMatch(RegExp(r"^(?:ال)?شكرا?\s+لله\s+(?:علي|على)\s+\S"), n) != null) {
    return ("الشكر", t);
  }
  if (reMatch(_INT_TAYSEER_RE, n) != null) return ("تيسير الأمور", "");
  final nt = ws(n);
  final head =
      nt[0].startsWith("ال") && masdar.containsKey(sl(nt[0], 2)) ? sl(nt[0], 2) : nt[0];
  if (masdar.containsKey(head)) {
    final rest = nt.sublist(1);
    if (rest.isEmpty) {
      if (nt[0].startsWith("ال") || !_INT_MASDAR_BARE_OK.contains(head)) {
        return (t, "");
      }
      return (masdar[head]!, "");
    }
    if (reMatch(_INT_DATIVE_TAIL, rest[0]) != null) {
      final tks = ws(t);
      return (
        nt[0].startsWith("ال") ? tks[0] : masdar[head]!,
        tks.sublist(1).join(" ")
      );
    }
    if (REASON_FIRST_WORDS.contains(rest[0])) {
      return (masdar[head]!, ws(t).sublist(1).join(" "));
    }
  }
  final mo = RegExp(r"\s+(?:لله\s+)?(?:علي|على)\s+(?=\S)").firstMatch(t);
  if (mo != null) {
    final h = sl(t, 0, mo.start).trim();
    final r = sl(t, mo.end).trim();
    final r0 = r.isNotEmpty ? ws(r)[0] : "";
    if (h.isNotEmpty && _isIntWord(ws(h)[0]) && !_isIntWord(r0)) {
      return (h, "");
    }
  }
  if (t.endsWith(" لله")) {
    return (sl(t, 0, t.length - 4).trim(), "لله");
  }
  return (t, "");
}

List<String> pickDuaIntentions(String textN) {
  textN = reSubPlain(
      RegExp(r"(?:يرزق|رزق)\S*\s+(?:ال)?(?:صحه|عافيه)"), textN, " ");
  final found = <(int, int, String)>[];
  for (var idx = 0; idx < DUA_INTENT_MAP.length; idx++) {
    final entry = DUA_INTENT_MAP[idx];
    final keys = entry.$1, lab = entry.$2, tier = entry.$3;
    final pos = <int>[];
    for (final k in keys) {
      final p = textN.indexOf(k);
      if (p >= 0) pos.add(p);
    }
    if (pos.isNotEmpty) {
      pos.sort();
      found.add((tier, tier == 2 ? pos.first : idx, lab));
    }
  }
  stableSort<(int, int, String)>(found, (a, b) {
    var c = a.$1.compareTo(b.$1);
    if (c != 0) return c;
    c = a.$2.compareTo(b.$2);
    if (c != 0) return c;
    return a.$3.compareTo(b.$3);
  });
  return found.map((f) => f.$3).toList();
}

// ---------------------------------------------------------------------
// أسماء / أشخاص متعددون
// ---------------------------------------------------------------------

bool _edit1(String a, String b) {
  if (a == b) return false;
  if ((a.length - b.length).abs() > 1) return false;
  if (a.length == b.length) {
    var diff = 0;
    for (var i = 0; i < a.length; i++) {
      if (a[i] != b[i]) diff++;
    }
    return diff == 1;
  }
  final s_ = a.length < b.length ? a : b;
  final l_ = a.length < b.length ? b : a;
  for (var i = 0; i < l_.length; i++) {
    if (l_.substring(0, i) + l_.substring(i + 1) == s_) return true;
  }
  return false;
}

String fuzzyPurpose(String token) {
  final t = stripChars(norm(token), ".,،:;()-*");
  if (PURPOSE_ALIAS.containsKey(t)) return PURPOSE_CANON[PURPOSE_ALIAS[t]]!;
  for (final canon in const ["عقيقه", "صدقه"]) {
    if (t.length >= 5 && _edit1(t, canon)) return PURPOSE_CANON[canon]!;
  }
  return "";
}

bool isMultiPerson(String name, {bool relations = true}) {
  final toks = ws(norm(name));
  for (var i = 0; i < toks.length; i++) {
    final t = toks[i];
    final base = t.startsWith("و") && t.length > 3 ? sl(t, 1) : t;
    if (_MULTI_WORDS.contains(t) ||
        _MULTI_WORDS.contains(base) ||
        (base != t && _SINGLE_REL.contains(base))) {
      if (relations) return true;
      continue;
    }
    if (t == "و") return true;
    if (i > 0 &&
        t.startsWith("و") &&
        t.length >= 3 &&
        !NOT_CONJ_WORDS.contains(t) &&
        !_NAMES_WAW.contains(t)) {
      return true;
    }
  }
  return false;
}

String rahimSuffix(String kind, String name) {
  if (kind == "pl" || isMultiPerson(name)) return "رحمهم الله";
  return kind == "f" ? "رحمها الله" : "رحمه الله";
}

String childHint(String who) {
  if (who.isEmpty) return "";
  return (who.endsWith("ه") || who == "البنت") ? "أنثى" : "ذكر";
}

(String, int) kinTitle(List<String> tokens) {
  if (tokens.length < 2) return ("", 0);
  initT2();
  final k = stripChars(norm(tokens[0]), ".,،:;-()");
  final nxt = stripChars(norm(tokens[1]), ".,،:;-()");
  if (KIN_PREFIX.containsKey(k) &&
      (_T2_FULL.containsKey(nxt) || _T2_BARE.containsKey(nxt))) {
    final word2 = _T2_FULL[nxt] ?? _T2_BARE[nxt]!;
    return ("${KIN_PREFIX[k]} $word2", 2);
  }
  return ("", 0);
}

List<String> splitSpousePart(String part) {
  final m = reMatch(_SPOUSE_SPLIT_RE, part.trim());
  if (m == null) return [part];
  final toks = ws(norm(m.group(3)!));
  if (toks.length < 2) return [part];
  final bad = <String>{
    ...RELATION_WORDS, ...REL_PEOPLE, "رحمها", "رحمه", "رحمهم", "الله",
    "عليها", "عليه", "حفظها", "حفظه", "شفاها", "شفاه", "الحاجه", "الحاج"
  };
  for (final t in toks) {
    if (bad.contains(t) ||
        (t.startsWith("و") && RELATION_WORDS.contains(sl(t, 1))) ||
        startsWithAny(t, DUA_STEMS)) {
      return [part];
    }
  }
  if (ws(m.group(1)!).isEmpty ||
      reSearch(RegExp(r"[ء-ي]{2,}"), m.group(1)!) == null) {
    return [part];
  }
  return [m.group(1)!, m.group(2)!];
}

(String, String) splitDuaTail(String text) {
  final toks = ws(text);
  for (var i = 1; i < toks.length; i++) {
    final n = lstripChars(norm(toks[i].replaceAll(_STRIP_CHARS, "")), ".…،, ");
    final t = n.startsWith("و") && n.length > 3 ? sl(n, 1) : n;
    final nextN = i + 1 < toks.length
        ? lstripChars(norm(toks[i + 1].replaceAll(_STRIP_CHARS, "")), ".…،, ")
        : "";
    final nextT =
        nextN.startsWith("و") && nextN.length > 3 ? sl(nextN, 1) : nextN;
    final startsDuaAfterIn = (t == "ان" || t == "وان") &&
        (startsWithAny(nextT, DUA_STEMS) || DUA_FIRST_WORDS.contains(nextT));
    if (startsDuaAfterIn ||
        startsWithAny(n, DUA_STEMS) ||
        startsWithAny(t, DUA_STEMS)) {
      final head = stripChars(toks.sublist(0, i).join(" "), " .…،,-");
      final tail = lstripChars(toks.sublist(i).join(" "), ".…،, ");
      if (reSearch(RegExp(r"[ء-ي]{3,}"), head) == null) {
        return (text, "");
      }
      return (head, tail);
    }
  }
  return (text, "");
}

bool isDuaText(String s) {
  final n = ws(norm(s.replaceAll(_STRIP_CHARS, ""))).join(" ");
  if (DUA_PHRASES.any((p) => n.contains(p)) || startsWithAny(n, RAHMA_STARTS)) {
    return true;
  }
  for (final tok in ws(n)) {
    final t = tok.startsWith("و") && tok.length > 3 ? sl(tok, 1) : tok;
    if (startsWithAny(tok, DUA_STEMS) || startsWithAny(t, DUA_STEMS)) {
      return true;
    }
  }
  return false;
}

List<String> _lineTokens(String s) {
  s = s.replaceAll(_STRIP_CHARS, "").replaceAll(EMOJI_RE, " ");
  return ws(norm(s));
}

String thanksIntention(String s) {
  final m = reMatch(_THANKS_RE, _lineTokens(s).join(" "));
  if (m == null) return "";
  final both = <String>{if (m.group(1) != null) m.group(1)!, if (m.group(2) != null) m.group(2)!};
  final kinds = both.map((w) => w.contains("حمد") ? "حمد" : "شكر").toSet();
  if (kinds.length == 2) return "الحمد والشكر";
  if (kinds.contains("حمد")) return "الحمد";
  return "الشكر";
}

List<String> splitCommaAnd(String part) {
  final mw = RegExp(r"\s+(?=وعن\s)").firstMatch(part);
  if (mw != null &&
      sl(part, 0, mw.start).trim().isNotEmpty &&
      reSearch(RegExp(r"متوفي|اموات|امواتها|مرحوم|مغفور|الموتي"),
              norm(sl(part, mw.end))) !=
          null) {
    return [sl(part, 0, mw.start).trim(), ...splitCommaAnd(sl(part, mw.end))];
  }
  final m = RegExp(r"\s*[،,]\s*و\s*(?=\S)").firstMatch(part);
  if (m == null) return [part];
  final nxt = ws(sl(part, m.end));
  final first = nxt.isNotEmpty ? stripChars(norm(nxt[0]), "./") : "";
  if (!KNOWN_TITLE_TOKENS.contains(first)) return [part];
  return [sl(part, 0, m.start).trim(), ...splitCommaAnd(sl(part, m.end))];
}

final List<RegExp> _BROKEN_TITLE_RE = () {
  final out = <RegExp>[];
  for (final w in const ["دكتور", "دكتورة", "استاذ", "استاذة", "مهندس", "مهندسة"]) {
    for (var i = 3; i < w.length; i++) {
      out.add(RegExp(
          "(?<![\\u0621-\\u064A])${sl(w, 0, i)}\\s*/\\s*${sl(w, i)}(?![\\u0621-\\u064A])"));
    }
  }
  return out;
}();

String fixBrokenTitles(String text) {
  for (final rx in _BROKEN_TITLE_RE) {
    text = reSub(rx, text,
        (m) => m.group(0)!.replaceAll("/", "").replaceAll(" ", ""));
  }
  return text;
}

bool startsDua(String s) {
  final toks = _lineTokens(s);
  if (toks.isEmpty) return false;
  final t0 = stripChars(toks[0], ".,،:;()-–—…\"'");
  final b0 = t0.startsWith("و") && t0.length > 3 ? sl(t0, 1) : t0;
  if (DUA_FIRST_WORDS.contains(t0) ||
      DUA_FIRST_WORDS.contains(b0) ||
      startsWithAny(b0, DUA_STEMS)) {
    return true;
  }
  if (DUA_BA_WORDS.contains(b0)) return true;
  if (toks.length > 1 &&
      DUA_PAST_VERBS.contains(b0) &&
      stripChars(toks[1], ".,،") == "الله") {
    return true;
  }
  if (t0 == "مع" && toks.length > 1 && toks[1] == "الشكر") return true;
  if (const {"رحمها", "رحمهم", "رحمهما"}.contains(b0) ||
      (b0 == "رحم" && toks.length > 1 && toks[1] == "الله")) {
    return true;
  }
  if ((b0 == "رحمه" || b0 == "رحمة") &&
      toks.length > 1 &&
      toks[1].startsWith("ل")) {
    return true;
  }
  if (thanksIntention(s).isNotEmpty) return true;
  final parts = splitDuaTail(toks.join(" "));
  return parts.$2.isNotEmpty &&
      ws(parts.$1).length == 1 &&
      parts.$1.startsWith("و");
}

String stripRecipient(String item) {
  final toks = ws(item);
  if (toks.length >= 3) {
    final last = norm(toks.last);
    if (last.startsWith("ل") && last.length >= 4 && !DATIVE_PRON.contains(last)) {
      final rest = toks.sublist(0, toks.length - 1).join(" ");
      if (INTENT_LINE_PHRASES.contains(norm(rest))) return rest;
    }
  }
  return item;
}

bool isIntentionLine(String s) {
  var n = ws(_LINE_PUNCT.allMatches(_lineTokens(s).join(" ")).isEmpty
          ? _lineTokens(s).join(" ")
          : reSubPlain(_LINE_PUNCT, _lineTokens(s).join(" "), " "))
      .join(" ");
  if (n.isEmpty || ws(n).length > 10) return false;
  final phrases = List<String>.from(INTENT_LINE_PHRASES);
  stableSort<String>(phrases, (a, b) => b.length.compareTo(a.length));
  var rest = n, hits = 0;
  for (final ph in phrases) {
    final rx = RegExp("(?<![\\u0621-\\u064A])و?$ph(?![\\u0621-\\u064A])");
    final k = rx.allMatches(rest).length;
    rest = rest.replaceAll(rx, " ");
    hits += k;
  }
  rest = rest.replaceAll(RegExp(r"(?<![ء-ي])و(?![ء-ي])"), " ");
  return hits > 0 && rest.trim().isEmpty;
}

bool isDetailLine(String s, bool haveDonors) {
  final toks = _lineTokens(s);
  if (toks.isEmpty) return false;
  final t0 = stripChars(toks[0], ".,،:;()-–—…");
  final b0 = t0.startsWith("و") && t0.length > 3 ? sl(t0, 1) : t0;
  if (DETAIL_FIRST_WORDS.contains(t0) || DETAIL_FIRST_WORDS.contains(b0)) {
    return true;
  }
  if (!haveDonors) return false;
  if (PLACE_FIRST_WORDS.contains(t0) || PLACE_FIRST_WORDS.contains(b0)) {
    return true;
  }
  return toks.length <= 3 &&
      GOVERNORATES.contains(toks.last) &&
      !toks.contains("من") &&
      !toks.any((t) => t == "عن" || t == "و");
}

bool isParenNote(String s) {
  final t = s.trim();
  if (t.isEmpty) return false;
  if (t.startsWith("(") && t.endsWith(")")) return true;
  return t.endsWith(")") && ")".allMatches(t).length > "(".allMatches(t).length;
}

bool looksLikeSentence(String s) {
  final toks = _lineTokens(s);
  if (toks.length < 2) return false;
  if (const {"من", "في", "على", "الى", "مع"}.contains(toks[0]) ||
      (toks[0].startsWith("لل") && toks[0].length > 3)) {
    return true;
  }
  if (toks.length >= 3 && toks.any((t) => SENT_WORDS.contains(t))) return true;
  if (looksLikeProseLine(s)) return true;
  return false;
}

// أدوات كلام بتتكرر في الدعاء والجمل، ومش بتيجي جوه اسم شخص.
const Set<String> _proseWords = {
  "من", "في", "الى", "عن", "ان", "لا", "ما", "كل", "هو", "هي", "انت",
  "الذي", "التي", "اللي", "ولا", "لن", "لم", "قد", "حتى", "ايضا", "مع",
  "بعد", "قبل", "عند", "بين", "غير",
};

/// سطر طويل شكله نثر (دعاء أو جملة) مش اسم شخص.
/// بيتحكم على الشكل بس: عدد الكلمات، وعلامة نهاية جملة أو أدوات كلام.
bool looksLikeProseLine(String s) {
  final toks = _lineTokens(s);
  if (toks.length < 5) return false;
  final t = s.trim();
  if (t.endsWith("..") ||
      t.endsWith("\u2026") ||
      t.endsWith(".") ||
      t.endsWith("!") ||
      t.endsWith("\u061f")) {
    return true;
  }
  var hits = 0;
  for (final w in toks) {
    final base = w.startsWith("و") && w.length > 3 ? sl(w, 1) : w;
    if (_proseWords.contains(w) || _proseWords.contains(base)) hits++;
  }
  if (hits >= 2) return true;
  // سطر أطول من كده وفيه أداة كلام واحدة كفاية (جملة زي "نرجو من الله...")
  return toks.length >= 7 && hits >= 1;
}

// ---------------------------------------------------------------------
// نص الأسطر الأصلي للملاحظات
// ---------------------------------------------------------------------

final Map<String, String> ORIG_NOTE_TEXT = {};
final List<String> ORIG_LINES = [];

void rememberOriginalLines(String raw) {
  ORIG_NOTE_TEXT.clear();
  ORIG_LINES.clear();
  for (var line in raw.replaceAll("\r\n", "\n").replaceAll("\r", "\n").split("\n")) {
    final l2 = translateChars(
        line.replaceAll(_BIDI_ONLY, "").replaceAll("\u00a0", " "), _FIX_CHARS);
    final key = ws(l2.replaceAll(_STRIP_CHARS, "").replaceAll(FROM_RE, "عن")).join(" ");
    final val = ws(l2).join(" ");
    if (val.isNotEmpty) ORIG_LINES.add(val);
    if (key.isNotEmpty && key != val) {
      ORIG_NOTE_TEXT.putIfAbsent(key, () => val);
    }
  }
}

/// مفتاح مقارنة: من غير تشكيل ولا علامات.
String _tashkeelKey(String w) => norm(w.replaceAll(_STRIP_CHARS, ""))
    .replaceAll(RegExp(r"[^\u0600-\u06FFA-Za-z0-9]"), "");

/// بيرجّع التشكيل الأصلي للاسم من سطور الرسالة الأصلية
/// (التشكيل بيتشال من النص كله في cleanText، والاسم لازم يفضل زي ما اتكتب).
String restoreTashkeel(String name) {
  final nt = ws(name).where((t) => t.isNotEmpty).toList();
  if (nt.isEmpty) return name;
  final keys = nt.map(_tashkeelKey).toList();
  if (keys.any((k) => k.isEmpty)) return name;
  final lines = <List<String>>[];
  final lineKeys = <List<String>>[];
  for (final line in ORIG_LINES) {
    final lt = ws(line).where((t) => t.isNotEmpty).toList();
    if (lt.length < keys.length) continue;
    lines.add(lt);
    lineKeys.add(lt.map(_tashkeelKey).toList());
  }
  String? pick(int li, int start) {
    final out = <String>[];
    for (var j = 0; j < keys.length; j++) {
      final w = stripChars(lines[li][start + j], "()[]{}<>،,.:;؛\"'«»-–—…*");
      if (_tashkeelKey(w).isEmpty) return null;
      out.add(w);
    }
    return out.join(" ");
  }

  // سطر مطابق للاسم بالكامل الأول، بعد كده أي جزء من أي سطر
  for (var li = 0; li < lines.length; li++) {
    if (lineKeys[li].length != keys.length) continue;
    var ok = true;
    for (var j = 0; j < keys.length; j++) {
      if (lineKeys[li][j] != keys[j]) {
        ok = false;
        break;
      }
    }
    if (!ok) continue;
    final r = pick(li, 0);
    if (r != null) return r;
  }
  for (var li = 0; li < lines.length; li++) {
    final lk = lineKeys[li];
    for (var i = 0; i + keys.length <= lk.length; i++) {
      var ok = true;
      for (var j = 0; j < keys.length; j++) {
        if (lk[i + j] != keys[j]) {
          ok = false;
          break;
        }
      }
      if (!ok) continue;
      final r = pick(li, i);
      if (r != null) return r;
    }
  }
  return name;
}

List<String> restoreNotes(List<String> notes) {
  return notes
      .map((n) => ORIG_NOTE_TEXT[ws(n).join(" ")] ?? n)
      .toList();
}

String rahmaPronoun(String text) {
  final m = reSearch(RAHMA_PRON_RE, norm(text));
  if (m == null) return "";
  if (m.group(2) != null) return _RAHMA_PRON_MAP[m.group(2)]!;
  return const {"رحمها": "لها", "رحمهم": "لهم", "رحمهما": "لهما"}[m.group(1)] ?? "";
}

// ---------------------------------------------------------------------
// توصيات الذبح: ولد/بنت/ذكر/أنثى، "ضروري ..." (أي يوم)، "ورقتين منفصلتين"
// ---------------------------------------------------------------------

/// بيشيل التشكيل والتطويل (بيغير الطول) من النص.
String _slStrip(String s) =>
    s.replaceAll(RegExp(r"[\u064B-\u065F\u0670\u0640]"), "");

/// تطبيع بنفس الطول (عشان نقدر نقتطع من النص الأصلي بنفس الأماكن).
String _slFold(String s) {
  const m = {
    "أ": "ا", "إ": "ا", "آ": "ا", "ٱ": "ا",
    "ى": "ي", "ئ": "ي", "ة": "ه", "ؤ": "و",
  };
  final b = StringBuffer();
  for (final r in s.runes) {
    final c = String.fromCharCode(r);
    b.write(m[c] ?? c);
  }
  return b.toString();
}

const Set<String> _SL_GENDER = {
  "ولد", "بنت", "ذكر", "دكر", "انثي", "انثا", "انتي", "انسي",
};

const Set<String> _SL_REL = {
  "اليوم", "انهارده", "النهارده", "انهاردا", "النهاردا", "بكره", "بكرا",
  "غدا", "غد", "الغد", "بعد",
};
const Set<String> _SL_DAYS = {
  "السبت", "الاحد", "الاثنين", "الاتنين", "الثلاثاء", "الثلاثا", "التلات",
  "الاربعاء", "الاربعا", "الاربع", "الخميس", "الجمعه", "الجمعا",
};
const Set<String> _SL_FILL = {"جدا", "يوم", "و", "في", "ال"};

bool _slEdit1(String a, String b) {
  if ((a.length - b.length).abs() > 1) return false;
  var i = 0, j = 0, diff = 0;
  while (i < a.length && j < b.length) {
    if (a[i] == b[j]) {
      i++;
      j++;
      continue;
    }
    if (++diff > 1) return false;
    if (a.length > b.length) {
      i++;
    } else if (a.length < b.length) {
      j++;
    } else {
      i++;
      j++;
    }
  }
  return diff + (a.length - i) + (b.length - j) <= 1;
}

bool _slInVocab(String t, Set<String> vocab) {
  if (vocab.contains(t)) return true;
  if (t.length < 5) return false;
  return vocab.any((v) => v.length >= 5 && _slEdit1(t, v));
}

/// سطر كله كلمات توقيت/استعجال (ضروري، اليوم، غدا، يوم الخميس، جدا ...) بأي ترتيب.
bool _slIsTimeLine(List<String> toks) {
  if (toks.isEmpty || toks.length > 7) return false;
  var key = false;
  for (final t in toks) {
    if (t.startsWith("ضرور") && t.length <= 8) {
      key = true;
    } else if (_slInVocab(t, _SL_REL)) {
      if (t != "بعد") key = true;
    } else if (_slInVocab(t, _SL_DAYS) || _SL_FILL.contains(t) || t == "بعد") {
      // مسموح
    } else {
      return false;
    }
  }
  return key;
}

final RegExp _SL_URGENT = RegExp(r"ضرور\S{0,2}");
final RegExp _SL_PAPERS = RegExp(r"ورقت(?:ين|ان|ي)\s*منفصل\S*|ورقتين|ورقتان");

/// بيطلّع توصيات الذبح من سطر واحد.
/// بيرجّع (السطر بعد الشيل، التوصيات المطلوعة).
(String, List<String>) extractSlaughterFromLine(String line) {
  final raw = _slStrip(line);
  final fold = _slFold(raw);
  final found = <String>[];
  var rest = raw;
  final toks = fold
      .split(RegExp(r"[\s،,؛;.\-_/|:]+"))
      .where((t) => t.isNotEmpty)
      .toList();
  // سطر كله جنس المولود
  if (toks.isNotEmpty &&
      toks.length <= 3 &&
      toks.every((t) => _SL_GENDER.contains(t) || t == "و")) {
    return ("", [raw.trim()]);
  }
  // سطر توقيت/استعجال كامل
  if (_slIsTimeLine(toks)) {
    return ("", [raw.trim()]);
  }
  // "الذبح في دار الأيتام" وأمثالها: السطر كله توصية
  if (RegExp(r"^\s*(?:يتم\s+)?(?:ال)?ذبح\s+(?:في|عند|ب|داخل|على)").hasMatch(fold)) {
    return ("", [raw.trim()]);
  }
  // ورقتين منفصلتين
  final pm = _SL_PAPERS.firstMatch(fold);
  if (pm != null) {
    final rawIdx = pm.start;
    // لو السطر كله كده خده كله، غير كده الجملة بس
    final only = fold.replaceAll(_SL_PAPERS, "").replaceAll(RegExp(r"[\s\-:.،]+"), "").isEmpty;
    if (only) return ("", [raw.trim()]);
    found.add(raw.substring(rawIdx, pm.end).trim());
    rest = raw.substring(0, rawIdx) + raw.substring(pm.end);
  }
  // ضروري ... لحد آخر السطر (بحد 6 كلمات)
  final f2 = _slFold(rest);
  final um = _SL_URGENT.firstMatch(f2);
  if (um != null) {
    final tail = rest.substring(um.start);
    final words = tail.trim().split(RegExp(r"\s+"));
    final phrase = words.take(6).join(" ").trim();
    final consumed = words.length <= 6;
    found.add(phrase);
    rest = consumed
        ? rest.substring(0, um.start)
        : rest.substring(0, um.start) + words.skip(6).join(" ");
  }
  return (rest.trim().isEmpty ? "" : (found.isEmpty ? line : rest.trim()), found);
}

/// على قايمة أسطر: بيشيل سطور/جمل التوصيات ويضيفها لـ out.
List<String> extractSlaughterLines(List<String> lines, List<String> out) {
  final kept = <String>[];
  for (final l in lines) {
    final r = extractSlaughterFromLine(l);
    for (final f in r.$2) {
      if (f.isNotEmpty && !out.contains(f)) out.add(f);
    }
    if (r.$2.isEmpty) {
      kept.add(l);
    } else if (r.$1.trim().isNotEmpty) {
      kept.add(r.$1);
    }
  }
  return kept;
}
