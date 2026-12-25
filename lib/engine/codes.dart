part of state;

final List<Map<String, dynamic>> EXCLUDED = <Map<String, dynamic>>[];
// ---------------------------------------------------------------------
// اللقب الأول المشترك
// ---------------------------------------------------------------------

String recordTitle1(Map<String, dynamic> record) {
  // اللقب مصدره واحد: `title` على مستوى السجل.
  return str_(record["title"]).trim();
}

/// الشكل الموحّد للسجل: لقب واحد في `title`، وتمييز المتبرع في `profession`،
/// والملاحظات نص واحد في `body_text`. آمن لو اتنادى أكتر من مرة.
Map<String, dynamic> migrateRecord(Map<String, dynamic> record) {
  var shared = str_(record["title"]).trim();
  if (shared.isEmpty) shared = str_(record["title1"]).trim();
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
    if (oldTitle.isNotEmpty && oldTitle != shared) {
      final cur2 = str_(donor["title2"]).trim();
      if (!cur2.contains(oldTitle)) {
        donor["title2"] =
            [oldTitle, cur2].where((p) => p.isNotEmpty).join(" ");
      }
    }
    final prof = str_(donor["profession"]).trim();
    final t2 = str_(donor["title2"]).trim();
    donor.remove("title2");
    donor["profession"] = prof.isNotEmpty ? prof : t2;
  }
  final body = str_(record["body_text"]).trim();
  if (body.isEmpty) {
    final notes = (record["notes"] as List?) ?? const [];
    final joined = notes
        .map((n) => str_(n).trim())
        .where((n) => n.isNotEmpty)
        .join("\n");
    if (joined.isNotEmpty) record["body_text"] = joined;
  }
  record.remove("title1");
  record.remove("notes");
  record["title"] = shared;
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

// كل التكويد (الشكل، كود الوكيل، الأرقام، العدادات) في كور الراست المشترك
// (donor_core::codes): نفس الكود اللي سطح المكتب بيستخدمه، ومفيش نسخة تانية
// في Dart — أي تعديل في النظام بيوصل للمنصتين مرة واحدة.

/// إعدادات التكويد اللي بتتبعت للمحرك: نفس lists.json (فيه agent_settings).
Map<String, dynamic> _codesOptions() {
  try {
    return _readOptionsData();
  } catch (_) {
    return <String, dynamic>{};
  }
}

/// نقطة النداء الوحيدة للمحرك. لو المكتبة مش محمّلة بنرمي خطأ واضح بدل ما
/// نطلّع أكواد من نسخة تانية.
Map<String, dynamic> _codesCall(Map<String, dynamic> request) {
  final out = CodesBridge.request({...request, "dir": getAppDirectory()});
  if (out == null) {
    throw StateError(
        "التكويد في محرك Rust المشترك (donor_core) والمكتبة مش محمّلة");
  }
  return out;
}

List<Map<String, dynamic>> _recordsFrom(dynamic value) =>
    (((value as List?) ?? const [])).map((e) => Map<String, dynamic>.from(e as Map)).toList();

/// كود الوكيل (حرفين كابيتال، أو "عرفة"): المحفوظ في إعدادات الوكيل ثم المدمج.
String agentCodeFor(Map<String, dynamic> record) => str_(_codesCall({
      "op": "agent_code",
      "record": record,
      "options": _codesOptions(),
    })["agent"]);

/// كود من بادئة ورقم تسلسلي: UW-0412-07.
String codeWithSerial(String pre, int n) =>
    str_(_codesCall({"op": "format", "pre": pre, "n": n})["code"]);

/// commit=false: كود مبدئي وقت التحضير (من غير ما يحرق رقم من العداد)،
/// والعداد بيتثبت لما السجل يتحفظ (syncRecordCodes).
String makeCode(Map<String, dynamic> record, Set<String> taken,
    [String? ddmm, bool commit = false]) {
  return str_(_codesCall({
    "op": "make",
    "record": record,
    "taken": taken.toList(),
    if (ddmm != null) "ddmm": ddmm,
    "commit": commit,
    "options": _codesOptions(),
  })["code"]);
}

/// بيحجز الكود (بعد تأكيد وجوده على الموقع بس).
void commitCodeSerial(Map<String, dynamic> r, String code) {
  _codesCall({"op": "commit", "code": code});
}

Set<String> _storedCodes() {
  try {
    final p = getPaths()["json"]!;
    if (!File(p).existsSync()) return {};
    final raw = jsonDecode(File(p).readAsStringSync());
    if (raw is! List) return {};
    return {
      for (final r in raw)
        if (r is Map && str_(r["code"]).trim().isNotEmpty) str_(r["code"]).trim()
    };
  } catch (_) {
    return {};
  }
}

/// بيدّي كود مبدئي لكل سجل لسه ملوش كود (وقت التحضير من رسائل الواتس).
void assignPreparedCodes(List<Map<String, dynamic>> records) {
  final out = _codesCall({
    "op": "prepared",
    "records": records,
    "stored": _storedCodes().toList(),
    "options": _codesOptions(),
  });
  records
    ..clear()
    ..addAll(_recordsFrom(out["records"]));
}

bool syncRecordCodes(List<Map<String, dynamic>> records) {
  final out = _codesCall({
    "op": "sync",
    "records": records,
    "options": _codesOptions(),
  });
  records
    ..clear()
    ..addAll(_recordsFrom(out["records"]));
  return out["changed"] == true;
}

List<String> codeLines(Map<String, dynamic> record) =>
    (((_codesCall({"op": "code_lines", "record": record})["lines"] as List?) ??
            const []))
        .map((e) => e.toString())
        .toList();


/// قيمة العداد المعروضة لوكيل: أعلى رقم مستخدم الشهر ده أو الرقم اللي ظبطه المستخدم.
int currentSerial(String agent) {
  final out = _codesCall({
    "op": "current_serial",
    "agent": agent,
    "codes": _storedCodes().toList(),
  });
  final n = out["serial"];
  return n is num ? n.toInt() : int.tryParse("$n") ?? 0;
}

/// أكواد وكيل بكود معين + اسم عرض لكل وكيل (للقائمة في خانة العداد).
List<(String, String)> counterAgents() {
  final seen = <String>{};
  final out = <(String, String)>[];
  for (final name in listAgentNames()) {
    final code = agentCodeFor({"category": name});
    if (seen.add(code)) out.add((code, name));
  }
  return out;
}

/// الاستيراد: الكود اللي في الملف بيتتجاهل، وكل سجل بياخد كود جديد بيكمل من
/// أول رقم فاضي للوكيل ده في الشهر (الأرقام المحذوفة من غير رفع بترجع فاضية).
void assignImportCodes(
    List<Map<String, dynamic>> existing, List<Map<String, dynamic>> fresh) {
  final out = _codesCall({
    "op": "import",
    "existing": existing,
    "fresh": fresh,
    "options": _codesOptions(),
  });
  fresh
    ..clear()
    ..addAll(_recordsFrom(out["records"]));
}


// ---------------------------------------------------------------------
// الكتابة
// ---------------------------------------------------------------------

String formatRecord(Map<String, dynamic> rec) {
  final lines = <String>["=" * 40];
  final formattedRecord = <String, dynamic>{
    "title": str_(rec["title"]),
    "donors": [
      for (final d in ((rec["donors"] as List?) ?? []).cast<Map<String, dynamic>>())
        Map<String, dynamic>.from(d)
    ],
  };
  migrateRecord(formattedRecord);
  final formattedDonors =
      (formattedRecord["donors"] as List).cast<Map<String, dynamic>>();
  final sharedTitle1 = str_(formattedRecord["title"]);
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
      ("اللقب الثاني", "profession"), ("النوع", "gender"), ("الاسم", "name"),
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
