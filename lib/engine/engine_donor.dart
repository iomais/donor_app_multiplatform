part of engine;

// ---------------------------------------------------------------------
// الألقاب
// ---------------------------------------------------------------------

bool isPluralTitle(String t1) {
  final toks = ws(norm(t1));
  if (toks.any((t) => const {"بن", "ابن", "بنت", "ابنه"}.contains(t))) {
    return false;
  }
  return toks.any(
      (t) => _PLURAL_T1_WORDS.contains(t) || endsWithAny(t, ["ين", "هم", "هما", "ات"]));
}

String genderHint(String t1, String t2) {
  final toks = ws(norm("$t1 $t2")).toSet();
  final f = toks.intersection(FEM_TOKENS);
  final m = toks.intersection(MALE_TOKENS);
  if (f.isNotEmpty && m.isEmpty) return "أنثى";
  if (m.isNotEmpty && f.isEmpty) return "ذكر";
  return "";
}

(List<String>, List<String>, List<String>) stripTitles(List<String> tokens) {
  initT2();
  final tn = tokens.map((t) => stripChars(norm(t), ".,،:;-()")).toList();
  var i = 0;
  final t1 = <String>[], t2 = <String>[];
  while (i < tokens.length) {
    var hit = false;
    for (final pat in TITLE1_PATTERNS) {
      final L = pat.length;
      var eq = true;
      for (var k = 0; k < L; k++) {
        if (i + k >= tn.length || tn[i + k] != pat[k]) {
          eq = false;
          break;
        }
      }
      if (eq) {
        if (pat.length == 1 &&
            pat[0] == "السيده" &&
            !stripChars(tokens[i], ".,،:;-()").endsWith("ة")) {
          continue;
        }
        final t = tokens.sublist(i, i + L).join(" ").trim();
        final c = TITLE1_CANON[norm(t)] ?? t;
        logFix("اللقب الأول", t, c);
        t1.add(c);
        i += L;
        hit = true;
        break;
      }
    }
    if (hit) continue;
    if ((tn[i] == "فقيد" || tn[i] == "فقيده") &&
        i + 1 < tokens.length &&
        tn[i + 1].startsWith("ال") &&
        tn[i + 1].length >= 4) {
      t1.add(tokens.sublist(i, i + 2).join(" ").trim());
      i += 2;
      continue;
    }
    var kt = kinTitle(tokens.sublist(i));
    if (kt.$1.isNotEmpty &&
        const {"ابن", "ابنه", "بنت"}.contains(stripChars(norm(tokens[i]), ".,،:;-()")) &&
        tokens.length > i + kt.$2) {
      addCorrection(
          "__note__",
          '"${tokens.sublist(i).join(" ")}" اتعامل معاها كاسم متبرع كامل '
          '(ابن/بنت فلانة) مش لقب أول + اسم - راجعها',
          "");
      kt = ("", 0);
    }
    if (kt.$1.isNotEmpty) {
      logFix(
          "اللقب الأول",
          tokens
              .sublist(i, i + kt.$2)
              .map((w) => stripChars(w, ".,،:;-()"))
              .join(" "),
          kt.$1);
      t1.add(kt.$1);
      i += kt.$2;
      continue;
    }
    if (i + 1 < tokens.length &&
        reMatch(GHALI_HEAD, tn[i]) != null &&
        (tn[i + 1] == "الغالي" || tn[i + 1] == "الغاليه")) {
      t1.add(tokens.sublist(i, i + 2).join(" ").trim());
      i += 2;
      continue;
    }
<<<<<<< HEAD
    // "طفله (تيا عوض ...)" - لقب طفل/طفلة قبل اسم بين قوسين
    if (i + 1 < tokens.length &&
        tokens[i + 1].startsWith("(") &&
        const {"طفل", "طفله", "مولود", "مولوده"}.contains(tn[i])) {
      t2.add(tn[i] == "طفل" || tn[i] == "مولود" ? "الطفل" : "الطفلة");
      i += 1;
      continue;
    }
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
    if (_T2_FULL.containsKey(tn[i])) {
      t2.add(_T2_FULL[tn[i]]!);
      i += 1;
      continue;
    }
    if (_T2_BARE.containsKey(tn[i]) && i + 1 < tokens.length) {
      t2.add(_T2_BARE[tn[i]]!);
      i += 1;
      continue;
    }
    break;
  }
  return (t1, t2, tokens.sublist(i));
}

bool isDeceasedT1(String t1) {
  return reMatch(DECEASED_T1_RE, norm(t1).trim()) != null;
}

String canonT1(String t1) {
  if (t1.isEmpty) return t1;
  final rep = T1_REPLACE[norm(t1).trim()];
  if (rep != null) {
    logFix("اللقب الأول", t1.trim(), rep);
    return rep;
  }
  final nt = norm(t1);
  final mt = reSearch(RegExp(r"(?<![ء-ي])(الطيب|الطيبه)(?![ء-ي])"), nt);
  if (mt != null &&
      reSearch(RegExp(r"(?:ابن|بن|بنت|ابنه)\s+الطيبين\s*$"), nt) != null) {
    final newT = sl(nt, mt.start, mt.end) == "الطيبه" ? "الطيبة" : "الطيب";
    if (ws(t1).join(" ") != newT) {
      logFix("اللقب الأول", ws(t1).join(" "), newT, kind: "تحويل");
      return newT;
    }
  }
  for (final fix in _T1_FIXES) {
    final rx = fix.$1, first = fix.$2;
    final matches = rx.allMatches(norm(t1)).toList();
    for (final m in matches.reversed) {
      final old = sl(t1, m.start, m.end);
      final s1 = groupSpan(m, 1), s2 = groupSpan(m, 2);
      String newS;
      if (first == null) {
        final s3 = groupSpan(m, 3);
        newS = sl(t1, s1.$1, s1.$2) + sl(t1, s2.$1, s2.$2) + "الشباب";
        if (s3.$1 < 0) continue;
      } else {
        newS = first + sl(t1, s2.$1, s2.$2);
      }
      t1 = sl(t1, 0, m.start) + newS + sl(t1, m.end);
      logFix("اللقب الأول", ws(old).join(" "), ws(newS).join(" "));
    }
  }
  return t1;
}

List<String> splitMarhoumAnd(String part) {
  final m = reSearch(MARHOUM_AND_RE, norm(part));
  if (m == null) return [part];
  final left = sl(part, 0, m.start).trim(), right = sl(part, m.end).trim();
  if (RegExp(r"[ء-ي]{2,}").allMatches(left).isEmpty ||
      ws(norm(right)).length < 2) {
    return [part];
  }
  return [left, right];
}

// ---------------------------------------------------------------------
// تحليل نص متبرع واحد
// ---------------------------------------------------------------------

Map<String, dynamic> parseDonorText(String text) {
  initT2();
  var rem = removeNorm(text, BIDN_RE);
  text = rem.$1;
  final line = ws(text).join(" ");
  rem = removeNorm(text, ALAYHA_BEFORE_RAHMA_RE);
  text = rem.$1;
  final al = rem.$2;
  if (al.isNotEmpty) {
    addCorrection(
        "__note__",
        'اتشالت "${stripChars(al[0].trim(), " (")}" من قبل الترحم في سطر المتبرع '
        '"$line" (مش جزء من الاسم) واتكتب الترحم بعد الاسم - راجعها',
        "");
  }
  rem = removeNorm(text, MARHOUM_RE);
  text = rem.$1;
  var marhoum = "";
  for (final w in rem.$2) {
    addCorrection("__drop__", w.trim(), line);
    final wn = norm(w);
    if (marhoum.isEmpty) {
      marhoum = wn.endsWith("ين") || wn.endsWith("ات")
          ? "pl"
          : wn.endsWith("ه")
              ? "f"
              : "m";
    }
  }
  final keepRahmaRe = RegExp(
      r"(?<![ء-ي])و(?:ال)?(?:والد|زوج|اخ|اخت|ام|اب|ابن|بنت|جد)[ء-ي]*"
      r"\s+(?:\(?\s*(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله\s*\)?)");
  final keepRahma = reSearch(RAHMA_RE, norm(text)) != null &&
      reSearch(keepRahmaRe, norm(text)) != null;
  final rahmaPron = keepRahma ? "" : rahmaPronoun(text);
  List<String> rah;
  if (keepRahma) {
    rah = [];
  } else {
    rem = removeNorm(text, RAHMA_RE);
    text = rem.$1;
    rah = rem.$2;
  }
  var rahma = rah.isNotEmpty ? stripChars(rah[0], "() ").trim() : "";
  if (al.isNotEmpty && rahma.isNotEmpty) {
    rahma = ws(rahma.replaceAll("رحمة", "رحمه")).join(" ");
  }
  if (rahmaPron.isNotEmpty) {
    text = removeNorm(text, ALAYHA_RE).$1;
  }
  text = text.replaceAll(EMOJI_RE, "").replaceAll(r"\", "/").replaceAll("*", " ").trim();
  text = fixBrokenTitles(text);
  text = reSubPlain(RegExp(r"^\s*و?عن\s+(?=\S+\s*/)"), text, "");
  text = expandAbbrTitles(text);

  var toks = ws(text);
  if (toks.isNotEmpty) {
    final first = norm(toks[0]);
    if (first.startsWith("و") &&
        KNOWN_TITLE_TOKENS.contains(norm(sl(toks[0], 1)).split("/")[0])) {
      toks[0] = sl(toks[0], 1);
      text = toks.join(" ");
    }
  }

  final t1 = <String>[], t2 = <String>[];
  var namePart = text;
  if (text.contains("/")) {
    final idx = text.indexOf("/");
    final left = sl(text, 0, idx), right = sl(text, idx + 1);
    final leftToks = ws(left);
    if (leftToks.isEmpty) {
      namePart = right.replaceAll("/", " ");
    } else if (kinTitle(leftToks).$1.isNotEmpty &&
        leftToks.length == kinTitle(leftToks).$2) {
      logFix(
          "اللقب الأول",
          leftToks.map((w) => stripChars(w, ".,،:;-()")).join(" "),
          kinTitle(leftToks).$1);
      t1.add(kinTitle(leftToks).$1);
      namePart = right.replaceAll("/", " ");
    } else if (leftToks.length <= 4) {
      final words = <String>[];
      for (final tok in leftToks) {
        final n = stripChars(norm(tok), ".,،:;-()");
        if (_T2_FULL.containsKey(n)) {
          t2.add(_T2_FULL[n]!);
        } else if (_T2_BARE.containsKey(n)) {
          t2.add(_T2_BARE[n]!);
        } else {
          words.add(tok);
        }
      }
      if (words.isNotEmpty) t1.add(words.join(" "));
      namePart = right.replaceAll("/", " ");
    } else {
      namePart = text.replaceAll("/", " ");
    }
  }

  final stripped = stripTitles(ws(namePart));
  t1.addAll(stripped.$1);
  t2.addAll(stripped.$2);
  var name = stripChars(stripped.$3.join(" "), " .,،:;؛-_–—*");
  name = reSubPlain(RegExp(r"\(\s+"), name, "(");
  name = reSubPlain(RegExp(r"\s+\)"), name, ")");
  if (name.startsWith("(") &&
      name.endsWith(")") &&
      "(".allMatches(name).length == 1) {
    name = sl(name, 1, name.length - 1).trim();
  }
  if (")".allMatches(name).length > "(".allMatches(name).length &&
      name.endsWith(")")) {
    name = sl(name, 0, name.length - 1).trim();
  }
  name = stripChars(name, "(").trim();
  name = stripChars(name, " \"“”«»'").trim();
  name = reSubPlain(RegExp(r"\s+و$"), name, "");
  name = ws(name).map(fixNameWord).join(" ");
  rem = removeNorm(name, SHAFAH_TAIL_RE);
  name = rem.$1;
  if (rem.$2.isNotEmpty) {
    addCorrection("__drop__", ws(rem.$2[0]).join(" "), name);
    name = ws(name).join(" ");
  }
  name = fixIbnSpelling(name);
  name = reSub(
      RegExp(r"(?<![ء-ي])و\s+(زوجته|زوجها|اولاده|أولاده|اهله|أهله)"),
      name,
      (m) => "و${m.group(1)}");
  if (reMatch(RegExp(r"^من\s+فاعل"), norm(name)) != null) {
    name = ws(name).sublist(1).join(" ");
  }
  var nt = ws(name);
  if (nt.length >= 3 && (norm(nt.last) == "عقيقه" || norm(nt.last) == "صدقه")) {
    name = nt.sublist(0, nt.length - 1).join(" ");
  }
  var fromTail = false;
  nt = ws(name);
  if (nt.length >= 2 && norm(nt.last) == "من") {
    name = nt.sublist(0, nt.length - 1).join(" ");
    fromTail = true;
  }
  final nameFixes = RULES["name_fixes"];
  if (nameFixes is Map) {
    nameFixes.forEach((w, r) {
      name = ws(name).map((x) => x == w ? r.toString() : x).join(" ");
    });
  }
  nt = ws(name);
  if (nt.isNotEmpty && nt.length >= 2 && nt[0].startsWith("ل") && nt[0].length >= 4) {
    final gs = _genderSets();
    final k0 = _cmp(nt[0]), k1 = _cmp(sl(nt[0], 1));
    if (!gs.$1.contains(k0) &&
        !gs.$2.contains(k0) &&
        (gs.$1.contains(k1) || gs.$2.contains(k1))) {
      name = [sl(nt[0], 1), ...nt.sublist(1)].join(" ");
    }
  }
<<<<<<< HEAD
  name = restoreTashkeel(name);
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  var t2txt = t2.join(" ").trim();
  if (norm(t2txt) == "الاستاذه" && nameGender(name) == "ذكر") {
    t2txt = "الأستاذ";
    logFix("اللقب الثاني", "الأستاذة", "الأستاذ");
  }
  return {
    "t1": canonT1(t1.join(" ").trim()),
    "t2": t2txt,
    "name": name,
    "rahma": rahma,
    "rahma_pron": rahmaPron,
    "marhoum": marhoum,
    "from_tail": fromTail,
  };
}

// ---------------------------------------------------------------------
// تصنيف الأسطر
// ---------------------------------------------------------------------

bool isLocationLine(String s) {
  final toks = norm(s)
      .split(RegExp(r"[\s_.,،\-:/]+"))
      .where((t) => t.isNotEmpty)
      .toList();
  if (toks.isEmpty || toks.length > 5) return false;
  return toks.any((t) => LOCATION_TOKENS.contains(t));
}

bool _nameAfterPointer(String s) {
  final toks = norm(s)
      .split(RegExp(r"[\s_.,،\-:/]+"))
      .where((t) => t.isNotEmpty)
      .toList();
  const stop = {"من", "في", "ب", "محافظه", "مدينه", "قريه", "بقريه", "بمدينه", "بمحافظه"};
  return toks.length >= 2 &&
      toks.any((t) => !LOCATION_TOKENS.contains(t) && !stop.contains(t));
}

bool isNoteLine(String nl) => NOTE_PATTERNS.any((p) => nl.contains(p));

bool isPhoneLine(String s) {
  return reSearch(HAS_LETTER, s) == null &&
      RegExp(r"[0-9٠-٩]").allMatches(s).length >= 9;
}

bool isStartLine(String line) {
  final nl = norm(line);
  if (reSearch(ANIMAL_RE, nl) != null &&
      (reSearch(PURPOSE_RE, nl) != null ||
          reSearch(EAT_RE, nl) != null ||
          reSearch(_SHUKR_START_RE, nl) != null)) {
    return true;
  }
  if ((reSearch(KEYCAP_RE, line) != null ||
          reMatch(RegExp(r"\s*\d{1,3}\s*[-.)]?\s+"), line) != null) &&
      (reSearch(PURPOSE_RE, nl) != null || reSearch(EAT_RE, nl) != null)) {
    return true;
  }
  return false;
}

String _cmp(String s) {
  return ws(norm(s.replaceAll(_STRIP_CHARS, ""))).join(" ");
}

bool isCatText(String s) {
  final n = _cmp(s);
  if (reSearch(ORG_RE, n) != null) return true;
<<<<<<< HEAD
  if (n.contains(_cmp(CATEGORY_NOOR_KEYWORD))) return true;
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  return CATEGORIES.any((c) => n.contains(_cmp(c)));
}

bool isCoopText(String s) {
  final n = _cmp(s);
  if (COOP_OPTIONS.any((kw) => n.contains(_cmp(kw.$1)))) return true;
  final toks = ws(n);
  return toks.isNotEmpty && COOP_PREFIXES.contains(toks[0]);
}

String _tidySide(String s) {
  s = s.replaceAll(_URGENT_CLEAN, " ");
  s = s.replaceAll(EMOJI_RE, " ");
  return stripChars(ws(s).join(" "), " \t-:.،_");
}

int? _textLine(List<String> lines, Iterable<int> order, Set<int> allowed) {
  for (final k in order) {
    if (allowed.contains(k) &&
        reSearch(HAS_LETTER, lines[k]) != null &&
        _tidySide(lines[k]).isNotEmpty &&
        !isPhoneLine(lines[k])) {
      return k;
    }
  }
  return null;
}

bool decideCoopFirst(String left, String right) {
  final lc = isCatText(left), rc = isCatText(right);
  if (rc && !lc) return true;
  if (lc && !rc) return false;
  return isCoopText(left) && !isCoopText(right);
}

(String, String, Set<int>) resolvePre(List<String> preLines) {
  final chunks = <int, String>{};
  for (var i = 0; i < preLines.length; i++) {
    if (reSearch(COOP_RE, norm(preLines[i])) == null) chunks[i] = preLines[i];
  }
  final catExtra = <String>[];
  var coop = "";
  final used = <int>{};
  for (var i = 0; i < preLines.length; i++) {
    final l = preLines[i];
    final m = reSearch(COOP_RE, norm(l));
    if (m == null) continue;
    var left = sl(l, 0, m.start), right = sl(l, m.end);
    int? li, ri;
    if (_tidySide(left).isEmpty) {
      li = _textLine(preLines, List.generate(i, (k) => i - 1 - k), chunks.keys.toSet());
      left = li != null ? preLines[li] : "";
    }
    if (_tidySide(right).isEmpty) {
      ri = _textLine(
          preLines, List.generate(preLines.length - i - 1, (k) => i + 1 + k),
          chunks.keys.toSet());
      right = ri != null ? preLines[ri] : "";
    }
    if (decideCoopFirst(left, right)) {
      final c = _tidySide(left);
      catExtra.add(right);
      if (li != null) chunks.remove(li);
      if (c.isNotEmpty && coop.isEmpty) coop = c;
    } else {
      var c = _tidySide(right);
      catExtra.add(left);
      if (ri != null) chunks.remove(ri);
      if (c.isNotEmpty) {
        var k = (ri ?? i) + 1;
        while (k < preLines.length && preLines[k].trim().isEmpty) {
          k++;
        }
        if (k < preLines.length &&
            chunks.containsKey(k) &&
            reSearch(HAS_LETTER, preLines[k]) != null &&
            reSearch(ORG_RE, norm(preLines[k])) == null &&
            isLocationLine(preLines[k])) {
          c += " " + _tidySide(preLines[k]);
          chunks.remove(k);
          used.add(k);
        }
      }
      if (c.isNotEmpty && coop.isEmpty) coop = c;
    }
  }
  if (coop.isEmpty) {
    for (final e in chunks.entries.toList()) {
      final n = _cmp(e.value);
      if (reSearch(HAS_LETTER, e.value) != null &&
          !isPhoneLine(e.value) &&
          !isCatText(e.value) &&
          COOP_OPTIONS.any((kw) => n.contains(_cmp(kw.$1)))) {
        coop = _tidySide(e.value);
        chunks.remove(e.key);
        used.add(e.key);
        break;
      }
    }
  }
  return ([...chunks.values, ...catExtra].join(" "), coop, used);
}

List<String> splitIntentions(String text) {
  final items = <List<String>>[];
  var idx = 0;
  for (final chunk in text.split(INTENT_SPLIT_RE)) {
    var cur = <String>[];
    var prevN = "";
    for (final tok in ws(chunk)) {
      final n = norm(tok);
      final wasPrev = prevN;
      prevN = n;
      if (idx > 0 && (n == "و" || n == "او")) {
        if (cur.isNotEmpty) items.add(cur);
        cur = [];
      } else if (idx > 0 &&
          n.startsWith("و") &&
          n.length >= 3 &&
          !NOT_CONJ_WORDS.contains(n) &&
          !(DATIVE_PRON.contains(wasPrev) && n.startsWith("ول"))) {
        if (cur.isNotEmpty) items.add(cur);
        cur = [sl(tok, 1)];
      } else {
        cur.add(tok);
      }
      idx += 1;
    }
    if (cur.isNotEmpty) items.add(cur);
  }
  final out = <String>[];
  for (final words in items) {
    final t = stripChars(words.join(" "), " .,،:;-");
    if (t.isNotEmpty) out.add(t);
  }
  return out;
}

String cleanIntentionClause(String s) {
  var toks = ws(s);
  if (toks.isNotEmpty && (norm(toks[0]) == "بنيه" || norm(toks[0]) == "بنيت")) {
    toks = toks.sublist(1);
  }
  if (toks.isNotEmpty) {
    final n0 = norm(toks[0]);
    if (n0.startsWith("لل") && n0.length > 3) {
      toks[0] = "ال${sl(toks[0], 2)}";
    } else if (n0.startsWith("ل") && n0.length > 3) {
      toks[0] = sl(toks[0], 1);
    }
  }
  return stripChars(toks.join(" "), " .,،:;-");
}

// ---------------------------------------------------------------------
// نوع الاسم
// ---------------------------------------------------------------------

int _rulesVersion = 0;
(Set<String>, Set<String>, int)? _genderCache;

(Set<String>, Set<String>) _genderSets() {
  final cache = _genderCache;
  if (cache != null && cache.$3 == _rulesVersion) return (cache.$1, cache.$2);
  var fem = _FEMALE_SEED.map(_cmp).toSet();
  final rulesFem = RULES["females"];
  if (rulesFem is List) fem.addAll(rulesFem.map((w) => _cmp(w.toString())));
  var mal = _MALE_SEED.where((w) => !w.contains("(")).map(_cmp).toSet();
  final rulesMal = RULES["males"];
  if (rulesMal is List) mal.addAll(rulesMal.map((w) => _cmp(w.toString())));
  mal.remove("");
  fem.remove("");
  final both = mal.intersection(fem);
  fem = fem.difference(both);
  mal = mal.difference(both);
  _genderCache = (fem, mal, _rulesVersion);
  return (fem, mal);
}

String nameGender(String name) {
  final key = firstNameKey(name);
  if (key.isEmpty) return "";
  final g = memoryGender(key);
  if (g.isNotEmpty) return g;
  final sets = _genderSets();
  if (sets.$1.contains(key)) return "أنثى";
  if (sets.$2.contains(key)) return "ذكر";
  if (key.startsWith("عبد")) return "ذكر";
  return "";
}

const Map<String, String> _T2_PAIRS = {
  "الأستاذ": "الأستاذة", "الدكتور": "الدكتورة",
  "المهندس": "المهندسة", "الطفل": "الطفلة"
};
final Set<String> _T2_MALE_ALL = {..._T2_PAIRS.keys, "الحاج", "الكابتن", "الشيخ"};
final Set<String> _T2_FEM_ALL = {..._T2_PAIRS.values, "الحاجة"};

void applyTitleAgreement(List<Map<String, dynamic>> donors, List<String> flags) {
  for (final d in donors) {
    final g = nameGender(str_(d["name"]));
    if (g == "ذكر" && d["title2"] == "الطفلة") {
      d["title2"] = "الطفل";
      addFlag(flags, 'اللقب "الطفلة" اتغير لـ "الطفل" لأن الاسم "${d["name"]}" ولد - راجعه');
    }
    final t1 = str_(d["title1"]), t2 = str_(d["title2"]);
    if (const {"المغفور له", "المغفور لها"}.contains(norm(t1).trim())) {
      final want = _T2_MALE_ALL.contains(t2)
          ? "m"
          : _T2_FEM_ALL.contains(t2)
              ? "f"
              : "";
      if (want == "m" && norm(t1).trim() == "المغفور لها") {
        d["title1"] = "المغفور له";
        addFlag(flags, '"المغفور لها" اتغيرت لـ "المغفور له" لأن لقبه "$t2" - راجعه');
      } else if (want == "f" && norm(t1).trim() == "المغفور له") {
        d["title1"] = "المغفور لها";
        addFlag(flags, '"المغفور له" اتغيرت لـ "المغفور لها" لأن لقبها "$t2" - راجعه');
      }
    }
  }
}

// ---------------------------------------------------------------------
// المتوفين
// ---------------------------------------------------------------------

String deceasedKind(String t1) {
  final n = ws(norm(t1));
  if (n.isEmpty || reMatch(DECEASED_T1_RE, n[0]) == null) return "";
  if (n.length > 1) {
    for (final wk in _DEC_KIND) {
      if (n[1] == wk.$1) return wk.$2;
    }
  }
  return n[0].endsWith("ه") ? "f" : "m";
}

bool _isDecDonor(Map<String, dynamic> d) {
  return deceasedKind(str_(d["title1"])).isNotEmpty ||
      reSearch(RAHMA_SFX_RE, norm(str_(d["name"]))) != null;
}

void splitDescTitles(List<Map<String, dynamic>> donors) {
  if (donors.length < 2) return;
  for (final d in donors) {
    final m = reMatch(_DESC_SPLIT_RE, norm(str_(d["title1"])));
    if (m == null) continue;
    final words = ws(str_(d["title1"]));
    final k = ws(m.group(1)!).length;
    var desc = words.sublist(k).join(" ");
    desc = desc.replaceAll(RegExp(r"(?<![ء-ي])فقيده(?![ء-ي])"), "فقيدة");
    d["title1"] = words.sublist(0, k).join(" ");
    if (str_(d["title2"]).isEmpty) {
      d["title2"] = desc;
    } else {
      d["name"] = "$desc/ ${d["name"]}";
    }
  }
}

void applyDeceasedPolicy(List<Map<String, dynamic>> donors, List<String> flags) {
  if (donors.length < 2) return;
  for (final d in donors) {
    final mm = reMatch(DEC_PLUS_T2_RE, norm(str_(d["title1"])));
    if (mm != null && str_(d["title2"]).isEmpty) {
      final words = ws(str_(d["title1"]));
      d["title1"] = words.sublist(0, words.length - 1).join(" ");
      d["title2"] =
          mm.group(2)!.startsWith("سيد") && endsWithAny(mm.group(2)!, ["ة", "ه"])
              ? "السيدة"
              : words.last;
    }
  }
  final decs = donors.where(_isDecDonor).toList();
  if (decs.isEmpty) return;
  if (donors.any((d) => deceasedKind(str_(d["title1"])) == "pl")) return;
  if (decs.length == donors.length) {
    if (donors.every((d) => d["_st"] == true) &&
        donors.map((d) => norm(str_(d["title1"]))).toSet().length == 1) {
      for (var k = 0; k < donors.length; k++) {
        if (k != 0) donors[k]["title1"] = "";
      }
      addFlag(flags, 'اللقب الأول اتحط على أول متبرع بس (العنوان مفرد) - راجعه');
      return;
    }
    for (var k = 0; k < donors.length; k++) {
      final d = donors[k];
      d["name"] = str_(d["name"]).replaceAll(RAHMA_SFX_RE, "").trim();
      d["title1"] = k == 0 ? "المغفور لهم" : "";
    }
    addFlag(flags, 'كل المتبرعين متوفيين - اتحط "المغفور لهم" على أول متبرع بس - راجعه');
    return;
  }
  for (final d in decs) {
    final kind = deceasedKind(str_(d["title1"]));
    if (kind.isEmpty) continue;
    if (ws(norm(str_(d["title1"]))).length > 2) continue;
    d["title1"] = "";
    d["name"] = str_(d["name"]) + " - " + rahimSuffix(kind, str_(d["name"]));
    addFlag(flags, 'المتبرع "${d["name"]}": اتحط الترحم بعد الاسم بدل اللقب الأول '
        'لأن السجل فيه أكتر من متبرع ومش كلهم متوفيين - راجعه');
  }
}
