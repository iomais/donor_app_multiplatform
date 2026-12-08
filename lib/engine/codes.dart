part of state;

final List<Map<String, dynamic>> EXCLUDED = <Map<String, dynamic>>[];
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


/// إعدادات التكويد اللي بتتبعت للمحرك: نفس lists.json (فيه agent_settings).
Map<String, dynamic> _codesOptions() {
  try {
    return _readOptionsData();
  } catch (_) {
    return <String, dynamic>{};
  }
}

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

bool isArafaAgent(Map<String, dynamic> record) {
  final c = _normAr(str_(record["category"]));
  return c.contains(_normAr("يوم عرفه"));
}

/// كود الوكيل (حرفين كابيتال، أو "عرفة"): المحفوظ في إعدادات الوكيل ثم المدمج.
String agentCodeFor(Map<String, dynamic> record) {
  final category = str_(record["category"]).trim();
  final st = str_(readAgentSettings(category)["code_letter"]).trim();
  if (st.length >= 2) return st.toUpperCase();
  if (isArafaAgent(record)) return ARAFA_AGENT_CODE;
  final d = agentDefaultFor(category);
  if (d != null) return d.code;
  return (readCodeRules()["unknown_agent"] ?? "XX").toString();
}

String _rule(String key, String name, String defKey) {
  final r = readCodeRules();
  final m = r[key];
  if (m is Map && m[name] != null) return m[name].toString();
  return (r[defKey] ?? "").toString();
}

String _animalLower(Map<String, dynamic> r) =>
    _rule("animal_letter", str_(r["animal"]).trim(), "animal_default");
String _purposeDigit(Map<String, dynamic> r) =>
    _rule("purpose_digit", str_(r["purpose"]).trim(), "purpose_default");
String _animalAr(Map<String, dynamic> r) =>
    _rule("arafa_animal", str_(r["animal"]).trim(), "arafa_animal_default");
String _purposeAr(Map<String, dynamic> r) =>
    _rule("arafa_purpose", str_(r["purpose"]).trim(), "arafa_purpose_default");

String _monthName(DateTime d) {
  final m = readCodeRules()["months"];
  if (m is List && m.length == 12) return m[d.month - 1].toString();
  return (CODE_RULES_DEFAULT["months"] as List)[d.month - 1].toString();
}

String _ddmm(DateTime d) =>
    "${d.day.toString().padLeft(2, "0")}${d.month.toString().padLeft(2, "0")}";

String codeWithSerial(String pre, int n) =>
    "$pre-${n.toString().padLeft(2, "0")}";

/// بادئة الكود بدون الرقم التسلسلي (كود الوكيل-يوم شهر)، ومفتاح العداد.
(String, String) _codePrefix(Map<String, dynamic> r, {String? ddmm}) {
  final now = DateTime.now();
  final pre = "${agentCodeFor(r)}-${ddmm ?? _ddmm(now)}";
  return (pre, "C|${now.year}|$pre");
}

// UW-0412-07 / عرفة-0412-07
final RegExp _CODE_NEW_RE = RegExp(r"^(.+)-(\d{4})-(\d+)$");
// الصيغ القديمة: Dec-UW/k2-1 و عرفة-خ،ص-1
final RegExp _CODE_NORMAL_RE = RegExp(r"^([A-Z][a-z]{2})-(.+?)/([kmn])(\d)-(\d+)$");
final RegExp _CODE_ARAFA_RE = RegExp("^$ARAFA_AGENT_CODE-(.)،(.)-(\\d+)\$");

/// commit=false: كود مبدئي وقت التحضير (من غير ما يحرق رقم من العداد)،
/// والعداد بيتثبت لما السجل يتحفظ (syncRecordCodes).
String makeCode(Map<String, dynamic> record, Set<String> taken,
    [String? ddmm, bool commit = false]) {
  final out = CodesBridge.request({
    'op': 'make',
    'dir': getAppDirectory(),
    'record': record,
    'taken': taken.toList(),
    if (ddmm != null) 'ddmm': ddmm,
    'commit': commit,
    'options': _codesOptions(),
  });
  final code = out?['code'];
  if (code is String && code.isNotEmpty) return code;
  return _makeCodeDart(record, taken, ddmm, commit);
}

/// النسخة الاحتياطية (لو محرك الراست مش متاح).
String _makeCodeDart(Map<String, dynamic> record, Set<String> taken,
    [String? ddmm, bool commit = false]) {
  final (pre, key) = _codePrefix(record, ddmm: ddmm);
  // أول رقم فاضي (بيملا الفجوات بعد حذف سجل غير مرفوع)، وبيتخطى
  // الأرقام المحجوزة (اللي اترفعت) والمستخدمة.
  // الرقم التسلسلي شهري لكل وكيل: أول رقم فاضي في شهر الوكيل ده (من أي يوم)،
  // وبيبدأ من الرقم اللي ظبطه المستخدم لو أكبر.
  final agent = agentCodeFor(record);
  final dd = ddmm ?? _ddmm(DateTime.now());
  final mm = dd.substring(2);
  final used = usedSerials(agent, mm, {...taken, ...reservedCodesForMonth(mm)});
  var n = 1;
  if (mm == _ddmm(DateTime.now()).substring(2)) {
    final f = serialFloor(agent);
    if (f + 1 > n) n = f + 1;
  }
  while (used.contains(n)) {
    n++;
  }
  if (commit) setCounter(key, n);
  return codeWithSerial(pre, n);
}

/// بيحجز الكود (بعد تأكيد وجوده على الموقع بس).
void commitCodeSerial(Map<String, dynamic> r, String code) {
  if (_CODE_NEW_RE.firstMatch(code) == null &&
      _CODE_NORMAL_RE.firstMatch(code) == null &&
      _CODE_ARAFA_RE.firstMatch(code) == null) return;
  final out = CodesBridge.request({
    'op': 'commit',
    'dir': getAppDirectory(),
    'code': code,
  });
  if (out != null) return;
  reserveCode(code);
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
  final out = CodesBridge.request({
    'op': 'prepared',
    'dir': getAppDirectory(),
    'records': records,
    'stored': _storedCodes().toList(),
    'options': _codesOptions(),
  });
  if (out != null && out['records'] is List) {
    final fresh = (out['records'] as List)
        .map((e) => Map<String, dynamic>.from(e as Map))
        .toList();
    records
      ..clear()
      ..addAll(fresh);
    return;
  }
  _assignPreparedCodesDart(records);
}

void _assignPreparedCodesDart(List<Map<String, dynamic>> records) {
  final taken = records
      .map((r) => str_(r["code"]).trim())
      .where((c) => c.isNotEmpty)
      .toSet()
    ..addAll(_storedCodes());
  for (final r in records) {
    if (str_(r["code"]).trim().isNotEmpty) continue;
    final c = makeCode(r, taken, null, false);
    _putCodeFirst(r, c);
    taken.add(c);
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
  final out = CodesBridge.request({
    'op': 'sync',
    'dir': getAppDirectory(),
    'records': records,
    'options': _codesOptions(),
  });
  if (out != null && out['records'] is List) {
    final fresh = (out['records'] as List)
        .map((e) => Map<String, dynamic>.from(e as Map))
        .toList();
    records
      ..clear()
      ..addAll(fresh);
    return out['changed'] == true;
  }
  return _syncRecordCodesDart(records);
}

bool _syncRecordCodesDart(List<Map<String, dynamic>> records) {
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
      final mnew = _CODE_NEW_RE.firstMatch(code);
      final legacy = _CODE_NORMAL_RE.hasMatch(code) ||
          _CODE_ARAFA_RE.hasMatch(code);
      final uploaded = r["uploaded"] == true;
      if (!uploaded) {
        if (legacy) {
          // الكود القديم بيتحول للصيغة الجديدة (غير المرفوع بس)
          newCode = makeCode(r, taken);
        } else if (mnew != null &&
            mnew.group(1) != agentCodeFor(r)) {
          newCode = makeCode(r, taken, mnew.group(2));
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

final RegExp _SERIAL_RE = RegExp(r"^(.+)-(\d{2})(\d{2})-(\d+)$");

/// الأرقام التسلسلية المستخدمة لوكيل في شهر معين (من أي يوم).
Set<int> usedSerials(String agent, String mm, Iterable<String> codes) {
  final out = <int>{};
  for (final c in codes) {
    final m = _SERIAL_RE.firstMatch(c.trim());
    if (m != null && m.group(1) == agent && m.group(3) == mm) {
      final n = int.tryParse(m.group(4)!);
      if (n != null) out.add(n);
    }
  }
  return out;
}

int _maxOf(Set<int> s) => s.isEmpty ? 0 : s.reduce((a, b) => a > b ? a : b);

/// قيمة العداد المعروضة لوكيل: أعلى رقم مستخدم الشهر ده أو الرقم اللي ظبطه المستخدم.
int currentSerial(String agent) {
  final out = CodesBridge.request({
    'op': 'current_serial',
    'dir': getAppDirectory(),
    'agent': agent,
    'codes': _storedCodes().toList(),
  });
  final n = out?['serial'];
  if (n is num) return n.toInt();
  final mm = _ddmm(DateTime.now()).substring(2);
  final used = usedSerials(agent, mm, {..._storedCodes(), ...reservedCodesForMonth(mm)});
  final m = _maxOf(used), f = serialFloor(agent);
  return m > f ? m : f;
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
  final out = CodesBridge.request({
    'op': 'import',
    'dir': getAppDirectory(),
    'existing': existing,
    'fresh': fresh,
    'options': _codesOptions(),
  });
  if (out != null && out['records'] is List) {
    final coded = (out['records'] as List)
        .map((e) => Map<String, dynamic>.from(e as Map))
        .toList();
    fresh
      ..clear()
      ..addAll(coded);
    return;
  }
  _assignImportCodesDart(existing, fresh);
}

void _assignImportCodesDart(
    List<Map<String, dynamic>> existing, List<Map<String, dynamic>> fresh) {
  final taken = <String>{
    for (final r in existing)
      if (str_(r["code"]).trim().isNotEmpty) str_(r["code"]).trim(),
  };
  final mm = _ddmm(DateTime.now()).substring(2);
  for (final r in fresh) {
    final (pre, key) = _codePrefix(r);
    final agent = agentCodeFor(r);
    final used = usedSerials(agent, mm, {...taken, ...reservedCodesForMonth(mm)});
    var n = serialFloor(agent) + 1;
    while (used.contains(n)) {
      n++;
    }
    final code = codeWithSerial(pre, n);
    _putCodeFirst(r, code);
    taken.add(code);
    setCounter(key, n);
  }
}
