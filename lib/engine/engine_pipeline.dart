part of engine;

// ---------------------------------------------------------------------
// تجميع السجلات
// ---------------------------------------------------------------------

List<Map<String, dynamic>> parseBlockRecords(List<String> lines) {
  lines = fixGluedLines(lines);
  lines = joinSplitStart(
      joinLatePurpose(joinOpenIntention(normalizeMultiPurposeLines(lines))));
  final starts = <int>[
    for (var i = 0; i < lines.length; i++)
      if (isStartLine(lines[i])) i
  ];
  if (starts.isEmpty) return [];
  final records = <Map<String, dynamic>>[];
  var pre = lines.sublist(0, starts[0]);
  for (var k = 0; k < starts.length; k++) {
    final si = starts[k];
    final ei = k + 1 < starts.length ? starts[k + 1] : lines.length;
    var seg = lines.sublist(si + 1, ei);
    var nextPre = <String>[];
    if (k + 1 < starts.length) {
      final cut = findCut(seg);
      nextPre = seg.sublist(cut);
      seg = seg.sublist(0, cut);
    }
    records.add(parseRecord(pre, lines[si], seg));
    pre = nextPre;
  }
  return records;
}

bool rescueDonors(Map<String, dynamic> r) {
  return isolatedCorrections(() {
    final taken = <(String, Map<String, dynamic>)>[];
    final rest = <String>[];
    for (final n in (r["notes"] as List).cast<String>()) {
      final nn = norm(n).trim();
      if (reSearch(HAS_LETTER, n) == null ||
          isDuaText(n) ||
          isNoteLine(nn) ||
          reSearch(NOTE_SINGLE_RE, nn) != null ||
          reMatch(GROUP_LABEL_RE, nn) != null ||
          isLocationLine(n) ||
          (ws(nn).length >= 8 &&
              ws(nn).any((t) => SENTENCE_NAME_VERBS.contains(t)))) {
        rest.add(n);
        continue;
      }
      final corrections = _currentCorrections();
      final mark = corrections.length;
      final d = parseDonorText(n);
      if (str_(d["name"]).isEmpty) {
        corrections.removeRange(mark, corrections.length);
        rest.add(n);
        continue;
      }
      taken.add((n, {
        "title1": d["t1"],
        "title2": d["t2"],
        "name": d["name"],
        "gender": "",
        "hint": genderHint(str_(d["t1"]), str_(d["t2"])),
      }));
    }
    if (taken.isEmpty) return false;
    r["donors"] = taken.map((t) => t.$2).toList();
    r["notes"] = rest;
    r["flags"] = (r["flags"] as List)
        .where((f) => f != "مفيش أسماء متبرعين")
        .toList();
    (r["flags"] as List).add(
        "مفيش أسماء متبرعين في الرسالة - الأسماء دي اتاخدت من الملاحظات، "
        "راجعها: " +
            taken.map((t) => '"${t.$1}"').join(" / "));
    (r["flags"] as List).addAll(correctionFlags());
    return true;
  });
}

final List<Map<String, dynamic>> EXCLUDED = <Map<String, dynamic>>[];

(List<Map<String, dynamic>>, int) parseAll(String text, {int startNo = 1}) {
  loadRules();
  loadMemory();
  text = cleanText(text);
  final rawRecords = <Map<String, dynamic>>[];
  var ignored = 0;
  for (final blk in splitMessages(text)) {
    final recs = parseBlockRecords(blk.split("\n"));
    if (recs.isNotEmpty) {
      rawRecords.addAll(recs);
    } else if (reSearch(HAS_LETTER, blk) != null) {
      ignored++;
    }
  }

  EXCLUDED.clear();
  final records = <Map<String, dynamic>>[];
  final seen = <String, int>{};
  for (final r in rawRecords) {
    if ((r["donors"] as List).isEmpty && !rescueDonors(r)) {
      (r["flags"] as List).add("اتشال: مفيش أسماء متبرعين");
      EXCLUDED.add(r);
      continue;
    }
    final donors = (r["donors"] as List).cast<Map<String, dynamic>>();
    final names = donors.map((d) => norm(str_(d["name"]))).toList()..sort();
    final key =
        "${r["animal"]}|${r["purpose"]}|${names.join("|")}";
    if (seen.containsKey(key)) {
      (r["flags"] as List)
          .add("اتشال: مكرر - نفس بيانات السجل رقم ${seen[key]}");
      EXCLUDED.add(r);
      continue;
    }
    r["no"] = startNo + records.length;
    seen[key] = r["no"] as int;
    records.add(r);
  }
  applyMemoryHints(records);
  return (records, ignored);
}

// ---------------------------------------------------------------------
// اللقب الأول المشترك
// ---------------------------------------------------------------------

String recordTitle1(Map<String, dynamic> record) {
  final shared = str_(record["title1"]).trim();
  if (shared.isNotEmpty) return shared;
  final oldValues = <String>[];
  for (final d
      in ((record["donors"] as List?) ?? []).cast<Map<String, dynamic>>()) {
    final t = str_(d["title1"]).trim();
    if (t.isNotEmpty && !oldValues.contains(t)) oldValues.add(t);
  }
  return oldValues.length == 1 ? oldValues[0] : "";
}

Map<String, dynamic> normalizeRecordTitle1(Map<String, dynamic> record) {
  var shared = str_(record["title1"]).trim();
  final donors =
      (((record["donors"] as List?) ?? []).cast<Map<String, dynamic>>());
  final oldValues = <String>[];
  for (final d in donors) {
    final t = str_(d["title1"]).trim();
    if (t.isNotEmpty && !oldValues.contains(t)) oldValues.add(t);
  }
  if (shared.isEmpty && oldValues.length == 1) shared = oldValues[0];
  for (final donor in donors) {
    final oldTitle = str_(donor.remove("title1")).trim();
    if (oldTitle.isEmpty || oldTitle == shared) continue;
    final cur2 = str_(donor["title2"]).trim();
    if (!cur2.contains(oldTitle)) {
      donor["title2"] =
          [oldTitle, cur2].where((p) => p.isNotEmpty).join(" ");
    }
  }
  record["title1"] = shared;
  return record;
}

// ---------------------------------------------------------------------
// الأكواد
// ---------------------------------------------------------------------


String _normAr(String? text) {
  var t = (text ?? "");
  t = t.replaceAll(
      RegExp(
          "[\\u064B-\\u065F\\u0670\\u06D6-\\u06ED\\u0640\\u200B-\\u200F\\uFEFF\\u0000-\\u001F\\s]"),
      "");
  const repl = [
    ("أ", "ا"), ("إ", "ا"), ("آ", "ا"), ("ٱ", "ا"),
    ("ى", "ي"), ("ی", "ي"), ("ئ", "ي"), ("ة", "ه"), ("ک", "ك")
  ];
  for (final ab in repl) {
    t = t.replaceAll(ab.$1, ab.$2);
  }
  return t;
}

String codeCategoryLetter(Map<String, dynamic> record) {
  final category = str_(record["category"]).trim();
  // حرف مخصص من إعدادات الوكيل (تاب قوائم) لو متسجل.
  final custom = str_(readAgentSettings(category)["code_letter"]).trim();
  if (custom.isNotEmpty) return custom.substring(0, 1).toUpperCase();
  final cat = _normAr(category);
  if (cat.contains(_normAr("نور البخاري"))) return "N";
  if (cat.contains(_normAr("ايهاب"))) return "E";
  return "O";
}

String codeLetters(Map<String, dynamic> record) {
  return codeCategoryLetter(record) +
      (CODE_ANIMAL_LETTERS[str_(record["animal"]).trim()] ??
          CODE_UNKNOWN_LETTER) +
      (CODE_PURPOSE_LETTERS[str_(record["purpose"]).trim()] ??
          CODE_UNKNOWN_LETTER);
}

final Random _rng = Random.secure();
const String _HEX = "0123456789ABCDEF";

String makeCode(Map<String, dynamic> record, Set<String> taken,
    [String? dateText]) {
  final now = DateTime.now();
  final dt = dateText ??
      "${now.month.toString().padLeft(2, "0")}${now.day.toString().padLeft(2, "0")}";
  final letters = codeLetters(record);
  while (true) {
    final rnd = String.fromCharCodes(Iterable.generate(
        CODE_RANDOM_LEN, (_) => _HEX.codeUnitAt(_rng.nextInt(16))));
    final code = "$dt-$letters-$rnd";
    if (!taken.contains(code)) return code;
  }
}

void _putCodeFirst(Map<String, dynamic> record, String code) {
  final rest = Map<String, dynamic>.from(record)..remove("code");
  record
    ..clear()
    ..["code"] = code
    ..addAll(rest);
}

bool syncRecordCodes(List<Map<String, dynamic>> records) {
  final taken = records
      .map((r) => str_(r["code"]).trim())
      .where((c) => c.isNotEmpty)
      .toSet();
  final seen = <String>{};
  var changed = false;
  for (final r in records) {
    final old = r["code"];
    final code = str_(old).trim();
    var newCode = code;
    if (code.isEmpty || seen.contains(code)) {
      newCode = makeCode(r, taken);
    } else {
      final parts = code.split("-");
      if (parts.length == 3 && reMatch(CODE_LETTERS_RE, parts[1]) != null) {
        final letters = codeLetters(r);
        if (parts[1] != letters) {
          newCode = "${parts[0]}-$letters-${parts[2]}";
          if (taken.contains(newCode)) newCode = makeCode(r, taken, parts[0]);
        }
      }
    }
    final firstKey = r.isEmpty ? null : r.keys.first;
    if (newCode != str_(old) || firstKey != "code") {
      _putCodeFirst(r, newCode);
      changed = changed || newCode != str_(old);
    }
    taken.add(newCode);
    seen.add(newCode);
  }
  return changed;
}

List<String> codeLines(Map<String, dynamic> record) {
  final code = str_(record["code"]).trim();
  return code.isNotEmpty ? ["$CODE_LINE_LABEL $code"] : <String>[];
}

// ---------------------------------------------------------------------
// الكتابة
// ---------------------------------------------------------------------

String formatRecord(Map<String, dynamic> rec) {
  final lines = <String>["=" * 40];
  final formattedRecord = <String, dynamic>{
    "title1": str_(rec["title1"]),
    "donors": [
      for (final d in ((rec["donors"] as List?) ?? []).cast<Map<String, dynamic>>())
        Map<String, dynamic>.from(d)
    ],
  };
  normalizeRecordTitle1(formattedRecord);
  final formattedDonors =
      (formattedRecord["donors"] as List).cast<Map<String, dynamic>>();
  final sharedTitle1 = str_(formattedRecord["title1"]);
  lines.addAll(codeLines(rec));
  if (!SACRIFICES_FORMAT) lines.add("السجل رقم: ${rec["no"]}");
  for (final lk in [
    ("الفئة", "category"), ("التعاون", "coop"), ("العدد", "quantity"),
    ("النوع", "animal"), ("الغرض", "purpose"), ("النية", "intention"),
  ]) {
    if (str_(rec[lk.$2]).isNotEmpty) {
      lines.add("${lk.$1}: ${rec[lk.$2]}");
    }
  }
  if (sharedTitle1.isNotEmpty) lines.add("اللقب الأول: $sharedTitle1");
  var n = 0;
  for (final d in formattedDonors) {
    n++;
    lines.add("المتبرع رقم $n");
    for (final lk in [
      ("اللقب الثاني", "title2"), ("النوع", "gender"), ("الاسم", "name"),
    ]) {
      if (str_(d[lk.$2]).isNotEmpty) {
        var val = str_(d[lk.$2]);
        if (lk.$2 == "name" && str_(d["intention"]).isNotEmpty) {
          val += " - بنية ${d["intention"]}";
        }
        lines.add("${lk.$1}: $val");
      }
    }
    lines.add("---");
  }
  final notes = ((rec["notes"] as List?) ?? []).cast<String>();
  if (notes.isNotEmpty) {
    if (!SACRIFICES_FORMAT) lines.add("الملاحظات:");
    lines.addAll(notes);
  }
  final flags = ((rec["flags"] as List?) ?? []).cast<String>();
  if (flags.isNotEmpty) {
    lines.add("⚠ للمراجعة: " + flags.join(" | "));
  }
  return lines.join("\n");
}
