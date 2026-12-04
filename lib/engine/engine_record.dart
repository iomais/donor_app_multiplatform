part of engine;

// ---------------------------------------------------------------------
// سياق سجل واحد
// ---------------------------------------------------------------------

class ParseState {
  bool fromPending = false;
  bool awaitDate = false;
  bool intSeen = false;
  int? intPos;
  bool inNotesFlag = false;
  bool inNotes = false;
  bool blankSeen = false;
  bool inInt = false;
}

class TailList {
  final List<String> items = <String>[];
  final Map<String, String> heads = <String, String>{};
}

class RecordContext {
  final List<String> flags = <String>[];
  final List<String> notes = <String>[];
  final List<Map<String, dynamic>> donors = <Map<String, dynamic>>[];
  final List<String> intGroups = <String>[];
  final Map<int, Map<String, dynamic>> intOwner = <int, Map<String, dynamic>>{};
  final TailList nameTails = TailList();
  final Set<String> restKeys = <String>{};
  final List<String> thanksInt = <String>[];
  final Map<String, dynamic> sticky = <String, dynamic>{"t1": "", "t2": ""};
  final Map<String, dynamic> pending = <String, dynamic>{"t1": ""};
  final Map<String, dynamic> child = <String, dynamic>{
    "state": 0, "hint": "", "last": null, "t2": ""
  };
  final ParseState state = ParseState();
}

int _donorOid = 0;

// ---------------------------------------------------------------------
// المرحلة الأولى: الفئة والتعاون
// ---------------------------------------------------------------------

(String, String) _parseRecordHeader(
    List<String> preLines, void Function(String) noteAdd) {
  var category = DEFAULT_CATEGORY;
  final rp = resolvePre(preLines);
  final catText = rp.$1;
  var coop = rp.$2;
  final coopUsed = rp.$3;
  final preJoined = _cmp(catText);
  final catsSorted = List<String>.from(CATEGORIES);
  stableSort(catsSorted, (a, b) => b.length.compareTo(a.length));
<<<<<<< HEAD
  for (final al in CATEGORY_ALIAS_TEXTS) {
    catsSorted.add(al);
  }
  stableSort(catsSorted, (a, b) => b.length.compareTo(a.length));
  for (final cat in catsSorted) {
    if (preJoined.contains(_cmp(cat))) {
      category = CATEGORY_ALIAS_TEXTS.contains(cat) ? NOOR_AGENT : cat;
      break;
    }
  }
  if (preJoined.contains(_cmp(CATEGORY_NOOR_KEYWORD))) category = NOOR_AGENT;

  // رقم في الهيدر مربوط بمندوب في تبويب القوائم -> الفئة والتعاون الافتراضي بتوعه
  final hit = agentByPhoneInHeader(preLines);
  if (hit != null) {
    category = hit.$1;
    if (hit.$2.isNotEmpty) coop = hit.$2;
  }

  // القاعدة الثابتة لـ ش/ايهاب بتغلب لو الرقم ده موجود
=======
  for (final cat in catsSorted) {
    if (preJoined.contains(_cmp(cat))) {
      category = cat;
      break;
    }
  }

>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  final digits = reSubPlain(RegExp(r"[\s\-+()]"), preLines.join("\n"), "");
  PHONE_RULES.forEach((ph, rule) {
    if (digits.contains(sl(ph, 1))) {
      category = rule["category"]!;
      coop = rule["coop"]!;
    }
  });

  if (coop.isNotEmpty) {
    final nc = norm(coop);
    var hit = false;
    for (final kw in COOP_OPTIONS) {
      if (nc.contains(norm(kw.$1))) {
        coop = kw.$2;
        hit = true;
        break;
      }
    }
    if (!hit) coop = ws(coop.replaceAll("_", " ")).join(" ");
  }

  for (var li = 0; li < preLines.length; li++) {
    if (coopUsed.contains(li)) continue;
    final l = preLines[li];
    final nl = norm(l);
    if (reSearch(HAS_LETTER, l) != null &&
        reSearch(ORG_RE, nl) == null &&
        reSearch(COOP_RE, nl) == null &&
        reSearch(URGENT_RE, nl) == null &&
        isLocationLine(l)) {
      noteAdd(ws(l.replaceAll("_", " ")).join(" "));
    }
  }
  return (category, coop);
}

<<<<<<< HEAD
/// آخر 10 أرقام من رقم مصري (بيشيل +20 / 0020 / 0 الأولى)، أو "" لو مش رقم.
String normPhone(String raw) {
  var d = raw.replaceAllMapped(RegExp(r"[\u0660-\u0669]"),
      (m) => (m.group(0)!.codeUnitAt(0) - 0x0660).toString());
  d = d.replaceAll(RegExp(r"[^0-9]"), "");
  if (d.length < 9) return "";
  return d.substring(d.length - 9);
}

/// (اسم المندوب، التعاون الافتراضي) لو رقم من الهيدر مربوط بمندوب، وإلا null.
(String, String)? agentByPhoneInHeader(List<String> preLines) {
  try {
    final found = <String>{};
    for (final line in preLines) {
      for (final m in RegExp(r"[+0-9\u0660-\u0669][0-9\u0660-\u0669\s\-()]{7,}[0-9\u0660-\u0669]")
          .allMatches(line)) {
        final n = normPhone(m.group(0)!);
        if (n.isNotEmpty) found.add(n);
      }
    }
    if (found.isEmpty) return null;
    final names = <String>{...listAgentNames()};
    for (final name in names) {
      final st = readAgentSettings(name);
      final ph = st["phones"];
      if (ph is! List) continue;
      for (final p in ph) {
        final n = normPhone(p.toString());
        if (n.isNotEmpty && found.contains(n)) {
          return (name, str_(st["default_coop"]).trim());
        }
      }
    }
  } catch (_) {}
  return null;
}

=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
// ---------------------------------------------------------------------
// اختيار النية
// ---------------------------------------------------------------------

String _resolveIntention(
  List<String> groups, {
  required List<String> flags,
  required List<String> notes,
  required void Function(String) noteAdd,
  required void Function(String) noteAtInt,
  bool useNotes = true,
  String? purpose,
}) {
  var intItems = <String>[];
  for (final g in groups) {
    intItems.addAll(splitIntentions(ws(g).join(" ")));
  }
  final uniq = <String>[];
  final seenI = <String>{};
  for (final it in intItems) {
    if (!seenI.contains(norm(it))) {
      seenI.add(norm(it));
      uniq.add(it);
    }
  }
  intItems = uniq;
  INTENT_PHRASES.forEach((pair, canon) {
    for (var k = 0; k + 1 < intItems.length; k++) {
      if (norm(intItems[k]) == pair.$1 && norm(intItems[k + 1]) == pair.$2) {
        intItems.replaceRange(k, k + 2, [canon]);
        break;
      }
    }
  });
  final fullInt = groups.map((g) => ws(g).join(" ")).join(" ");
  final fullN = norm(fullInt);
  var chosen = <String>[];
  var dropped = false;
  String? original;
  if (intItems.isNotEmpty) {
    final first = intItems[0];
    if (norm(first).startsWith("ان ") || isDuaText(first)) {
      final picked = pickDuaIntentions(fullN);
      if (picked.isNotEmpty) {
        if (picked.length > 2) {
          noteAdd(reSubPlain(RegExp(r"^\s*[اأإ]ن\s+"), fullInt, ""));
        }
        chosen = picked.sublist(0, 2);
        dropped = picked.length > 2;
      } else {
        chosen = [first];
      }
    } else {
      var cands = <String>[];
      for (final it in intItems) {
        if (isDuaText(it)) break;
        cands.add(it);
      }
      if (cands.isEmpty) cands = [first];
      if (cands.length < intItems.length) noteAtInt("بنية " + fullInt);
      final allC = cands.length;
      final shifa = cands.where((it) => norm(it).contains("شفا")).toList();
      final others = cands.where((it) => !shifa.contains(it)).toList();
      if (shifa.isNotEmpty) {
        var sh = shifa[0];
        if (reMatch(RegExp(r"^(?:ال)?شفاء\s+من(?![ء-ي])"), norm(sh)) != null) {
          sh = "الشفاء";
        }
        chosen = [sh, ...others.take(1)];
      } else {
        chosen = cands.sublist(0, min(2, cands.length));
      }
      dropped = allC > 2 && allC > chosen.length;
      if (allC > 2) noteAtInt("بنية " + fullInt);
    }
  }
  if (chosen.isEmpty && useNotes) {
    for (var ni = 0; ni < notes.length; ni++) {
      final n = notes[ni];
      final nn = norm(n).trim();
      if (reMatch(RegExp(r"^بني[هت](?![ء-ي])"), nn) != null) {
        final picked = _filterIntentsForPurpose(pickDuaIntentions(nn), purpose);
        if (picked.isNotEmpty) {
          chosen = picked.sublist(0, min(2, picked.length));
          dropped = picked.length > 2;
          addFlag(flags, "النية اتاخدت من ملاحظة \"بنية ...\" - راجعها");
          original = n;
          if (picked.length <= 2) notes.removeAt(ni);
        }
        break;
      }
    }
  }
<<<<<<< HEAD
  // نية من ملاحظة دعاء: "والدعاء لها بالشفاء ..." -> الشفاء.
  // لو الملاحظة كلها نية بس بتتشال، ولو فيها أكتر من كده بتفضل كاملة.
  if (chosen.isEmpty && useNotes) {
    for (var ni = 0; ni < notes.length; ni++) {
      final n = notes[ni];
      final hit = _noteIntention(n);
      if (hit == null) continue;
      chosen = [hit.$1];
      original = n;
      if (hit.$2) notes.removeAt(ni);
      break;
    }
  }
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  final fixed = <String>[];
  final seenLab = <String>{};
  for (var ci = 0; ci < chosen.length; ci++) {
    final r = canonIntentionItem(stripRecipient(chosen[ci]), first: ci == 0);
    var c1 = fixIntention(r.$1);
<<<<<<< HEAD
    // "الشفا" من غير همزة في الآخر -> "الشفاء" + تسجيل في المراجعة
    final shifaFixed = c1.replaceAllMapped(
        RegExp(r"(?<![ء-ي])ال\s*شفا(?![ء-ي])"), (m) => "الشفاء");
    final shifaFixed2 = shifaFixed.trim() == "شفا" ? "الشفاء" : shifaFixed;
    if (shifaFixed2 != c1) {
      addFlag(flags, 'اتصلحت النية "$c1" إلى "$shifaFixed2" (الشفا -> الشفاء)');
      c1 = shifaFixed2;
    }
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
    final gone = r.$2;
    final picked = pickDuaIntentions(norm(c1));
    final lab = picked.isNotEmpty ? picked[0] : norm(c1);
    if (seenLab.contains(lab)) continue;
    seenLab.add(lab);
    fixed.add(c1);
    if (gone.isNotEmpty) {
      final g = ws(gone).join(" ");
      final g0 = norm(g).isEmpty ? "" : ws(norm(g))[0];
      if (REASON_FIRST_WORDS.contains(g0) &&
          !notes.any((n) => ws(n).join(" ").contains(g))) {
        noteAdd(g.startsWith("عن ") ? g : "عن " + g);
      }
      addFlag(flags, 'اتشال من النية "$c1": $gone');
    }
  }
  chosen = fixed;
  final intention = chosen.isEmpty
      ? ""
      : chosen[0] + chosen.sublist(1).map((c) => " و" + c).join();
  if (dropped) {
    final orig = groups.map((g) => ws(g).join(" ")).where((s) => s.isNotEmpty).join(" + ");
    final shown = orig.isNotEmpty ? orig : (original ?? "");
    addFlag(flags, 'النوايا أكتر من اتنين - اتاخد "$intention" (الأصل: «$shown»)');
  }
  return intention;
}

<<<<<<< HEAD
/// نية مستخرجة من ملاحظة دعاء.
/// بيرجع (النية, هل الملاحظة نية وبس فتشال؟)
final RegExp _NOTE_INTENT_RE = RegExp(
    r"(?<![ء-ي])(?:بال)?(شفاء|شفا|فداء|فدو|فديه|بركه|ستر|حفظ)(?![ء-ي])");
const Set<String> _NOTE_INTENT_FILLER = {
  "و", "بني", "بنيه", "نيه", "اللهم", "يارب", "الدعاء", "دعاء",
  "لها", "له", "لهم", "لهما", "عن", "من", "في", "هذه", "هذا",
};

(String, bool)? _noteIntention(String note) {
  final nn = norm(note);
  final m = reSearch(_NOTE_INTENT_RE, nn);
  if (m == null) return null;
  final word = m.group(1)!;
  final canon = const {
    "شفاء": "الشفاء",
    "شفا": "الشفاء",
    "فداء": "فداء",
    "فدو": "فداء",
    "فديه": "فداء",
    "بركه": "البركة",
    "ستر": "الستر",
    "حفظ": "الحفظ",
  }[word];
  if (canon == null) return null;
  var rest = nn.replaceFirst(_NOTE_INTENT_RE, " ");
  for (final w in _NOTE_INTENT_FILLER) {
    rest = rest.replaceAll(RegExp("(?<![ء-ي])" + RegExp.escape(w) + "(?![ء-ي])"), " ");
  }
  rest = rest.replaceAll(RegExp(r"[^ء-يA-Za-z0-9]+"), " ").trim();
  return (canon, ws(rest).isEmpty);
}

=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
// ---------------------------------------------------------------------
// تنضيف الأسماء
// ---------------------------------------------------------------------

void sanitizeDonorNames(List<Map<String, dynamic>> donors, List<String> flags) {
  final keep = <Map<String, dynamic>>[];
  for (final d in donors) {
    var name = str_(d["name"]);
    if (reSearch(RAHMA_SFX_RE, name) == null) {
      final m = reSearch(_TRAIL_ALLAH_RE, name);
      if (m != null && ws(name).length >= 3) {
        final prev = ws(sl(name, 0, m.start));
        final prevW = prev.isEmpty ? "" : prev.last;
        if (!_ALLAH_COMPOUND.contains(norm(prevW))) {
          addFlag(flags,
              'الاسم "$name": "الله" اللي في آخره جاية من الدعاء - اتشالت');
          name = sl(name, 0, m.start).trimRight();
        }
      }
    }
    final m2 = reSearch(_TRAIL_SHUKR_RE, name);
    if (m2 != null && ws(sl(name, 0, m2.start)).length >= 2) {
      addFlag(flags, 'الاسم "$name": "وشكرا" اللي في آخره اتشالت');
      name = sl(name, 0, m2.start).trimRight();
    }
    if (reMatch(_ONE_LETTER_RE, name.trim()) != null) {
      addFlag(flags, '"$name" حرف واحد - مش اسم متبرع، اتشال');
      continue;
    }
    d["name"] = name;
    keep.add(d);
  }
  donors
    ..clear()
    ..addAll(keep);
}

// ---------------------------------------------------------------------
// المرحلة الأخيرة
// ---------------------------------------------------------------------

final RegExp _RAHMA_TAIL_RE =
    RegExp(r"\s+-\s+رحم(?:ه|ها|هم|هما|ة)\s+الله\s*$");

void _finalizeRecordDonors(
  List<Map<String, dynamic>> donors,
  List<String> notes,
  List<String> flags,
  TailList nameTails,
  String intention,
  Map<String, dynamic> st,
) {
  sanitizeDonorNames(donors, flags);
  if (norm(intention).contains("شفاء")) {
    notes.removeWhere(
        (n) => nameTails.items.contains(n.trim()) && norm(n).contains("شفا"));
  }

  final purposes = (st["purposes"] as List).cast<String>();
  if (purposes.isEmpty) {
    addFlag(flags, "الغرض مش واضح");
  } else if (purposes.length > 1) {
    addFlag(flags, "فيه أكتر من غرض (${purposes.join(" / ")}) - اتاخد الأول");
  }
  if (str_(st["animal"]).isEmpty) addFlag(flags, "النوع مش واضح");

  if (donors.length == 1 && str_(donors[0]["intention"]).isEmpty) {
    final stoks = ws(norm(
        reSubPlain(_RAHMA_TAIL_RE, str_(donors[0]["name"]), "")));
    if (stoks.length >= 8 && stoks.any((t) => SENTENCE_NAME_VERBS.contains(t))) {
      notes.insert(0, str_(donors[0]["name"]));
      donors.clear();
    }
  }
  if (donors.isEmpty) addFlag(flags, "مفيش أسماء متبرعين");

  for (final d in donors) {
    if (reMatch(ANON_ONLY_RE, norm(str_(d["name"]))) != null) {
      addFlag(flags,
          'مفيش اسم متبرع - "${d["name"]}" مش اسم متبرع، واتكتب مكان الاسم');
    }
    final toks =
        ws(norm(reSubPlain(_RAHMA_TAIL_RE, str_(d["name"]), "")));
    if (toks.length >= 7 || toks.any((t) => SUSPECT_NAME_TOKENS.contains(t))) {
      addFlag(flags, "الاسم \"${d['name']}\" شكله مش اسم صافي - راجعه");
    }
    if (toks.any((t) =>
        const {"زوجته", "وزوجته", "زوجها", "وزوجها"}.contains(t))) {
      addFlag(flags, "\"${d['name']}\" فيه زوجة/زوج من غير اسم");
    }
  }

  // ترحم على متبرع واحد في سجل فيه أكتر من متبرع
  for (final d in donors) {
    final rt = str_(d.remove("_rahma_title"));
    if (rt.isNotEmpty &&
        donors.length > 1 &&
        norm(str_(d["title1"])).startsWith("المغفور")) {
      final rtClean = stripChars(rt, " ()-");
      addFlag(flags,
          'المتبرع "${d["name"]}": اتحط "- $rtClean" بعد الاسم بدل اللقب الأول '
          'لأن السجل فيه أكتر من متبرع - راجعه');
      d["title1"] = "";
      d["name"] = str_(d["name"]) + " - " + rtClean;
    }
  }
  applyTitleAgreement(donors, flags);
  splitDescTitles(donors);
  applyDeceasedPolicy(donors, flags);
  for (final d in donors) {
    d.remove("_st");
    d.remove("_oid");
  }

  // "الطيب ابن الطيبين" لقب مفرد
  final pluralRec = donors.length > 1 ||
      donors.any((d) => isMultiPerson(str_(d["name"]), relations: false));
  if (pluralRec) {
    for (final d in donors) {
      final n1 = norm(str_(d["title1"]));
      if (n1.startsWith("الطيب") &&
          ws(n1).any((w) => const {"ابن", "بن", "بنت", "ابنه"}.contains(w))) {
        addFlag(flags,
            'اللقب الأول "${d["title1"]}" مفرد والمتبرعين جمع - اتغير لـ "الطيبين"');
        d["title1"] = "الطيبين";
      }
    }
  }
  // "المغفور لهم" جوه اسم متبرع
  if (donors.length > 1) {
    for (final d in donors) {
      if (reSearch(RegExp(r"مغفور|مرحوم"), norm(str_(d["name"]))) != null) {
        addFlag(flags,
            'المتبرع "${d["name"]}" فيه "المغفور/المرحوم" جوه الاسم - مينفعش يتحط '
            'لقب أول لإنه بيعم على كل المتبرعين (يبان إن الكل متوفي) - راجعه');
      }
    }
  }
  // لقب أول مفرد في سجل جمع: ينتقل للقب الثاني
  if (donors.length > 1) {
    for (final d in donors) {
      final t1 = str_(d["title1"]);
      if (t1.isEmpty ||
          isPluralTitle(t1) ||
          reSearch(DESC_T1_RE, norm(t1)) != null) {
        continue;
      }
      if (str_(d["title2"]).isEmpty) {
        d["title2"] = t1;
        d["title1"] = "";
        addFlag(flags,
            'اللقب الأول "$t1" مفرد والسجل فيه أكتر من متبرع - اتنقل للقب الثاني '
            'للمتبرع "${d["name"]}"');
      } else {
        addFlag(flags,
            'اللقب الأول "$t1" مفرد والسجل فيه أكتر من متبرع - راجع المتبرع '
            '"${d["name"]}" (اللقب الثاني مشغول)');
      }
    }
  }

  for (final d in donors) {
    logPersian(str_(d["name"]), "الاسم");
    logPersian(str_(d["title1"]), "اللقب الأول");
  }
  for (final n in notes) {
    logPersian(n, "الملاحظات");
  }
  flags.addAll(correctionFlags());
}

// ---------------------------------------------------------------------
// معالج نصوص المتبرعين
// ---------------------------------------------------------------------

final RegExp _CHILD_DONOR_IN_INT_RE = RegExp(
    r"(?<![ء-ي])(للاطفال|الاطفال|للطفل|الطفل|للطفله|الطفله)"
    r"(?![ء-ي])\s*/\s*([^،,؛;\n]+)");

void Function(String, {bool fromRest}) _makeDonorTextParser({
  required List<String> flags,
  required List<Map<String, dynamic>> donors,
  required List<String> notes,
  required ParseState state,
  required Set<String> restKeys,
  required Map<String, dynamic> sticky,
  required Map<String, dynamic> pending,
  required Map<String, dynamic> child,
  required Set<String> memNotes,
  required Set<String> memIgnored,
  required TailList nameTails,
  required List<String> thanksInt,
  required void Function(String) noteAdd,
  required int? Function(String) intNew,
}) {
  late void Function(String, {bool fromRest}) addDonorText;

  String applyDonorTitleRules(Map<String, dynamic> d) {
    final ctxT1 = str_(sticky["t1"]).isNotEmpty
        ? str_(sticky["t1"])
        : str_(pending["t1"]);
    // السيدة / الشيخ بعد المتوفي = لقب تاني
    if (str_(d["name"]).isNotEmpty &&
        ctxT1.isNotEmpty &&
        (deceasedKind(ctxT1) == "m" || deceasedKind(ctxT1) == "f") &&
        str_(d["t2"]).isEmpty &&
        const {"السيده", "السيد", "الشيخ", "الشيخه"}
            .contains(norm(str_(d["t1"])).trim())) {
      final canon = const {"السيده": "السيدة", "الشيخه": "الشيخة"};
      d["t2"] = canon[norm(str_(d["t1"])).trim()] ?? str_(d["t1"]).trim();
      d["t1"] = "";
    }
    if (str_(d["name"]).isNotEmpty &&
        str_(d["t1"]).isNotEmpty &&
        str_(d["t2"]).isNotEmpty &&
        reSearch(DESC_T1_RE, norm(str_(d["t1"]))) == null) {
      final t1n = norm(str_(d["t1"])).trim();
      if (REL_T1_WORDS.contains(t1n) &&
          ctxT1.isNotEmpty &&
          !str_(d["t1"]).startsWith("المغفور")) {
        d["name"] = '${d["t1"]} ${d["t2"]}/ ${d["name"]}';
        d["t1"] = "";
        d["t2"] = "";
      }
    }
    if (str_(d["name"]).isNotEmpty &&
        str_(d["t1"]).isNotEmpty &&
        ctxT1.isNotEmpty &&
        isDeceasedT1(ctxT1) &&
        reMatch(COMBINE_T1_RE, norm(str_(d["t1"])).trim()) != null) {
      d["t1"] = '$ctxT1 ${d["t1"]}';
    }
    if (str_(d["t1"]).isNotEmpty &&
        reSearch(DESC_T1_RE, norm(str_(d["t1"]))) != null) {
      if (!(str_(d["name"]).isNotEmpty &&
          ctxT1.isNotEmpty &&
          isDeceasedT1(ctxT1))) {
        d["t1"] = removeNorm(str_(d["t1"]), SHAA_ALLAH_RE).$1;
        d["t1"] = ws(str_(d["t1"])).join(" ");
      }
      if (str_(d["name"]).isNotEmpty &&
          ctxT1.isNotEmpty &&
          isDeceasedT1(ctxT1) &&
          reSearch(RegExp(r"مغفور|مرحوم"), norm(str_(d["t1"]))) == null) {
        final rr = removeNorm(str_(d["t1"]), SHAA_ALLAH_RE);
        d["t1"] = ws(ctxT1 + " " + rr.$1).join(" ");
        if (rr.$2.isNotEmpty) {
          addFlag(flags,
              'اتشالت "إن شاء الله" من اللقب الأول "${d["t1"]}" لأنها مكررة '
              'مع "بإذن الله" - راجعه');
        }
      }
      if (reSearch(DESC_FLAG_RE, norm(str_(d["t1"]))) != null) {
        addFlag(flags,
            '"${d["t1"]}" لقب وصفي مش اسم متبرع - اتحط في اللقب الأول');
      }
    }
    // "... رحمة الله عليها"
    if (str_(d["name"]).isNotEmpty &&
        str_(d["rahma_pron"]).isNotEmpty &&
        str_(d["t1"]).isEmpty &&
        !(ctxT1.isNotEmpty && !isDeceasedT1(ctxT1)) &&
        !(str_(d["name"]).contains("وزوجت") &&
            norm(str_(d["rahma"])).contains("رحمها"))) {
      d["t1"] = "المغفور " + str_(d["rahma_pron"]);
      d["_rt"] = d["rahma"];
      d["rahma"] = "";
    }
    return ctxT1;
  }

  void appendParsedDonor(Map<String, dynamic> d, {bool fromRest = false}) {
    if (d["from_tail"] == true && str_(d["name"]).isNotEmpty) {
      state.fromPending = true;
    }
    applyDonorTitleRules(d);
    if (str_(d["name"]).isEmpty) {
      if (str_(d["marhoum"]).isNotEmpty) {
        pending["rahim"] = d["marhoum"];
      }
      if (str_(d["t1"]).isNotEmpty && norm(str_(d["t1"])) == "زوجه") {
        pending["t1"] = d["t1"];
        if (str_(d["t2"]).isNotEmpty) sticky["t2"] = d["t2"];
        return;
      }
      if (str_(d["t1"]).isNotEmpty) {
        final kind = deceasedKind(str_(d["t1"]));
        if ((kind == "m" || kind == "f") && !fromRest) {
          pending["t1"] = d["t1"];
        } else {
          sticky["t1"] = d["t1"];
        }
      }
      if (str_(d["t2"]).isNotEmpty) sticky["t2"] = d["t2"];
      return;
    }
    if (OBJECT_T1_WORDS.contains(norm(str_(d["name"])).trim()) &&
        str_(d["t1"]).isEmpty &&
        str_(d["t2"]).isEmpty) {
      pending["t1"] = str_(d["name"]).trim();
      return;
    }
    var sfx = "";
    if (str_(d["marhoum"]).isNotEmpty && str_(d["name"]).isNotEmpty) {
      sfx = " - " + rahimSuffix(str_(d["marhoum"]), str_(d["name"]));
    }
    final wsName = ws(norm(str_(d["name"])));
    bool relOnly = wsName.isNotEmpty &&
        wsName.every((w) {
          final ww = w.startsWith("و") && w.length > 3 ? sl(w, 1) : w;
          return RELATION_WORDS.contains(ww);
        });
    if (donors.isEmpty &&
        relOnly &&
        (str_(d["t1"]).isNotEmpty || str_(d["t2"]).isNotEmpty)) {
      if (str_(d["t1"]).isNotEmpty) sticky["t1"] = d["t1"];
      if (str_(d["t2"]).isNotEmpty) sticky["t2"] = d["t2"];
      pending["rel"] = d["name"];
      return;
    }
    if (donors.isNotEmpty &&
        (norm(str_(d["t1"])).startsWith("المغفور") ||
            norm(str_(d["t1"])).startsWith("المرحوم")) &&
        wsName.isNotEmpty &&
        wsName.every((w) =>
            REL_PEOPLE.contains(w) ||
            RELATION_WORDS.contains(w) ||
            (w.startsWith("و") && REL_PEOPLE.contains(sl(w, 1))))) {
      final nm = '${d["t1"]} ${d["name"]}'.trim();
      donors.add({
        "title1": "", "title2": "", "name": nm, "gender": "", "hint": "",
        "_oid": _donorOid++,
      });
      addFlag(flags,
          'السطر "$nm" اتحط كمتبرع لوحده (مينفعش لقب أول لإنه بيعم على كل '
          'المتبرعين) - المتبرعين اللي بعده ممكن يكونوا هم المتوفين - راجعه');
      return;
    }
    // سطر كله علاقات من غير اسم
    if (donors.isNotEmpty &&
        str_(d["t1"]).isEmpty &&
        str_(d["t2"]).isEmpty &&
        ws(norm(str_(d["name"]))).every((w) {
          final ww = w.startsWith("و") && w.length > 3 ? sl(w, 1) : w;
          return RELATION_WORDS.contains(ww);
        })) {
      donors.last["name"] = str_(donors.last["name"]) + " " + str_(d["name"]) + sfx;
      return;
    }
    // اسم الطفل على سطرين
    if (child["state"] == 2) {
      final last = child["last"];
      if (donors.isNotEmpty &&
          identical(donors.last, last) &&
          ws(str_(d["name"])).length <= 2 &&
          str_(d["t1"]).isEmpty &&
          str_(d["t2"]).isEmpty) {
        last["name"] = str_(last["name"]) + " " + str_(d["name"]);
        child["state"] = 0;
        child["hint"] = "";
        child["last"] = null;
        return;
      }
      child["state"] = 0;
      child["hint"] = "";
      child["last"] = null;
    }
    if (str_(d["t1"]).isEmpty && str_(pending["t1"]).isNotEmpty) {
      d["t1"] = pending["t1"];
      pending["t1"] = "";
    }
    var fromSticky = false;
    if (str_(d["t1"]).isEmpty && str_(sticky["t1"]).isNotEmpty) {
      d["t1"] = sticky["t1"];
      fromSticky = true;
      if (norm(str_(sticky["t1"])).startsWith("و")) sticky["t1"] = "";
    }
    if (str_(d["t2"]).isEmpty && str_(sticky["t2"]).isNotEmpty) {
      d["t2"] = sticky["t2"];
      if (norm(str_(sticky["t2"])).startsWith("و")) sticky["t2"] = "";
    }
    if (child["state"] == 1 &&
        str_(child["t2"]).isNotEmpty &&
        str_(d["t2"]).isEmpty &&
        str_(d["t1"]).isEmpty) {
      d["t2"] = child["t2"];
    }
    if (pending["rahim"] != null &&
        str_(pending["rahim"]).isNotEmpty &&
        str_(d["name"]).isNotEmpty &&
        sfx.isEmpty) {
      sfx = " - " + rahimSuffix(str_(pending.remove("rahim")), str_(d["name"]));
    }
    final relSfx = pending["rel"] != null && str_(d["name"]).isNotEmpty
        ? " " + str_(pending.remove("rel"))
        : "";
    if (state.intSeen && !state.inNotesFlag) {
      addFlag(flags, 'المتبرع "${d["name"]}" جه بعد سطر النية - راجعه');
    }
    final donor = <String, dynamic>{
      "title1": d["t1"],
      "title2": d["t2"],
      "name": str_(d["name"]) + relSfx + sfx,
      "gender": "",
      "hint": genderHint(str_(d["t1"]), str_(d["t2"])).isNotEmpty
          ? genderHint(str_(d["t1"]), str_(d["t2"]))
          : (child["state"] == 1 ? str_(child["hint"]) : ""),
      "_oid": _donorOid++,
    };
    if (fromSticky) donor["_st"] = true;
    donors.add(donor);
    if (child["state"] == 1) {
      child["state"] = 2;
      child["last"] = donor;
    }
    if (d["_rt"] != null && str_(d["_rt"]).isNotEmpty) {
      donor["_rahma_title"] = d["_rt"];
    }
    if (str_(d["rahma"]).isNotEmpty) {
      if (str_(d["name"]).contains("وزوجت") &&
          norm(str_(d["rahma"])).contains("رحمها") &&
          str_(donor["title1"]).isEmpty) {
        donor["title1"] = "المغفور لهما";
        donor["_rahma_title"] = d["rahma"];
      } else {
        donor["name"] =
            str_(donor["name"]) + " - " + stripChars(str_(d["rahma"]), " ()-");
      }
    }
  }

  void processDonorCandidate(String part,
      {bool fromRest = false, bool pointer = false}) {
    part = part.replaceAll(EMOJI_RE, "").trim();
    part = reSubPlain(
        RegExp(r"^\s*[0-9٠-٩]+\s*(?:[-–).]+|//+)\s*"), part, "");
    if (reSearch(HAS_LETTER, part) == null) return;
    // لقب الطفل/الأطفال مع اسم بعد الشرطة المائلة
    if (reMatch(
            RegExp(
                r"^\s*(?:للاطفال|الاطفال|للطفل|الطفل|للطفله|الطفله)(?![ء-ي])\s*/"),
            norm(part)) !=
        null) {
    final d = parseDonorText(part);
      appendParsedDonor(d, fromRest: fromRest);
      return;
    }
    final pieces = splitCommaAnd(part);
    if (pieces.length > 1) {
      for (final pc in pieces) {
        addDonorText(pc, fromRest: fromRest);
      }
      return;
    }
    final mp = splitMarhoumAnd(part);
    if (mp.length > 1) {
      var right = mp[1];
      if (isDeceasedT1(str_(sticky["t1"]))) {
        sticky["t1"] = "المغفور لهم";
        final hm = reMatch(MARHOUM_HEAD_RE, norm(right));
        if (hm != null) right = sl(right, hm.end).trim();
        addFlag(flags,
            'السطر "${ws(part).join(" ")}" اتقسم لمتبرعين ("و المرحوم" = متبرع '
            'تاني) واتحط للاتنين اللقب الأول "المغفور لهم" - راجعه');
      } else {
        addFlag(flags,
            'السطر "${ws(part).join(" ")}" اتقسم لمتبرعين ("و المرحوم" = متبرع '
            'تاني) - راجعه');
      }
      for (final pc in [mp[0], right]) {
        addDonorText(pc, fromRest: fromRest);
      }
      return;
    }
    final mf = reMatch(_FAMILY_SPLIT_RE, part.trim());
    if (mf != null) {
      addFlag(flags,
          'السطر "${ws(part).join(" ")}" اتقسم لمتبرعين ("وأسرته/وأهله" في سطر '
          'لوحده) - راجعه');
      for (final pc in [mf.group(1)!.trim(), mf.group(2)!.trim()]) {
        addDonorText(pc, fromRest: fromRest);
      }
      return;
    }
    var key = _cmp(part);
    if (fromRest) {
      restKeys.add(key);
    } else if (restKeys.contains(key)) {
      addFlag(flags,
          'الاسم "$part" متكرر في سطر العدد والنوع والغرض - اتحذف التكرار');
      return;
    }
    if (memIgnored.contains(key) || reSearch(SYSTEM_RE, part) != null) return;
    // سطر دعاء/شكر كامل
    if (startsDua(part)) {
      final th = thanksIntention(part);
      if (th.isNotEmpty) thanksInt.add(th);
      noteAdd(part);
      child["state"] = 0;
      child["hint"] = "";
      child["last"] = null;
      return;
    }
    if (reSearch(INT_RE, norm(part)) == null &&
        (isParenNote(part) ||
            (donors.isNotEmpty && looksLikeSentence(part)) ||
            isDetailLine(part, donors.isNotEmpty))) {
      noteAdd(part);
      final nt = ws(norm(part));
      if (nt.isNotEmpty &&
          DETAIL_FIRST_WORDS.contains(nt[0]) &&
          reSearch(RegExp(r"[0-9]"), part) == null) {
        state.awaitDate = true;
      }
      child["state"] = 0;
      child["hint"] = "";
      child["last"] = null;
      return;
    }
    if (const {"بنت", "ولد", "ابن"}.contains(stripChars(norm(part), " .،:/"))) {
      return;
    }
    final pt = ws(norm(part));
    if (pt.isNotEmpty &&
        pt.contains("عن") &&
        pt.every((w) => _PURPOSE_ONLY.contains(w))) {
      return;
    }
    if (pt.isNotEmpty && REASON_FIRST_WORDS.contains(pt[0])) {
      noteAdd((fromRest ? "عن " : "") + part);
      child["state"] = 0;
      child["hint"] = "";
      child["last"] = null;
      return;
    }
    // "ل احمد هنداوي" -> الاسم من غير "ل"
    final tk = part.split(RegExp(r"\s+")).where((t) => t.isNotEmpty).toList();
    if (tk.length >= 3 && norm(tk[0]) == "ل") {
      part = tk.sublist(1).join(" ");
      key = _cmp(part);
    } else {
      for (var i = 2; i < tk.length - 1; i++) {
        if (norm(tk[i]) == "ل" &&
            (tk.length - i >= 4 ||
                tk.sublist(i).any((w) => SENT_WORDS.contains(norm(w))))) {
          noteAdd(tk.sublist(i).join(" "));
          part = tk.sublist(0, i).join(" ");
          key = _cmp(part);
          break;
        }
      }
    }
    // "اسم / وفداء عن X"
    if (part.contains(" / ")) {
      final idx = part.indexOf(" / ");
      final l = sl(part, 0, idx), r = sl(part, idx + 3);
      if (reSearch(HAS_LETTER, l) != null && ws(norm(r)).contains("عن")) {
        noteAdd(r.trim());
        part = l.trim();
        key = _cmp(part);
      }
    }
    // تفاصيل تنفيذ في آخر الاسم
    final mt = reSearch(EXEC_TAIL_RE, part);
    if (mt != null && reSearch(HAS_LETTER, sl(part, 0, mt.start)) != null) {
      addFlag(flags,
          'اتحذف من اسم "${sl(part, 0, mt.start).trim()}" الجزء '
          '"${mt.group(0)!.trim()}" (تفاصيل تنفيذ) - راجعه');
      part = sl(part, 0, mt.start).trim();
      key = _cmp(part);
    }
    // "الطيبين" لوحدها
    if (reMatch(TAYYIB_GROUP_RE, norm(part)) != null) {
      if (ws(norm(part)).join(" ") != "الطيبين") {
        addFlag(flags,
            'اللقب الأول "${ws(part).join(" ")}" اتحول لـ "الطيبين" - راجعه');
      }
      sticky["t1"] = "الطيبين";
      return;
    }
    // اسم + دعاء في نفس السطر
    final sd = splitDuaTail(part);
    if (sd.$2.isNotEmpty &&
        reSearch(HAS_LETTER, sd.$1) != null &&
        !isDuaText(sd.$1) &&
        !memNotes.contains(_cmp(sd.$1))) {
      nameTails.items.add(sd.$2.trim());
      nameTails.heads[sd.$2.trim()] = sd.$1;
      noteAdd(sd.$2);
      part = sd.$1;
      key = _cmp(part);
      if (reMatch(RegExp(r"^\s*الطيب(?:ين|ات)\s*$"), norm(part)) != null) {
        sticky["t1"] = "الطيبين";
        return;
      }
    }
    // "ال بيت فلان"
    if (reMatch(RegExp(r"^و?(?:ال|ال|اهل)\s+بيت\s+\S+"), norm(part).trim()) !=
            null &&
        ws(norm(part)).length >= 3) {
      final d = parseDonorText(part);
      appendParsedDonor(d, fromRest: fromRest);
      return;
    }
    // دعاء / ملاحظة
    final npart = norm(part).trim();
    if (memNotes.contains(key) ||
        isDuaText(part) ||
        reSearch(NOTE_SINGLE_RE, npart) != null ||
        reMatch(GROUP_LABEL_RE, npart) != null ||
        npart == "و" ||
        npart == "او") {
      if (npart == "و" || npart == "او") return;
      if (reFullmatch(RegExp(r"(?:عقيقه|صدقه|نذر|روح)[\s.،:]*"), npart) !=
          null) {
        return;
      }
      final cleaned = removeNorm(part, BIDN_RE).$1.trim();
      noteAdd(cleaned.isNotEmpty ? cleaned : part);
      child["state"] = 0;
      child["hint"] = "";
      child["last"] = null;
      return;
    }
    // عنوان "اسم الطفل"
    final lm = reMatch(CHILD_LABEL_RE, norm(part));
    if (lm != null) {
      final who = lm.group(1) ?? "";
      child["state"] = 1;
      child["hint"] = childHint(who);
      child["last"] = null;
      child["t2"] = who.startsWith("الطفل")
          ? (who.endsWith("ه") ? "الطفلة" : "الطفل")
          : "";
      part = sl(part, lm.end).trim();
      if (reSearch(HAS_LETTER, part) == null) return;
    }
    if (donors.isNotEmpty &&
        isLocationLine(part) &&
        !(pointer && _nameAfterPointer(part))) {
      noteAdd(ws(part.replaceAll("_", " ")).join(" "));
      return;
    }
    final d = parseDonorText(part);
    appendParsedDonor(d, fromRest: fromRest);
  }

  addDonorText = (String text, {bool fromRest = false}) {
    // "فداء وبركة بإذن الله عن سيارة"
    final fm = reMatch(_INT_REASON_LINE_RE, norm(text));
    if (fm != null && reSearch(HAS_LETTER, fm.group(2)!) != null) {
      for (final wm in RegExp(
              r"(?<![ء-ي])و?(فداء|فدو|فديه|بركه|ستر|حفظ|شفاء)(?![ء-ي])")
          .allMatches(fm.group(1)!)) {
        intNew(_INT_REASON_CANON[wm.group(1)]!);
      }
      var t = ws(text).join(" ");
      for (final o in [
        ("بركه", "بركة"),
        ("سياره", "سيارة"),
        ("العربيه", "العربية")
      ]) {
        t = t.replaceAll(o.$1, o.$2);
      }
      noteAdd(t);
      child["state"] = 0;
      child["hint"] = "";
      child["last"] = null;
      return;
    }
    if (text.trim().isNotEmpty &&
        reMatch(RegExp(r"^\s*(?:ابن|ابنة|ابنه|بنت)\s*/\s*\S"), text) != null) {
      text = reSub(RegExp(r"^(\s*(?:ابن|ابنة|ابنه|بنت))\s*/\s*"), text,
          (m) => "${m.group(1)} ");
    }
    if (reMatch(GIFT_LINE_RE, norm(text)) != null) return;
    if (reMatch(REL_LINE_RE, norm(text)) != null) {
      final t = ws(text.replaceAll("/", " ")).join(" ");
      if (notes.isNotEmpty && notes.last == "من") {
        notes[notes.length - 1] = "من " + t;
      } else {
        noteAdd(t);
      }
      return;
    }
    final km = reMatch(KULLA_RE, norm(text));
    if (km != null) {
      sticky["t1"] = km.group(1);
      return;
    }
    final om = reMatch(OCCASION_RE, norm(text));
    if (om != null) {
      final gs = groupSpan(om, 1);
      noteAdd(ws(sl(text, 0, gs.$2)).join(" "));
      text = sl(text, om.end);
      if (reSearch(HAS_LETTER, text) == null) return;
    }
    final pc = reMatch(PURPOSE_CLAUSE_RE, norm(text));
    if (pc != null) {
      intNew(pc.group(1)!.startsWith("صدق") ? "صدقة" : "الفداء");
      text = sl(text, pc.end);
      if (reSearch(HAS_LETTER, text) == null) return;
    }
    // "لدفع البلاء عن المتصدق"
    final cm = reMatch(ANON_CLAUSE_RE, norm(text));
    if (cm != null) {
      final g1 = groupSpan(cm, 1), g2 = groupSpan(cm, 2);
      intNew(cleanIntentionClause(sl(text, 0, g1.$2)));
      text = sl(text, g2.$1, g2.$2);
    }
    final me = reMatch(
        RegExp("\\s*(?:$_EAT_WORDS)\\s+عن(?=[\\s/:.…،,؛]|\$)"), norm(text));
    if (me != null) text = sl(text, me.end);
    text = reSubPlain(RegExp(r"^\s*عن(?=[\s/:.…،,؛]|$)"), text, " ");
    text = reSubPlain(RegExp(r"^\s*كل\s+من(?=\s|$)"), text, " ");
    if (fromRest) {
      text = reSubPlain(RegExp(r"^\s*عن\s+(?=\S)"), text, "");
    }
    text = reSubPlain(RegExp(r"^\s*من\s+(?=(?:ال)?(?:مغفور|مرحوم))"), text, " ");
    final stripped = stripChars(norm(text), " .،:/");
    if (stripped == "كل" || stripped == "كلا") return;
    final ptr = reSearch(DONOR_SPLIT, text) != null;
    final parts = <String>[];
    for (final p0 in text.split(DONOR_SPLIT)) {
      parts.addAll(splitSpousePart(p0));
    }
    for (final part in parts) {
      processDonorCandidate(part, fromRest: fromRest, pointer: ptr);
    }
  };
  return addDonorText;
}

// ---------------------------------------------------------------------
// المرحلة الثالثة: الأسطر اللي بعد سطر البداية
// ---------------------------------------------------------------------

Set<String>? _lateIntNounsCache;

Set<String> _lateIntNouns() {
  final c = _lateIntNounsCache;
  if (c != null) return c;
  final words = <String>{};
  for (final ph in INTENT_LINE_PHRASES) {
    words.addAll(ws(ph));
  }
  for (final k in _INT_MASDAR.keys) {
    if (!k.startsWith("ال")) words.add("ال" + k);
  }
  _lateIntNounsCache = words;
  return words;
}

void _parseRecordPostLines(
  List<String> postLines, {
  required List<Map<String, dynamic>> donors,
  required List<String> notes,
  required ParseState state,
  required void Function(String) noteAdd,
  required int? Function(String) intNew,
  required void Function(String) intCont,
  required void Function(String, {bool fromRest}) addDonorText,
  required TailList nameTails,
  required List<String> thanksInt,
  required List<String> intGroups,
  required Map<int, Map<String, dynamic>> intOwner,
  required List<String> flags,
}) {
  state.inNotes = false;
  state.blankSeen = false;
  for (var idx = 0; idx < postLines.length; idx++) {
    var s = postLines[idx].trim();
    if (state.awaitDate &&
        reSearch(HAS_LETTER, s) == null &&
        reFullmatch(RegExp(r"[0-9٠-٩/\-. ]+"), s) != null &&
        reSearch(RegExp(r"[0-9٠-٩]"), s) != null) {
      noteAdd(s);
      state.awaitDate = false;
      continue;
    }
    if (donors.isNotEmpty &&
        reFullmatch(DATE_ONLY_RE, s) != null &&
        reSearch(SYSTEM_RE, s) == null) {
      noteAdd(s);
      continue;
    }
    if (reSearch(HAS_LETTER, s) == null || reSearch(SYSTEM_RE, s) != null) {
      if (state.inInt && reSearch(HAS_LETTER, s) == null) {
        state.blankSeen = true;
      }
      continue;
    }
    var nl = norm(s);
    if (reSearch(URGENT_RE, nl) != null || reSearch(ORG_RE, nl) != null) {
      continue;
    }
    if (nl.contains("ورقتين")) {
      addFlag(flags, 'فيه ملاحظة "ورقتين منفصلين" - راجعها');
      continue;
    }
    final pointer = reMatch(POINTER_START, s) != null &&
        (sl(s, 0, min(6, s.length)).contains("\u{1F448}") ||
            sl(s, 0, min(6, s.length)).contains("\u{1F449}"));
    if (state.inNotes && !pointer) {
      final nt = ws(nl)
          .map((t) => stripChars(t, ".,،:;"))
          .where((t) => t.isNotEmpty)
          .toList();
      if (nt.isNotEmpty &&
          KNOWN_TITLE_TOKENS.contains(nt[0]) &&
          nt.length <= 5 &&
          !isDuaText(s) &&
          !startsDua(s) &&
          !isNoteLine(nl) &&
          !isDetailLine(s, donors.isNotEmpty) &&
          reSearch(INT_RE, nl) == null) {
        state.inNotes = false;
      } else {
        noteAdd(s);
        continue;
      }
    }
    if (state.inNotes && pointer) state.inNotes = false;
    if (nl.startsWith("اهداء")) {
      noteAdd(s);
      continue;
    }
    // "صدقة بالشفاء ..." متأخرة = ملاحظة
    if (!state.inInt && !pointer) {
      final tk = ws(nl);
      if (tk.length >= 2 &&
          reFullmatch(PURPOSE_START_RE, stripChars(tk[0], ".,،:;")) != null &&
          tk[1].startsWith("بال") &&
          _lateIntNouns().contains("ال" + sl(tk[1], 3))) {
        noteAdd(s);
        continue;
      }
    }
    if (!state.inInt &&
        !pointer &&
        reFullmatch(
            RegExp(
                r"\(?\s*(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله(?:\s+علي(?:ه|ها|هم|هما))?"
                r"(?:\s+و?عن)?\s*\)?[\s.]*"),
            nl) !=
            null) {
      state.inNotes = true;
      state.inNotesFlag = true;
      noteAdd(s);
      continue;
    }
    if (!state.inInt &&
        !pointer &&
        reMatch(
                RegExp(
                    r"(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله(?:\s+(?:علي(?:ه|ها|هم|هما)|رحمه|واسعه|وعن))*\s*[.]*(?:\s|$)"),
                nl) !=
            null &&
        reSearch(
                RegExp(
                    r"(?:رحمه|رحمها|رحمهم|رحمهما)\s+الله\s+(?!علي|رحمه|واسعه|وعن)\S"),
                nl) ==
            null) {
      state.inNotes = true;
      state.inNotesFlag = true;
      noteAdd(s);
      continue;
    }
    if (!state.inInt && !pointer) {
      if (startsDua(s)) {
        final th = thanksIntention(s);
        if (th.isNotEmpty) thanksInt.add(th);
        if (donors.length == 1) {
          nameTails.items.add(s.trim());
          nameTails.heads[s.trim()] = str_(donors.last["name"]);
        }
        state.inNotes = true;
        noteAdd(s);
        continue;
      }
      if (donors.isNotEmpty && isIntentionLine(s)) {
        intNew(s);
        state.inNotes = true;
        noteAdd(s);
        continue;
      }
    }
    if (!state.inInt && !pointer) {
      final lbl = reMatch(RegExp(r"^\s*(?:ملحوظ[هة]|ملاحظ[هة])\s*[:：\-–.]?\s*"), s);
      if (lbl != null && lbl.end < s.length) {
        final rest = sl(s, lbl.end).trim();
        final rt = ws(norm(rest))
            .map((t) => stripChars(t, ".,،:;"))
            .where((t) => t.isNotEmpty)
            .toList();
        if (rt.isNotEmpty &&
            KNOWN_TITLE_TOKENS.contains(rt[0]) &&
            !isDuaText(rest)) {
          s = rest;
          nl = norm(rest);
        } else {
          noteAdd(s);
          continue;
        }
      }
    }
    if (!state.inInt &&
        !pointer &&
        reSearch(INT_RE, nl) == null &&
        (isParenNote(s) ||
            (donors.isNotEmpty && looksLikeSentence(s)) ||
            isDetailLine(s, donors.isNotEmpty))) {
      noteAdd(s);
      final ntk = ws(nl);
      if (ntk.isNotEmpty &&
          DETAIL_FIRST_WORDS.contains(ntk[0]) &&
          reSearch(RegExp(r"[0-9]"), s) == null) {
        state.awaitDate = true;
      }
      continue;
    }
    // اسم + دعاء في نفس السطر
    if (!state.inInt && reSearch(INT_RE, nl) == null) {
      final sd = splitDuaTail(s);
      if (sd.$2.isNotEmpty &&
          reSearch(HAS_LETTER, sd.$1) != null &&
          !isDuaText(sd.$1) &&
          !isNoteLine(norm(sd.$1))) {
        nameTails.items.add(sd.$2.trim());
        nameTails.heads[sd.$2.trim()] = sd.$1;
        noteAdd(sd.$2);
        s = sd.$1;
        nl = norm(s);
      }
    }
    if (isNoteLine(nl) &&
        !(state.inInt && reSearch(AN_TOKEN, nl) != null)) {
      state.inNotes = true;
      state.inNotesFlag = true;
      noteAdd(s);
      continue;
    }

    if (state.inInt) {
      if (pointer) {
        state.inInt = false;
      } else {
        final toks = AN_TOKEN.allMatches(nl).toList();
        if (toks.isNotEmpty) {
          final t = toks.last;
          intCont(sl(s, 0, t.start));
          state.inInt = false;
          if (sl(s, t.end).trim().isNotEmpty) {
            addDonorText(sl(s, t.end));
          }
        } else if (intGroups.isEmpty &&
            ws(norm(s)).isNotEmpty &&
            !INTENT_START_WORDS.contains(ws(norm(s))[0]) &&
            !postLines
                .sublist(idx + 1)
                .any((x) => reSearch(AN_TOKEN, norm(x)) != null)) {
          state.inInt = false;
          addDonorText(s);
        } else if (state.blankSeen &&
            intGroups.isNotEmpty &&
            !postLines
                .sublist(idx + 1)
                .any((x) => reSearch(AN_TOKEN, norm(x)) != null)) {
          state.inInt = false;
          state.blankSeen = false;
          addDonorText(s);
        } else {
          state.blankSeen = false;
          intCont(s);
        }
        continue;
      }
    }

    final mi = reSearch(INT_RE, nl);
    if (mi != null) {
      final headTxt = sl(s, 0, mi.start);
      final nameBefore =
          reSearch(RegExp(r"[ء-ي]{2,}"), headTxt) != null;
      final nBefore = donors.length;
      if (nameBefore) addDonorText(headTxt);
      final seg = sl(s, mi.end), segNl = sl(nl, mi.end);
      if (nameBefore && reSearch(AN_TOKEN, segNl) == null) {
        final gi = intNew(seg);
        if (gi != null && donors.length == nBefore + 1) {
          intOwner[gi] = donors.last;
        }
        continue;
      }
      if (donors.isEmpty) {
        final toks = AN_TOKEN.allMatches(segNl).toList();
        if (toks.isNotEmpty) {
          final t = toks.last;
          intNew(sl(seg, 0, t.start));
          if (sl(seg, t.end).trim().isNotEmpty) {
            addDonorText(sl(seg, t.end));
          }
        } else {
          intNew(seg);
          state.inInt = true;
        }
      } else {
        final gi = intNew(seg);
        state.intSeen = true;
        state.intPos = notes.length;
        if (seg.contains("/") &&
            (gi == null || intGroups[gi].contains("/"))) {
          addFlag(flags, 'النية جت بعد الأسماء وفيها "/" - راجعها');
        }
      }
      continue;
    }

    if (RegExp(r"[0-9]").allMatches(s).length >= 9) {
      noteAdd(s);
      continue;
    }
    final ft = ws(nl)
        .map((t) => stripChars(t, ".,،:;"))
        .where((t) => t.isNotEmpty)
        .toList();
    if (ft.isNotEmpty && PAYMENT_FIRST_WORDS.contains(ft[0])) {
      noteAdd(s);
      continue;
    }
    addDonorText(s);
  }
}

// ---------------------------------------------------------------------
// الغرض/النية المتأخرين في الملاحظات
// ---------------------------------------------------------------------

String pullLatePurposeIntention(
    List<String> notes, List<String> intGroups, bool purposeMissing) {
  var purpose = "";
  if (purposeMissing) {
    for (var i = 0; i < notes.length; i++) {
      final nt = notes[i];
      final mt = reMatch(RegExp(r"\s*(\S+)\s*(.*)$", dotAll: true), nt);
      if (mt == null) continue;
      final pm = reFullmatch(
          PURPOSE_START_RE, stripChars(norm(mt.group(1)!), ".,،:;"));
      if (pm != null) {
        purpose = PURPOSE_CANON[pm.group(1)] ?? "";
        final rest = mt.group(2)!.trim();
        if (rest.isNotEmpty) {
          notes[i] = rest;
        } else {
          notes.removeAt(i);
        }
        break;
      }
    }
  }
  if (intGroups.isEmpty) {
    final nouns = _lateIntNouns();
    for (var i = 0; i < notes.length; i++) {
      final nt = notes[i];
      final mt = reMatch(RegExp(r"\s*(\S+)"), nt);
      if (mt == null) continue;
      final w0 = stripChars(norm(mt.group(1)!), ".,،:;");
      if (!(w0.startsWith("بال") && nouns.contains("ال" + sl(w0, 3)))) {
        continue;
      }
      var body = nt.trim();
      if (body.startsWith("ب")) body = sl(body, 1);
      final mtail = reSearch(_LATE_TAIL_RE, norm(body));
      String intText, tail;
      if (mtail != null) {
        intText = sl(body, 0, mtail.start);
        tail = sl(body, mtail.start);
      } else {
        intText = body;
        tail = "";
      }
      intText = stripChars(intText, " .,،:;-");
      if (intText.isEmpty) continue;
      intGroups.add(intText);
      tail = tail.trim();
      if (tail.isNotEmpty) {
        notes[i] = tail;
      } else {
        notes.removeAt(i);
      }
      break;
    }
  }
  return purpose;
}

bool _isCollectiveName(String? name) {
  final n = norm(name ?? "").trim();
  return reMatch(RegExp(r"^(?:اهل|بيت|البيت|عائله|اسره|ال\s*بيت|جماعه)"), n) !=
          null ||
      n.contains("من الاطباء");
}

List<String> _filterIntentsForPurpose(List<String> picked, String? purpose) {
  final p = (purpose ?? "").trim();
  if (p == "نذر") return [];
  if (p == "عقيقة") return picked.where((x) => norm(x).contains("شفا")).toList();
  return List<String>.from(picked);
}

bool _duaToField(List<String> picked, List<String> usedTails,
    List<String> notes, List<String> flags, List<String>? fieldOut,
    {String? purpose}) {
  if (fieldOut == null) return false;
  picked = _filterIntentsForPurpose(picked, purpose);
  if (picked.isEmpty) return false;
  fieldOut.add(picked[0] + picked.sublist(1, min(2, picked.length)).map((p) => " و" + p).join());
  if (picked.length <= 2) {
    notes.removeWhere((n) => usedTails.contains(n.trim()));
  } else {
    addFlag(flags,
        'النوايا أكتر من اتنين - اتاخد "${fieldOut[0]}" والنص الكامل فضل في الملاحظات');
  }
  addFlag(flags, "النية اتاخدت من الدعاء اللي في الملاحظات - راجعها");
  return true;
}

bool assignDuaIntentions(
  List<Map<String, dynamic>> donors,
  List<String> intGroups,
  List<String> notes,
  TailList nameTails,
  List<String> flags,
  void Function(String) noteAdd,
  void Function(String) noteAtInt, {
  Map<int, List<dynamic>>? owned,
  List<String>? fieldOut,
  String? purpose,
}) {
  final heads = nameTails.heads;
  if (heads.isEmpty) return false;
  owned ??= <int, List<dynamic>>{};
  final ownedIds = owned.values.map((v) => (v[0] as Map<String, dynamic>)["_oid"] as int).toSet();
  final own = <int, String>{};
  final ownAll = <int, List<String>>{};
  final usedTails = <String>[];
  for (final e in heads.entries) {
    final tail = e.key, head = e.value;
    final hc = _cmp(head);
    for (final d in donors) {
      final oid = d["_oid"] as int;
      if (ownedIds.contains(oid)) continue;
      final dc = _cmp(str_(d["name"]));
      if (hc.isNotEmpty && (hc == dc || dc.contains(hc) || hc.contains(dc))) {
        final picked = pickDuaIntentions(_cmp(tail));
        if (picked.isNotEmpty) {
          own[oid] = picked[0] +
              picked.sublist(1, min(2, picked.length)).map((p) => " و" + p).join();
          ownAll[oid] = picked;
          usedTails.add(tail);
        }
        break;
      }
    }
  }
  if (own.isEmpty) return false;
  final rest = donors
      .where((d) =>
          !own.containsKey(d["_oid"]) && !ownedIds.contains(d["_oid"]))
      .toList();
  if (donors.length == 1 && ownedIds.isEmpty) {
    if (intGroups.isNotEmpty) return false;
    if (_isCollectiveName(str_(donors[0]["name"]))) return false;
    return _duaToField(ownAll[donors[0]["_oid"]]!, usedTails, notes, flags,
        fieldOut,
        purpose: purpose);
  }
  if (donors.length < 2) return false;
  if (rest.isEmpty &&
      ownedIds.isEmpty &&
      fieldOut != null &&
      ownAll.length == donors.length &&
      ownAll.values.map((v) => v.join("")).toSet().length == 1) {
    return _duaToField(ownAll.values.first, usedTails, notes, flags, fieldOut,
        purpose: purpose);
  }
  if (rest.isNotEmpty) {
    final freeGroups = [
      for (var gi = 0; gi < intGroups.length; gi++)
        if (!owned.containsKey(gi)) intGroups[gi]
    ];
    final general = _resolveIntention(freeGroups,
        flags: flags,
        notes: notes,
        noteAdd: noteAdd,
        noteAtInt: noteAtInt,
        useNotes: false,
        purpose: purpose);
    if (general.isEmpty) return false;
    for (final d in rest) {
      d["intention"] = general;
    }
  } else if (ownedIds.isEmpty) {
    return false;
  }
  for (final d in donors) {
    final oid = d["_oid"] as int;
    if (own.containsKey(oid)) d["intention"] = own[oid];
  }
  notes.removeWhere((n) => usedTails.contains(n.trim()));
  addFlag(flags,
      "النية اتوزعت على المتبرعين (الدعاء جنب الاسم = نية صاحبه) - راجعها");
  return true;
}

// ---------------------------------------------------------------------
// تحليل سجل واحد
// ---------------------------------------------------------------------

Map<String, dynamic> parseRecord(
    List<String> preLines, String startLine, List<String> postLines) {
<<<<<<< HEAD
  final slaughter = <String>[];
  preLines = extractSlaughterLines(preLines, slaughter);
  postLines = extractSlaughterLines(postLines, slaughter);
  // سطر البداية: بنلقط "ضروري ..." بس من غير ما نغيّر السطر
  for (final f in extractSlaughterFromLine(startLine).$2) {
    if (f.isNotEmpty && !slaughter.contains(f)) slaughter.add(f);
  }
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  return isolatedCorrections(() {
    final ctx = RecordContext();
    final flags = ctx.flags, notes = ctx.notes, donors = ctx.donors;
    final intGroups = ctx.intGroups, intOwner = ctx.intOwner;
    final nameTails = ctx.nameTails, restKeys = ctx.restKeys;
    final thanksInt = ctx.thanksInt;
    final sticky = ctx.sticky, pending = ctx.pending, child = ctx.child;
    final state = ctx.state;

    void noteAdd(String s) {
      s = stripChars(s.trim(), "-").trim();
      if (state.fromPending &&
          s.isNotEmpty &&
          (isLocationLine(s) || isDetailLine(s, true))) {
        s = "من " + s;
        state.fromPending = false;
      }
      s = reSubPlain(RegExp(r"\s+عن\s*$"), s, "");
      for (final ab in NOTE_FIXES) {
        if (s.contains(ab.$1)) {
          logFix("الملاحظات", ab.$1, ab.$2);
          s = s.replaceAll(ab.$1, ab.$2);
        }
      }
      if (reSearch(SYSTEM_RE, s) != null) return;
      if (s.isNotEmpty && !notes.contains(s)) notes.add(s);
    }

    final header = _parseRecordHeader(preLines, noteAdd);
    final category = header.$1, coop = header.$2;

    // ---------- سطر البداية ----------
    final st = parseStart(startLine);
    if (LOG_PURPOSE_FIXES) {
      for (final f in (st["fixes"] as List).cast<List<String>>()) {
        logFix(f[0], f[1], f[2]);
      }
    }
    state.inInt = st["open"] == true;

    void Function(String, {bool fromRest})? addDonorTextRef;

    int? intNew(String s) {
      s = s.trim();
      if (")".allMatches(s).length > "(".allMatches(s).length &&
          s.endsWith(")")) {
        s = stripChars(s.trimRight(), ") ").trim();
      }
      if (s.isNotEmpty) {
        final adt = addDonorTextRef;
        if (adt != null) {
          final mChild = reSearch(_CHILD_DONOR_IN_INT_RE, norm(s));
          if (mChild != null) {
            final donorPart = sl(s, mChild.start, mChild.end);
            s = stripChars(
                sl(s, 0, mChild.start) + " " + sl(s, mChild.end), " ،,؛;-");
            adt(donorPart);
          }
        }
        if (s.isNotEmpty) {
          intGroups.add(s);
          return intGroups.length - 1;
        }
      }
      return null;
    }

    void intCont(String s) {
      s = s.trim();
      if (s.isEmpty) return;
      if (intGroups.isNotEmpty) {
        intGroups[intGroups.length - 1] = intGroups.last + " " + s;
      } else {
        intGroups.add(s);
      }
    }

    intNew(str_(st["intention"]));
    if (str_(st["leftover"]).isNotEmpty) {
      if (str_(st["rest"]).trim().isNotEmpty &&
          reMatch(ANON_ONLY_RE, norm(str_(st["rest"]))) != null) {
        intNew(cleanIntentionClause(str_(st["leftover"])));
      } else {
        final lr = processStartLeftover(str_(st["leftover"]));
        if (lr.$2.isNotEmpty) intNew(lr.$2);
        if (lr.$1.isNotEmpty) noteAdd(lr.$1);
      }
    }

    final memNotes = MEMORY["notes"]!.toSet();
    final memIgnored = MEMORY["ignored"]!.toSet();

    void noteAtInt(String s) {
      final core = stripChars(
          reSubPlain(RegExp(r"^بني[هت]\s+"), norm(s), ""), " .");
      final dup = notes.any((x) =>
          stripChars(reSubPlain(RegExp(r"^بني[هت]\s+"), norm(x), ""), " .") ==
          core);
      if (dup) return;
      final n0 = notes.length;
      noteAdd(s);
      if (notes.length > n0 && state.intPos != null && state.intPos! < n0) {
        notes.insert(state.intPos!, notes.removeAt(notes.length - 1));
      }
    }

    final addDonorText = _makeDonorTextParser(
      flags: flags,
      donors: donors,
      notes: notes,
      state: state,
      restKeys: restKeys,
      sticky: sticky,
      pending: pending,
      child: child,
      memNotes: memNotes,
      memIgnored: memIgnored,
      nameTails: nameTails,
      thanksInt: thanksInt,
      noteAdd: noteAdd,
      intNew: intNew,
    );
    addDonorTextRef = addDonorText;

    if (str_(st["rest"]).trim().isNotEmpty) {
      addDonorText(str_(st["rest"]), fromRest: true);
    }

    // ---------- باقي السطور ----------
    _parseRecordPostLines(
      postLines,
      donors: donors,
      notes: notes,
      state: state,
      noteAdd: noteAdd,
      intNew: intNew,
      intCont: intCont,
      addDonorText: addDonorText,
      nameTails: nameTails,
      thanksInt: thanksInt,
      intGroups: intGroups,
      intOwner: intOwner,
      flags: flags,
    );

    // ---------- التجميع والفحص ----------
    if (state.inInt) {
      addFlag(flags, 'النية اتقرأت لآخر الرسالة من غير كلمة "عن" - راجعها');
    }
    if (st["fida"] == true) intGroups.add("الفداء");
    if (thanksInt.isNotEmpty && intGroups.isEmpty) {
      intGroups.add(thanksInt[0]);
    }

    final latePurpose = pullLatePurposeIntention(notes, intGroups,
        st["eat_default"] == true || (st["purposes"] as List).isEmpty);

    final purposes = (st["purposes"] as List).cast<String>();
    final purposeNow =
        latePurpose.isNotEmpty ? latePurpose : (purposes.isNotEmpty ? purposes[0] : "");

    // نوايا مربوطة بمتبرعين
    final owned = <int, List<dynamic>>{};
    intOwner.forEach((gi, dn) {
      final oid = dn["_oid"] as int;
      owned.putIfAbsent(oid, () => [dn, <String>[]]);
      (owned[oid]![1] as List<String>).add(intGroups[gi]);
    });
    final distinct = owned.values
        .map((v) => ws(norm((v[1] as List<String>).join(" "))).join(" "))
        .toSet();
    final fieldOut = <String>[];
    String intention;
    final duaDone = assignDuaIntentions(
        donors, intGroups, notes, nameTails, flags, noteAdd, noteAtInt,
        owned: owned, fieldOut: fieldOut, purpose: purposeNow);
    if (duaDone) {
      for (final v in owned.values) {
        final dn = v[0] as Map<String, dynamic>;
        if (str_(dn["intention"]).isEmpty) {
          dn["intention"] = _resolveIntention(
              (v[1] as List<String>),
              flags: flags,
              notes: notes,
              noteAdd: noteAdd,
              noteAtInt: noteAtInt,
              useNotes: false,
              purpose: purposeNow);
        }
      }
      intention = fieldOut.isNotEmpty ? fieldOut[0] : "";
    } else if (owned.length == 1 && donors.length > 1) {
      for (final v in owned.values) {
        final dn = v[0] as Map<String, dynamic>;
        dn["intention"] = _resolveIntention((v[1] as List<String>),
            flags: flags,
            notes: notes,
            noteAdd: noteAdd,
            noteAtInt: noteAtInt,
            useNotes: false,
            purpose: purposeNow);
      }
      final restGroups = [
        for (var gi = 0; gi < intGroups.length; gi++)
          if (!intOwner.containsKey(gi)) intGroups[gi]
      ];
      intention = restGroups.isNotEmpty
          ? _resolveIntention(restGroups,
              flags: flags,
              notes: notes,
              noteAdd: noteAdd,
              noteAtInt: noteAtInt,
              purpose: purposeNow)
          : "";
    } else if (owned.length >= 2 && distinct.length >= 2) {
      for (final v in owned.values) {
        final dn = v[0] as Map<String, dynamic>;
        dn["intention"] = _resolveIntention((v[1] as List<String>),
            flags: flags,
            notes: notes,
            noteAdd: noteAdd,
            noteAtInt: noteAtInt,
            useNotes: false,
            purpose: purposeNow);
      }
      final restGroups = [
        for (var gi = 0; gi < intGroups.length; gi++)
          if (!intOwner.containsKey(gi)) intGroups[gi]
      ];
      intention = restGroups.isNotEmpty
          ? _resolveIntention(restGroups,
              flags: flags,
              notes: notes,
              noteAdd: noteAdd,
              noteAtInt: noteAtInt,
              purpose: purposeNow)
          : "";
    } else {
      intention = _resolveIntention(intGroups,
          flags: flags,
          notes: notes,
          noteAdd: noteAdd,
          noteAtInt: noteAtInt,
          purpose: purposeNow);
    }

    // قاعدة v9: "تفريج الكرب" مكتوبة صراحة في الدعاء = نية في الخانة، والملاحظات كاملة
    // (حتى لو الدعاء للمتبرع وأهل بيته). بتتطبق بس لو الخانة فاضية ومفيش نية جنب الأسماء.
    if (intention.isEmpty &&
        !donors.any((dn) => str_((dn as Map)["intention"]).isNotEmpty) &&
        notes.any((n) => norm(n).contains("تفريج الكرب"))) {
      intention = "تفريج الكرب";
    }

    _finalizeRecordDonors(donors, notes, flags, nameTails, intention, st);

    return <String, dynamic>{
      "category": category,
      "coop": coop,
      "quantity": str_(st["count"]),
      "animal": st["animal"],
      "purpose": purposeNow,
      "intention": intention,
      "donors": donors,
      "notes": restoreNotes(notes),
      "flags": flags,
<<<<<<< HEAD
      "slaughter": slaughter,
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
    };
  });
}
