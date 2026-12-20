part of state;

// ---------------------------------------------------------------------
// عرض السجلات (بطاقات التطبيق)
// ---------------------------------------------------------------------

List<Map<String, dynamic>> homeRecordFromMessage(
    Map<String, dynamic> m, Set<String> takenCodes) {
  final text = str_(m["text"]);
  if (text.trim().isEmpty || text.startsWith("[رسالة غير نصية")) return [];
  DateTime t;
  try {
    t = DateTime.parse(str_(m["time"]).replaceFirst(" ", "T"));
  } catch (_) {
    t = DateTime.now();
  }
  String two(int v) => v.toString().padLeft(2, "0");
  var who = reSubPlain(
          RegExp(r"[:\\[\\]]"), str_(m["name"]).isNotEmpty ? str_(m["name"]) : str_(m["number"]), " ")
      .trim();
  if (who.isEmpty) who = "؟";
  if (who.isEmpty) who = "؟";
  final raw =
      "[${two(t.hour)}:${two(t.minute)}, ${two(t.day)}/${two(t.month)}/${t.year}] $who: $text";
  loadMemory();
  final savedExcluded = List<Map<String, dynamic>>.from(EXCLUDED);
  List<Map<String, dynamic>> records;
  try {
    records = parseAllRust(raw, startNo: 1).$1;
  } finally {
    EXCLUDED
      ..clear()
      ..addAll(savedExcluded);
  }
  records = records.where((r) => (r["donors"] as List).isNotEmpty).toList();
  for (final r in records) {
    if (str_(r["code"]).isEmpty) {
      r["code"] = makeCode(r, takenCodes, null, false);
    }
    takenCodes.add(str_(r["code"]));
  }
  return records;
}

/// حالة السجل زي ما بتتعرض: محذوف / مرفوع / مراجعة / معتمد.
String recordStatus(Map<String, dynamic> r) {
  if (r['deleted'] == true) return 'محذوف';
  if (r['uploaded'] == true) return 'مرفوع';
  return str_(r['status']).isNotEmpty ? str_(r['status']) : 'معتمد';
}

/// فلتر تبويب السجل: الحالة + الوضع (ذبائح/أضاحي) + كروت الحيوانات.
/// كارت حيوان مختار بيعزل نوعه، وأكتر من كارت = الأنواع دي مع بعض،
/// ومفيش كارت مختار = كل الأنواع.
List<Map<String, dynamic>> filterRecords(
  List<Map<String, dynamic>> records, {
  String status = 'الكل',
  int typeFilter = 0,
  Set<String> animals = const <String>{},
}) {
  return records.where((r) {
    if (status != 'الكل' && recordStatus(r) != status) return false;
    final adahi = str_(r['purpose']).trim() == 'أضحية';
    if (typeFilter == 1 && adahi) return false;
    if (typeFilter == 2 && !adahi) return false;
    if (animals.isNotEmpty &&
        !animals.contains(str_(r['animal']).trim())) {
      return false;
    }
    return true;
  }).toList();
}

List<String> homeCardLines(Map<String, dynamic> appRecord) {
  // سطور العرض من المصدر الوحيد في الكور (card_lines) — نفس السطور اللي
  // الكارت وتبويب الإضافة والـPDF بيرسموها.
  final src = appRecord["card_lines"];
  if (src is List && src.isNotEmpty) {
    final out = <String>[];
    var notesDone = false;
    for (final raw in src) {
      if (raw is! Map) continue;
      final text = str_(raw["text"]).trim();
      if (text.isEmpty) continue;
      if (str_(raw["kind"]) == "note") {
        if (!notesDone) {
          out.add((NOTES_EMOJI + text).trim());
          notesDone = true;
        } else {
          out.add(text);
        }
      } else {
        out.add(text);
      }
    }
    return out;
  }
  final lines = <String>[orgNameFor(appRecord)];
  final coop = str_(appRecord["coop"]).trim();
  if (coop.isNotEmpty) lines.add("$COOP_LABEL $coop");
  lines.add(titleSentence(appRecord));
  final donors = (appRecord["donors"] as List?) ?? [];
  final multi = donors.length > 1;
  for (var i = 0; i < donors.length; i++) {
    final d = donors[i] as Map<String, dynamic>;
    var line = donorLine(d, i == 0);
    final companion = str_(d["companion"]).trim();
    // سجل فيه أكتر من متبرع: المرافق بيفضل بشكل اللي جاي في الرسالة —
    // على نفس سطر صاحبه لو كان معاه، وفي سطر لوحده لو كان لوحده.
    final inline = multi && companion.isNotEmpty && d["companion_inline"] == true;
    if (inline) line = "$line $companion".trim();
    if (line.isNotEmpty) lines.add(line);
    if (companion.isNotEmpty && !inline) lines.add(companion);
  }
  final notes = notesLines(appRecord);
  if (notes.isNotEmpty) {
    lines.add((NOTES_EMOJI + notes[0]).trim());
    lines.addAll(notes.sublist(1));
  }
  return lines;
}

String animalText(String? animal, dynamic quantity) {
  final a = (animal ?? "").trim();
  final n = safeInt(quantity ?? 1, 1) <= 0 ? 1 : safeInt(quantity ?? 1, 1);
  if (n <= 1) return a;
  if (n == 2) return DUALS[a] ?? "$n $a";
  if (n <= 10 && PLURALS.containsKey(a)) return "$n ${PLURALS[a]}";
  return "$n $a";
}

String purposeText(String? purpose) {
  final p = (purpose ?? "").trim();
  if (p.isEmpty || p == "أضحية") return "أضحية";
  if (const {"عقيقة", "نذر", "صدقة"}.contains(p)) return "$p بالاطعام";
  return p;
}

String titleSentence(Map<String, dynamic> record) {
  final override = str_(record["override_title"]).trim();
  if (override.isNotEmpty) return override;
  final donors = (record["donors"] as List?) ?? [];
  final parts = <String>[
    animalText(str_(record["animal"]), record["quantity"] ?? 1),
    purposeText(str_(record["purpose"])),
  ];
  final intention = str_(record["intention"]).trim();
  if (intention.isNotEmpty) parts.add("بنية $intention");
  parts.add(donors.length > 1 ? "عن كلا من" : "عن");
  var t1 = str_(record["title1"]).trim();
  if (t1.isEmpty && donors.isNotEmpty) {
    t1 = str_((donors[0] as Map)["title1"]).trim();
  }
  if (t1.isNotEmpty) {
    if (_normAr(t1).contains(_normAr("المغفور")) &&
        !_normAr(t1).contains(_normAr("بإذن"))) {
      t1 += MARTYR_SUFFIX;
    }
    parts.add(t1);
  }
  final out = parts.where((p) => p.isNotEmpty).join(" ");
  // سطر العنوان في القاعدة بينتهي بنقطتين بعد «عن» / «عن كلا من»
  if (out.isEmpty || out.endsWith(":")) return out;
  return "$out:";
}

String donorLine(Map<String, dynamic> donor, bool first) {
  final name = str_(donor["name"]).trim();
  final t1 = str_(donor["title1"]).trim();
  final t2 = str_(donor["title2"]).trim();
  var head = "";
  if (t1.isNotEmpty && !first) head += t1 + " ";
  if (t2.isNotEmpty) head += t2 + TITLE2_SEPARATOR;
  return (head + name).trim();
}

bool isNoor(Map<String, dynamic> record) {
  return _normAr(str_(record["category"])).contains(_normAr(CATEGORY_NOOR_KEYWORD));
}

String orgNameFor(Map<String, dynamic> record) {
  if (isNoor(record)) return ORG_NAME_NOOR;
  final override = str_(record["org_name_override"]).trim();
  if (override.isNotEmpty) return override;
  return isNoor(record) ? ORG_NAME_NOOR : ORG_NAME;
}

List<String> phonesFor(Map<String, dynamic> record) {
  final override = record["phones_override"];
  if (override is List) {
    final phones = [for (final p in override) p.toString().trim()]
        .where((p) => p.isNotEmpty)
        .toList();
    if (phones.isNotEmpty) return phones;
  }
  if (isNoor(record)) return PHONES_NOOR_ELBOKHARY;
  if (_normAr(str_(record["coop"])).contains(_normAr(COOP_QAWAFEL_KEYWORD))) {
    return PHONES_QAWAFEL;
  }
  if (_normAr(str_(record["category"]))
      .contains(_normAr(CATEGORY_QAWAFEL_KEYWORD))) {
    return PHONES_QAWAFEL;
  }
  return PHONES;
}

int titleRowWords(Map<String, dynamic> record, {bool landscapeCountNiyyaWord = false}) {
  var n = animalText(str_(record["animal"]), record["quantity"] ?? 1).isNotEmpty ? 1 : 0;
  n += ws(purposeText(str_(record["purpose"]))).length;
  final intention = str_(record["intention"]).trim();
  if (intention.isNotEmpty) {
    n += ws(intention).length + (landscapeCountNiyyaWord ? 1 : 0);
  }
  return n;
}

List<String> notesLines(Map<String, dynamic> record) {
  return str_(record["body_text"])
      .split("\n")
      .map((l) => l.trim())
      .where((l) => l.isNotEmpty)
      .toList();
}
