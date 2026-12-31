part of state;

// ---------------------------------------------------------------------
// التخزين (نسخة الموبايل: مجلد بيانات قابل للتحديد)
// ---------------------------------------------------------------------

String _appDir = ".";

void setAppDir(String dir) {
  _appDir = dir;
}

String getAppDirectory() => _appDir;

Map<String, String> getPaths() {
  final now = DateTime.now();
  final dataName =
      "sacrifices_${now.year}-${now.month.toString().padLeft(2, "0")}-${now.day.toString().padLeft(2, "0")}";
  return {
    "base": _appDir,
    "json": "$_appDir/$dataName.json",
    "options_json": "$_appDir/lists.json",
    "old_options_json": "$_appDir/options.json",
    "txt": "$_appDir/$dataName.txt",
    "archive": "$_appDir/Archive",
    "counters": "$_appDir/code_counters.json",
    "code_rules": "$_appDir/code_rules.json",
  };
}

/// محتوى lists.json زي ما هو، عشان يتبعت لكور الراست مع كل تحليل.
/// بيتقرأ من الملف كل مرة، فأي تعديل في تبويب قوائم بيوصل للمحلل على طول.
String optionsJsonForCore() {
  try {
    final f = File(getPaths()["options_json"]!);
    Map<String, dynamic> data = <String, dynamic>{};
    if (f.existsSync()) {
      final raw = f.readAsStringSync();
      if (raw.trim().isNotEmpty) {
        final parsed = jsonDecode(raw);
        if (parsed is Map<String, dynamic>) data = parsed;
      }
    }
    // ذاكرة الأسماء بتروح للكور مع الإعدادات، فالمحلل يعرف الأسماء على
    // الأندرويد زي الديسك توب بالظبط.
    data["memory"] = memoryForCore();
    return jsonEncode(data);
  } catch (_) {
    return "{}";
  }
}

void _atomicWriteJson(String path, Object data) {
  final tmpPath = path + ".tmp";
  final f = File(tmpPath);
  f.writeAsStringSync(const JsonEncoder.withIndent("    ").convert(data));
  f.renameSync(path);
}

Map<String, dynamic> loadRules() {
  try {
    final raw = jsonDecode(
        File("${getAppDirectory()}/قواعد_التدريب.json").readAsStringSync());
    RULES = raw is Map<String, dynamic> ? raw : <String, dynamic>{};
  } catch (_) {
    RULES = <String, dynamic>{};
  }
  _rulesVersion++;
  return RULES;
}

// نقل وكلاء الذبائح من الأضاحي + توحيد اسم نور البخاري + إزالة التكرار
void _migrateAgentsV20(Map<String, dynamic> data) {
  const noor = "ذبائح نور البخاري";
  String nk(String x) => x
      .replaceAll(RegExp(r"[\u064B-\u065F\u0670]"), "")
      .replaceAll("ـ", "")
      .replaceAll(RegExp(r"\s+"), " ")
      .trim();
  String canon(String x) {
    final k = nk(x);
    if (k.contains("نور البخاري")) return noor;
    return x.trim();
  }
  const moved = ["ذبائح امه واحده", "ذبائح يوم عرفه", noor, "ذبائح ش/ايهاب"];
  final dh = <String>[];
  final ad = <String>[];
  for (final v in (data["categories"] as List? ?? [])) {
    final c = canon(v.toString());
    if (c.isNotEmpty && !dh.contains(c)) dh.add(c);
  }
  for (final v in (data["adahi_categories"] as List? ?? [])) {
    final c = canon(v.toString());
    if (c.isEmpty) continue;
    if (moved.contains(c)) {
      if (!dh.contains(c)) dh.add(c);
    } else if (!ad.contains(c)) {
      ad.add(c);
    }
  }
  for (final m in moved) {
    if (!dh.contains(m)) dh.add(m);
  }
  dh.removeWhere((e) => moved.contains(e));
  dh.insertAll(0, moved);
  data["categories"] = dh;
  data["adahi_categories"] = ad;
  final all = data["agent_settings"];
  if (all is Map) {
    final out = <String, dynamic>{};
    all.forEach((k, v) {
      final c = canon(k.toString());
      if (c == noor && out.containsKey(c) && k.toString() != noor) return;
      out[c] = v;
    });
    data["agent_settings"] = out;
  }
  data["agents_v20"] = true;
}

/// دمج جهات التعاون الافتراضية الجديدة: الناقص بس بيتضاف آخر القايمة، من غير
/// ما يمسح أو يعيد ترتيب اللي المستخدم ضافه. واللي هو شاله بنفسه (مسجّل في
/// removed_defaults["coop_options"]) ما بيرجعش تاني.
bool _mergeCoopDefaults(Map<String, dynamic> data) {
  final want = DEFAULTS["coop_options"] ?? const <String>[];
  if (want.isEmpty) return false;
  final removed = <String>{};
  final rd = data["removed_defaults"];
  if (rd is Map && rd["coop_options"] is List) {
    for (final v in rd["coop_options"] as List) {
      final s = v.toString().trim();
      if (s.isNotEmpty) removed.add(s);
    }
  }
  final cur = data["coop_options"];
  final have = <String>[
    if (cur is List)
      for (final v in cur) v.toString(),
  ];
  var changed = cur is! List;
  for (final w in want) {
    final v = w.trim();
    if (v.isEmpty || removed.contains(v) || have.contains(v)) continue;
    have.add(v);
    changed = true;
  }
  if (!changed) return false;
  data["coop_options"] = have;
  return true;
}

void ensureOptionsFile() {
  final paths = getPaths();
  final path = paths["options_json"]!;
  final oldPath = paths["old_options_json"]!;
  if (!File(path).existsSync() && File(oldPath).existsSync()) {
    File(oldPath).renameSync(path);
  }
  if (!File(path).existsSync()) {
    _atomicWriteJson(path, DEFAULTS);
    return;
  }
  try {
    final data =
        jsonDecode(File(path).readAsStringSync()) as Map<String, dynamic>;
    var changed = false;
    final items = data["intentions"];
    if (items is List && items.contains("سعة الرزق")) {
      if (items.contains("زيادة الرزق")) {
        items.removeWhere((v) => v == "سعة الرزق");
      } else {
        for (var i = 0; i < items.length; i++) {
          if (items[i] == "سعة الرزق") items[i] = "زيادة الرزق";
        }
      }
      data["intentions"] = items;
      changed = true;
    }
    if (data["agents_v20"] != true) {
      _migrateAgentsV20(data);
      changed = true;
    }
    if (data["agent_defaults_v23"] != true) {
      final all = data["agent_settings"] is Map
          ? Map<String, dynamic>.from(data["agent_settings"] as Map)
          : <String, dynamic>{};
      AGENTS.forEach((name, d) {
        final st = all[name] is Map
            ? Map<String, dynamic>.from(all[name] as Map)
            : <String, dynamic>{};
        if (str_(st["code_letter"]).trim().length < 2) st["code_letter"] = d.code;
        final ph = st["phones"];
        if (!(ph is List && ph.any((p) => p.toString().trim().isNotEmpty)) &&
            d.phones.isNotEmpty) {
          st["phones"] = List<String>.from(d.phones);
        }
        if (str_(st["default_coop"]).trim().isEmpty && d.coop.isNotEmpty) {
          st["default_coop"] = d.coop;
        }
        all[name] = st;
      });
      data["agent_settings"] = all;
      data["agent_defaults_v23"] = true;
      changed = true;
    }
    DEFAULTS.forEach((key, defaultValues) {
      if (!data.containsKey(key)) {
        data[key] = defaultValues;
        changed = true;
      }
    });
    if (_mergeCoopDefaults(data)) changed = true;
    if (changed) _atomicWriteJson(path, data);
  } catch (_) {}
}

// ---------- إعدادات الوكيل للـ PDF (اسم مؤسسة/أرقام/لوجو/متعاون افتراضي) ----------
Map<String, dynamic> _readOptionsData() {
  try {
    ensureOptionsFile();
    final data = jsonDecode(File(getPaths()["options_json"]!).readAsStringSync());
    if (data is Map<String, dynamic>) return data;
  } catch (_) {}
  return <String, dynamic>{};
}

/// الافتراضي المدمج للوكيل (كود/أرقام/متعاون) بالاسم، مع توحيد نور البخاري
/// والمقارنة بدون تشكيل/همزات.
AgentDefault? agentDefaultFor(String name) {
  final n = name.trim();
  if (n.isEmpty) return null;
  final exact = AGENTS[n];
  if (exact != null) return exact;
  final k = _normAr(n);
  if (k.contains(_normAr(CATEGORY_NOOR_KEYWORD))) {
    return AGENTS["ذبائح نور البخاري"];
  }
  for (final e in AGENTS.entries) {
    if (_normAr(e.key) == k) return e.value;
  }
  return null;
}

/// إعدادات الوكيل: المحفوظ بيغلب، والفاضي بيتملا من الافتراضي المدمج.
Map<String, dynamic> readAgentSettings(String category) {
  final data = _readOptionsData();
  final all = data["agent_settings"];
  final out = <String, dynamic>{};
  if (all is Map && all[category] is Map) {
    out.addAll(Map<String, dynamic>.from(all[category] as Map));
  }
  final d = agentDefaultFor(category);
  if (d != null) {
    // كود قديم بحرف واحد (من النسخ السابقة) ما بيتحسبش
    final saved = str_(out["code_letter"]).trim();
    if (saved.length < 2) out["code_letter"] = d.code;
    final ph = out["phones"];
    final hasPh = ph is List && ph.any((p) => p.toString().trim().isNotEmpty);
    if (!hasPh && d.phones.isNotEmpty) out["phones"] = List<String>.from(d.phones);
    if (str_(out["default_coop"]).trim().isEmpty && d.coop.isNotEmpty) {
      out["default_coop"] = d.coop;
    }
  }
  return out;
}

Map<String, dynamic>? _rulesCache;
String? _rulesCachePath;

/// قواعد الكود من code_rules.json (بتتكتب بالافتراضي أول مرة، وأي تعديل فيها بيغلب).
Map<String, dynamic> readCodeRules() {
  final path = getPaths()["code_rules"]!;
  if (_rulesCache != null && _rulesCachePath == path) return _rulesCache!;
  var out = Map<String, dynamic>.from(CODE_RULES_DEFAULT);
  try {
    if (File(path).existsSync()) {
      final d = jsonDecode(File(path).readAsStringSync());
      if (d is Map) {
        d.forEach((k, v) => out["$k"] = v);
      }
    } else {
      _atomicWriteJson(path, CODE_RULES_DEFAULT);
    }
  } catch (_) {}
  _rulesCache = out;
  _rulesCachePath = path;
  return out;
}

// ---------- عدادات الأكواد (كلها في كور الراست: code_counters.json) ----------

/// قيمة عداد خام (للتشخيص والاختبارات).
int peekCounter(String key) =>
    (_codesCall({"op": "counter", "key": key})["value"] as num?)?.toInt() ?? 0;

/// أكواد محجوزة (اترفعت أو موجودة على الموقع): ماينفعش يتعاد استخدامها.
Set<String> reservedCodes() =>
    (((_codesCall({"op": "reserved"})["codes"] as List?) ?? const []))
        .map((e) => e.toString())
        .toSet();

void writeAgentSettings(String category, Map<String, dynamic> settings) {
  final path = getPaths()["options_json"]!;
  ensureOptionsFile();
  final data = _readOptionsData();
  final all = data["agent_settings"];
  final map = all is Map ? Map<String, dynamic>.from(all) : <String, dynamic>{};
  map[category] = settings;
  data["agent_settings"] = map;
  _atomicWriteJson(path, data);
}

/// وكيل الباتش المختار في تبويب «لصق»: بيتحط ترويسة (الوكيل + «بالتعاون مع»
/// الافتراضي بتاعه) على كل سجل جاي من غير ترويسة. محفوظ في lists.json.
String readBatchAgent() => str_(_readOptionsData()["batch_agent"]).trim();

String readBatchCoop() => str_(_readOptionsData()["batch_coop"]).trim();

bool readBatchCoopSet() => _readOptionsData().containsKey("batch_coop");

/// بيتحفظ الوكيل بس. «بالتعاون مع» اليدوي بيتحفظ في `batch_coop` للجلسة،
/// وبيتشال أول تشغيل جديد عشان يرجع افتراضي الوكيل.
void writeBatchAgent(String agent) {
  final path = getPaths()["options_json"]!;
  ensureOptionsFile();
  final data = _readOptionsData();
  data["batch_agent"] = agent;
  _atomicWriteJson(path, data);
}

/// null = مفيش اختيار يدوي (الكور ياخد افتراضي الوكيل)، "" = «بدون تعاون».
void writeBatchCoop(String? coop) {
  final path = getPaths()["options_json"]!;
  ensureOptionsFile();
  final data = _readOptionsData();
  if (coop == null) {
    data.remove("batch_coop");
  } else {
    data["batch_coop"] = coop;
  }
  _atomicWriteJson(path, data);
}

/// أول تشغيل جديد: اختيار «بالتعاون مع» اليدوي بيتشال، فيرجع افتراضي الوكيل.
void clearBatchCoopOnStart() {
  final path = getPaths()["options_json"]!;
  ensureOptionsFile();
  final data = _readOptionsData();
  if (data.containsKey("batch_coop")) {
    data.remove("batch_coop");
    _atomicWriteJson(path, data);
  }
}

List<String> readOptions(String key) {
  List<String> result;
  try {
    ensureOptionsFile();
    final data = jsonDecode(File(getPaths()["options_json"]!).readAsStringSync());
    final values = data is Map<String, dynamic>
        ? data[key] ?? DEFAULTS[key] ?? []
        : DEFAULTS[key] ?? [];
    result = [
      for (final v in (values as List))
        if (v.toString().trim().isNotEmpty) v.toString().trim()
    ];
  } catch (_) {
    result = [for (final v in DEFAULTS[key] ?? <String>[]) if (v.isNotEmpty) v];
  }
  if (BLANK_FIRST_KEYS.contains(key)) result = ["", ...result];
  return result;
}

/// تسجيل اسم المستخدم شاله بنفسه، عشان الدمج ما يرجّعهوش.
void _markRemoved(Map<String, dynamic> data, String key, String value) {
  final all = data["removed_defaults"];
  final map =
      all is Map ? Map<String, dynamic>.from(all) : <String, dynamic>{};
  final list = map[key] is List
      ? List<String>.from((map[key] as List).map((v) => v.toString()))
      : <String>[];
  if (!list.contains(value)) list.add(value);
  map[key] = list;
  data["removed_defaults"] = map;
}

void _unmarkRemoved(Map<String, dynamic> data, String key, String value) {
  final all = data["removed_defaults"];
  if (all is! Map) return;
  final map = Map<String, dynamic>.from(all);
  if (map[key] is! List) return;
  final list = List<String>.from((map[key] as List).map((v) => v.toString()));
  list.removeWhere((v) => v == value);
  if (list.isEmpty) {
    map.remove(key);
  } else {
    map[key] = list;
  }
  data["removed_defaults"] = map;
}

bool addOption(String key, String value) {
  value = value.trim();
  if (value.isEmpty) return false;
  final path = getPaths()["options_json"]!;
  ensureOptionsFile();
  final data =
      jsonDecode(File(path).readAsStringSync()) as Map<String, dynamic>? ??
          Map<String, dynamic>.from(DEFAULTS);
  final current = (data[key] as List?) ?? [];
  if (current.contains(value)) return false;
  current.add(value);
  data[key] = current;
  _unmarkRemoved(data, key, value);
  _atomicWriteJson(path, data);
  return true;
}

bool removeOption(String key, String value) {
  value = value.trim();
  if (value.isEmpty) return false;
  final path = getPaths()["options_json"]!;
  try {
    ensureOptionsFile();
    final data = jsonDecode(File(path).readAsStringSync());
    if (data is! Map<String, dynamic>) return false;
    final current = (data[key] as List?) ?? [];
    if (!current.contains(value)) return false;
    current.remove(value);
    data[key] = current;
    _markRemoved(data, key, value);
    _atomicWriteJson(path, data);
    return true;
  } catch (_) {
    return false;
  }
}

(List<Map<String, dynamic>>?, String?) loadRecords() {
  final path = getPaths()["json"]!;
  if (!File(path).existsSync()) return (<Map<String, dynamic>>[], null);
  try {
    final raw = jsonDecode(File(path).readAsStringSync());
    if (raw is! List) {
      throw const FormatException("محتوى JSON ليس قائمة سجلات صحيحة.");
    }
    final records = raw.map((r) => Map<String, dynamic>.from(r as Map)).toList();
    for (final record in records) {
      migrateRecord(record);
    }
    if (syncRecordCodes(records)) {
      final saved = saveJson(records);
      if (saved.$1) regenerateTxt();
    }
    return (records, null);
  } catch (error) {
    try {
      final now = DateTime.now();
      final ts =
          "${now.year}${now.month.toString().padLeft(2, "0")}${now.day.toString().padLeft(2, "0")}_${now.hour.toString().padLeft(2, "0")}${now.minute.toString().padLeft(2, "0")}${now.second.toString().padLeft(2, "0")}";
      final backup = "$path.corrupt_$ts";
      File(path).copySync(backup);
      return (null,
          "ملف البيانات تالف أو غير قابل للقراءة.\nتم الاحتفاظ بنسخة من الملف باسم:\n${backup.split("/").last}\n\nتفاصيل الخطأ: $error");
    } catch (backupError) {
      return (null,
          "ملف البيانات تالف، وتعذر إنشاء نسخة احتياطية.\nالخطأ: $error\nخطأ النسخ الاحتياطي: $backupError");
    }
  }
}

(bool, String?) saveJson(List<Map<String, dynamic>> records) {
  final path = getPaths()["json"]!;
  try {
    for (final record in records) {
      migrateRecord(record);
    }
    syncRecordCodes(records);
    _atomicWriteJson(path, records);
    return (true, null);
  } catch (error) {
    return (false, error.toString());
  }
}

bool _saveRecordsFile(String path, List<Map<String, dynamic>> records) {
  try {
    for (final record in records) {
      migrateRecord(record);
    }
    syncRecordCodes(records);
    _atomicWriteJson(path, records);
    return true;
  } catch (_) {
    return false;
  }
}

/// بيغيّر كود سجل محفوظ (بعد تصادم مؤكد على الموقع).
bool updateRecordCode(String oldCode, String newCode) {
  final path = getPaths()["json"]!;
  try {
    final raw = jsonDecode(File(path).readAsStringSync());
    if (raw is! List) return false;
    var hit = false;
    final recs = raw.map((r) => Map<String, dynamic>.from(r as Map)).toList();
    for (final r in recs) {
      if (str_(r["code"]).trim() == oldCode.trim()) {
        r["code"] = newCode;
        hit = true;
      }
    }
    if (hit) _atomicWriteJson(path, recs);
    return hit;
  } catch (_) {
    return false;
  }
}

int markRecordsUploaded(List<String> codes, [String? sourcePath]) {
  final codeSet = codes.map((c) => c.trim()).where((c) => c.isNotEmpty).toSet();
  if (codeSet.isEmpty) return 0;
  final nowText = DateTime.now().toIso8601String().split(".").first;
  final todayPath = getPaths()["json"]!;
  final targets = [todayPath];
  if (sourcePath != null &&
      File(sourcePath).existsSync() &&
      sourcePath != todayPath) {
    targets.add(sourcePath);
  }
  var marked = 0;
  for (final path in targets) {
    List<dynamic> records;
    try {
      final raw = jsonDecode(File(path).readAsStringSync());
      if (raw is! List) continue;
      records = raw;
    } catch (_) {
      continue;
    }
    var hits = 0;
    final recs = records.map((r) => Map<String, dynamic>.from(r as Map)).toList();
    for (final record in recs) {
      if (!codeSet.contains(str_(record["code"]).trim())) continue;
      record["uploaded"] = true;
      record["uploaded_at"] = nowText;
      record.remove("deleted");
      record.remove("deleted_at");
      hits++;
    }
    if (hits == 0) continue;
    final saved = path == todayPath
        ? saveJson(recs).$1
        : _saveRecordsFile(path, recs);
    if (saved && path == todayPath) marked += hits;
  }
  return marked;
}

/// بيعلّم السجلات إنها اتحذفت من الموقع (الحالة: محذوف).
int markRecordsDeleted(List<String> codes, [String? sourcePath]) {
  final codeSet = codes.map((c) => c.trim()).where((c) => c.isNotEmpty).toSet();
  if (codeSet.isEmpty) return 0;
  final nowText = DateTime.now().toIso8601String().split(".").first;
  final todayPath = getPaths()["json"]!;
  final targets = [todayPath];
  if (sourcePath != null &&
      File(sourcePath).existsSync() &&
      sourcePath != todayPath) {
    targets.add(sourcePath);
  }
  var marked = 0;
  for (final path in targets) {
    List<dynamic> records;
    try {
      final raw = jsonDecode(File(path).readAsStringSync());
      if (raw is! List) continue;
      records = raw;
    } catch (_) {
      continue;
    }
    var hits = 0;
    final recs = records.map((r) => Map<String, dynamic>.from(r as Map)).toList();
    for (final record in recs) {
      if (!codeSet.contains(str_(record["code"]).trim())) continue;
      record["deleted"] = true;
      record["deleted_at"] = nowText;
      hits++;
    }
    if (hits == 0) continue;
    final saved = path == todayPath
        ? saveJson(recs).$1
        : _saveRecordsFile(path, recs);
    if (saved && path == todayPath) marked += hits;
  }
  return marked;
}

List<String> _recordTxtBody(Map<String, dynamic> record) {
  migrateRecord(record);
  final lines = ["=" * 40, ...codeLines(record)];
  final fields = [
    ("الفئة", record["category"]),
    ("التعاون", record["coop"]),
    ("العدد", record["quantity"]),
    ("النوع", record["animal"]),
    ("الغرض", record["purpose"]),
    ("النية", record["intention"]),
    ("اللقب الأول", recordTitle1(record)),
  ];
  for (final f in fields) {
    if (str_(f.$2).isNotEmpty) lines.add("${f.$1}: ${f.$2}");
  }
  var index = 0;
  for (final donor
      in (((record["donors"] as List?) ?? []).cast<Map<String, dynamic>>())) {
    index++;
    var header = "المتبرع رقم $index";
    if (str_(donor["sook"]).isNotEmpty) header += " (صك: ${donor["sook"]})";
    lines.add(header);
    if (str_(donor["sook"]).isNotEmpty) lines.add("رقم الصك: ${donor["sook"]}");
    for (final lk in [
      ("اللقب الثاني", "profession"), ("النوع", "gender"), ("الاسم", "name")
    ]) {
      if (str_(donor[lk.$2]).isNotEmpty) lines.add("${lk.$1}: ${donor[lk.$2]}");
    }
    lines.add("---");
  }
  final body = str_(record["body_text"]).trim();
  if (body.isNotEmpty) {
    lines.addAll(body.split("\n").where((l) => l.trim().isNotEmpty));
  }
  return lines;
}

(bool, String?) appendTxt(Map<String, dynamic> record) {
  migrateRecord(record);
  final path = getPaths()["txt"]!;
  try {
    final lines = _recordTxtBody(record);
    File(path).writeAsStringSync(lines.join("\n") + "\n", mode: FileMode.append);
    return (true, null);
  } catch (error) {
    return (false, error.toString());
  }
}

(bool, String?) regenerateTxt() {
  final lr = loadRecords();
  if (lr.$2 != null || lr.$1 == null) return (false, lr.$2);
  final path = getPaths()["txt"]!;
  try {
    final allLines = <String>[];
    for (final record in lr.$1!) {
      allLines.addAll(_recordTxtBody(record));
    }
    File(path).writeAsStringSync(
        allLines.isNotEmpty ? allLines.join("\n") + "\n" : "");
    return (true, null);
  } catch (error) {
    return (false, error.toString());
  }
}

(bool, String, String?) appendRecord(Map<String, dynamic> record) {
  final lr = loadRecords();
  if (lr.$2 != null) return (false, "corrupt", lr.$2);
  final records = lr.$1!;
  List<String> namesOf(Map<String, dynamic> r) => [
        for (final d
            in ((r["donors"] as List?) ?? []).cast<Map<String, dynamic>>())
          if (str_(d["name"]).trim().isNotEmpty) str_(d["name"]).trim()
      ]..sort();
  final newNames = namesOf(record);
  for (final old in records) {
    if (old["category"] == record["category"] &&
        old["animal"] == record["animal"] &&
        old["purpose"] == record["purpose"] &&
        _listEq(namesOf(old), newNames)) {
      return (false, "duplicate", null);
    }
  }
  records.add(record);
  final saved = saveJson(records);
  if (!saved.$1) return (false, "json_error", saved.$2);
  final txt = appendTxt(record);
  if (!txt.$1) return (true, "txt_error", txt.$2);
  return (true, "success", null);
}

bool _listEq(List<String> a, List<String> b) {
  if (a.length != b.length) return false;
  for (var i = 0; i < a.length; i++) {
    if (a[i] != b[i]) return false;
  }
  return true;
}

(Map<String, int>?, String?) getAnimalTotals() {
  final lr = loadRecords();
  if (lr.$2 != null) return (null, lr.$2);
  final totals = {"خروف": 0, "ماعز": 0, "بقرة": 0};
  try {
    for (final record in lr.$1!) {
      final animal = record["animal"];
      final quantity = pyInt(record["quantity"] ?? 0);
      if (totals.containsKey(animal)) totals[animal] = totals[animal]! + quantity;
    }
    return (totals, null);
  } catch (error) {
    return (null, "تعذر حساب الحصر: $error");
  }
}

String nextArchiveBase(String archiveDir, [String? dateText]) {
  final now = DateTime.now();
  final dt = dateText ??
      "${now.year}-${now.month.toString().padLeft(2, "0")}-${now.day.toString().padLeft(2, "0")}";
  final prefix = "sacrifices_${dt}_";
  var highest = 0;
  final dir = Directory(archiveDir);
  if (dir.existsSync()) {
    for (final e in dir.listSync()) {
      final name = e.path.split("/").last;
      final dot = name.lastIndexOf(".");
      if (dot < 0) continue;
      final stem = name.substring(0, dot), ext = name.substring(dot + 1);
      if ((ext == "json" || ext == "txt") && stem.startsWith(prefix)) {
        final tail = stem.substring(prefix.length);
        if (RegExp(r"^[0-9]+$").hasMatch(tail)) {
          highest = max(highest, int.parse(tail));
        }
      }
    }
  }
  return "$prefix${highest + 1}";
}

(bool, String) archiveRecords([String categoryName = ""]) {
  final paths = getPaths();
  final jsonPath = paths["json"]!, txtPath = paths["txt"]!;
  try {
    final lr = loadRecords();
    if (lr.$2 != null) return (false, lr.$2!);
    if (lr.$1!.isEmpty) return (false, "لا توجد سجلات محفوظة لأرشفتها.");
    for (final path in [jsonPath, txtPath]) {
      if (!File(path).existsSync() || File(path).lengthSync() == 0) {
        return (false,
            "ملفات البيانات غير مكتملة أو فارغة.\nتم إلغاء الأرشفة حفاظاً على البيانات.");
      }
    }
    Directory(paths["archive"]!).createSync(recursive: true);
    final archiveBase = nextArchiveBase(paths["archive"]!);
    final jsonArchive = "${paths["archive"]}/$archiveBase.json";
    final txtArchive = "${paths["archive"]}/$archiveBase.txt";
    File(jsonPath).copySync(jsonArchive);
    try {
      File(txtPath).copySync(txtArchive);
    } catch (_) {
      File(jsonArchive).deleteSync();
      rethrow;
    }
    File(jsonPath).writeAsStringSync("[]");
    File(txtPath).writeAsStringSync("");
    return (true, archiveBase);
  } catch (error) {
    return (false, "تعذرت الأرشفة: $error");
  }
}

String _recordKey(Map<String, dynamic> record) {
  final donors = ((record["donors"] as List?) ?? [])
      .cast<Map<String, dynamic>>()
      .map((d) => [
            str_(d["profession"]).trim(),
            str_(d["name"]).trim(),
            str_(d["gender"]).trim(),
            str_(d["sook"]).trim()
          ].join(""))
      .join("||");
  return [
    str_(record["category"]).trim(),
    str_(record["quantity"]).trim(),
    str_(record["animal"]).trim(),
    str_(record["purpose"]).trim(),
    recordTitle1(record),
    donors
  ].join("|");
}

(List<Map<String, dynamic>>, int) filterNewRecords(
    List<Map<String, dynamic>> existing, List<Map<String, dynamic>> incoming) {
  for (final record in [...existing, ...incoming]) {
    migrateRecord(record);
  }
  final counts = <String, int>{};
  for (final rec in existing) {
    final key = _recordKey(rec);
    counts[key] = (counts[key] ?? 0) + 1;
  }
  final fresh = <Map<String, dynamic>>[];
  var skipped = 0;
  for (final rec in incoming) {
    final key = _recordKey(rec);
    if ((counts[key] ?? 0) > 0) {
      counts[key] = counts[key]! - 1;
      skipped++;
    } else {
      fresh.add(rec);
    }
  }
  return (fresh, skipped);
}

Set<String> existingCodes({bool includeProvisionedTxt = false}) {
  final codes = <String>{};
  final lr = loadRecords();
  for (final r in lr.$1 ?? <Map<String, dynamic>>[]) {
    final c = str_(r["code"]).trim();
    if (c.isNotEmpty) codes.add(c);
  }
  if (includeProvisionedTxt) {
    try {
      final content = File(getPaths()["txt"]!).readAsStringSync();
      for (final m
          in RegExp("^$CODE_LINE_LABEL\\s*(\\S+)", multiLine: true)
              .allMatches(content)) {
        codes.add(m.group(1)!);
      }
    } catch (_) {}
  }
  return codes;
}

List<Map<String, dynamic>> parseTxtFile(String filePath) {
  final content = File(filePath).readAsStringSync();
  final blocks = content.split("=" * 40);
  final records = <Map<String, dynamic>>[];
  for (var block in blocks) {
    block = block.trim();
    if (block.isEmpty) continue;
    final lines = block.split("\n");
    var category = "ذبائح امه واحده";
    var coop = "", quantity = "1", animal = "خروف", purpose = "صدقة";
    var intention = "", title1 = "", code = "";
    final donors = <Map<String, dynamic>>[];
    final notesLines = <String>[], reviewLines = <String>[];
    var currentDonor = <String, dynamic>{};
    var inDonorsSection = false, inNotesSection = false;
    for (final rawLine in lines) {
      final line = rawLine.trim();
      if (line.isEmpty) continue;
      if (line.contains("للمراجعة:") || line.startsWith("⚠")) {
        reviewLines.add(line);
        continue;
      }
      if (line.startsWith("السجل رقم:")) {
        continue;
      } else if (line.startsWith(CODE_LINE_LABEL) &&
          !inDonorsSection &&
          !inNotesSection) {
        code = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("الفئة:")) {
        category = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("التعاون:")) {
        coop = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("العدد:")) {
        quantity = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("النوع:") && !inDonorsSection) {
        animal = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("الغرض:")) {
        purpose = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("النية:")) {
        intention = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("اللقب الأول:") &&
          !inDonorsSection &&
          !inNotesSection) {
        title1 = line.split(":").sublist(1).join(":").trim();
      } else if (line.startsWith("المتبرع رقم")) {
        if (currentDonor.isNotEmpty) donors.add(currentDonor);
        currentDonor = {
          "sook": "", "title1": "", "title2": "", "gender": "ذكر", "name": ""
        };
        inDonorsSection = true;
        inNotesSection = false;
      } else if (line == "---") {
        if (currentDonor.isNotEmpty) {
          donors.add(currentDonor);
          currentDonor = {};
        }
        inDonorsSection = false;
        inNotesSection = true;
      } else if (line.startsWith("الملاحظات:")) {
        if (currentDonor.isNotEmpty) {
          donors.add(currentDonor);
          currentDonor = {};
        }
        inDonorsSection = false;
        inNotesSection = true;
      } else if (inDonorsSection) {
        if (line.startsWith("رقم الصك:")) {
          currentDonor["sook"] = line.split(":").sublist(1).join(":").trim();
        } else if (line.startsWith("اللقب الأول:")) {
          currentDonor["title1"] = line.split(":").sublist(1).join(":").trim();
        } else if (line.startsWith("اللقب الثاني:")) {
          currentDonor["title2"] = line.split(":").sublist(1).join(":").trim();
        } else if (line.startsWith("النوع:")) {
          currentDonor["gender"] = line.split(":").sublist(1).join(":").trim();
        } else if (line.startsWith("الاسم:")) {
          currentDonor["name"] = line.split(":").sublist(1).join(":").trim();
        }
      } else if (inNotesSection) {
        if (!line.contains("للمراجعة:") && !line.startsWith("⚠")) {
          notesLines.add(line);
        } else {
          reviewLines.add(line);
        }
      }
    }
    if (currentDonor.isNotEmpty && !donors.contains(currentDonor)) {
      donors.add(currentDonor);
    }
    if (donors.isEmpty) {
      donors.add({"title2": "", "gender": "ذكر", "name": "غير محدد"});
    }
    final record = <String, dynamic>{
      "code": code,
      "category": category,
      "coop": coop,
      "quantity": quantity,
      "animal": animal,
      "purpose": purpose,
      "intention": intention,
      "title1": title1,
      "donors": donors,
      "body_text": notesLines.join("\n").trim(),
      "review_text": reviewLines.join("\n").trim(),
      "timestamp": DateTime.now().toIso8601String().split(".").first,
    };
    migrateRecord(record);
    records.add(record);
  }
  return records;
}

List<String> recordTxtLines(Map<String, dynamic> record) {
  return _recordTxtBody(record);
}

(bool, (String, String)?, String?) exportRecords(
    List<Map<String, dynamic>> records, String folder) {
  for (final record in records) {
    migrateRecord(record);
  }
  final now = DateTime.now();
  String two(int v) => v.toString().padLeft(2, "0");
  final stamp =
      "${now.year}-${two(now.month)}-${two(now.day)}_${two(now.hour)}-${two(now.minute)}-${two(now.second)}";
  final base = "sacrifices_export_$stamp";
  final txtPath = "$folder/$base.txt";
  final jsonPath = "$folder/$base.json";
  final written = <String>[];
  try {
    File(jsonPath).writeAsStringSync(
        const JsonEncoder.withIndent("    ").convert(records));
    written.add(jsonPath);
    final allLines = <String>[];
    for (final record in records) {
      allLines.addAll(recordTxtLines(record));
    }
    File(txtPath).writeAsStringSync(allLines.join("\n") + "\n");
    written.add(txtPath);
    // تحقق
    final back = jsonDecode(File(jsonPath).readAsStringSync());
    if (back is! List || back.length != records.length) {
      throw const FormatException("JSON verify failed");
    }
    final backTxt = File(txtPath).readAsStringSync();
    if (backTxt.trim() != allLines.join("\n").trim()) {
      throw const FormatException("TXT verify failed");
    }
    return (true, (txtPath, jsonPath), null);
  } catch (error) {
    for (final p in written) {
      try {
        File(p).deleteSync();
      } catch (_) {}
    }
    return (false, null, error.toString());
  }
}

// ---------------------------------------------------------------------
// النسخة الكاملة: كل الأيام + الأرشيف + القوائم في ملف واحد
// ---------------------------------------------------------------------

/// صيغة ملف النسخة الكاملة، تُكتب داخل الملف ويُتحقق منها عند الاسترجاع.
const String FULL_BACKUP_FORMAT = "sacrifices_full_backup";
const int FULL_BACKUP_VERSION = 1;

final RegExp _dailyRecordsName =
    RegExp(r"^sacrifices_[0-9]{4}-[0-9]{2}-[0-9]{2}\.json$");

/// يقرأ ملف سجلات يوم واحد، ويرجع قائمة فارغة لو الملف مش موجود أو تالف.
List<Map<String, dynamic>> _readRecordsList(String path) {
  try {
    if (!File(path).existsSync()) return <Map<String, dynamic>>[];
    final raw = jsonDecode(File(path).readAsStringSync());
    if (raw is! List) return <Map<String, dynamic>>[];
    return _recordsFromJson(raw);
  } catch (_) {
    return <Map<String, dynamic>>[];
  }
}

/// يحوّل قائمة JSON إلى سجلات بعد الترحيل.
List<Map<String, dynamic>> _recordsFromJson(Object? raw) {
  if (raw is! List) return <Map<String, dynamic>>[];
  final out = <Map<String, dynamic>>[];
  for (final item in raw) {
    if (item is! Map) continue;
    final record = Map<String, dynamic>.from(item);
    migrateRecord(record);
    out.add(record);
  }
  return out;
}

/// يقرأ ملف إعدادات (JSON) ويرجع خريطة، أو خريطة فارغة.
Map<String, dynamic> _readJsonObject(String path) {
  try {
    if (!File(path).existsSync()) return <String, dynamic>{};
    final raw = jsonDecode(File(path).readAsStringSync());
    if (raw is Map) return Map<String, dynamic>.from(raw);
  } catch (_) {}
  return <String, dynamic>{};
}

/// تصدير كل السجلات (كل الأيام + الأرشيف) مع القوائم والعدادات والقواعد في
/// ملف JSON واحد يمكن استرجاعه.
/// يرجع (نجاح، مسار الملف، رسالة الخطأ).
(bool, String?, String?) exportFullBackup(String folder) {
  final now = DateTime.now();
  String two(int v) => v.toString().padLeft(2, "0");
  final stamp =
      "${now.year}-${two(now.month)}-${two(now.day)}_${two(now.hour)}-${two(now.minute)}-${two(now.second)}";
  final jsonPath = "$folder/sacrifices_full_backup_$stamp.json";
  try {
    final paths = getPaths();
    final days = <Map<String, dynamic>>[];
    final archive = <Map<String, dynamic>>[];
    final all = <Map<String, dynamic>>[];

    final appDir = Directory(getAppDirectory());
    if (appDir.existsSync()) {
      final files = appDir
          .listSync()
          .where((e) => _dailyRecordsName.hasMatch(e.path.split("/").last))
          .toList()
        ..sort((a, b) => a.path.compareTo(b.path));
      for (final file in files) {
        final records = _readRecordsList(file.path);
        if (records.isEmpty) continue;
        days.add({"file": file.path.split("/").last, "records": records});
        all.addAll(records);
      }
    }

    final archiveDir = Directory(paths["archive"]!);
    if (archiveDir.existsSync()) {
      final files = archiveDir
          .listSync()
          .where((e) => e.path.toLowerCase().endsWith(".json"))
          .toList()
        ..sort((a, b) => a.path.compareTo(b.path));
      for (final file in files) {
        final records = _readRecordsList(file.path);
        if (records.isEmpty) continue;
        archive.add({"file": file.path.split("/").last, "records": records});
        all.addAll(records);
      }
    }

    if (all.isEmpty) return (false, null, "لا توجد سجلات لتصديرها.");

    final data = <String, dynamic>{
      "format": FULL_BACKUP_FORMAT,
      "version": FULL_BACKUP_VERSION,
      "exported_at": now.toIso8601String().split(".").first,
      "records_count": all.length,
      "records": all,
      "days": days,
      "archive": archive,
      "lists": _readJsonObject(paths["options_json"]!),
      "code_counters": _readJsonObject(paths["counters"]!),
      "code_rules": _readJsonObject(paths["code_rules"]!),
    };
    File(jsonPath)
        .writeAsStringSync(const JsonEncoder.withIndent("    ").convert(data));

    // تحقق: الملف المكتوب يُقرأ مرة أخرى ويطابق ما كُتب
    final back = jsonDecode(File(jsonPath).readAsStringSync());
    if (back is! Map ||
        str_(back["format"]) != FULL_BACKUP_FORMAT ||
        (((back["records"] as List?) ?? const []).length != all.length)) {
      throw const FormatException("فشل التحقق من ملف النسخة الكاملة");
    }
    return (true, jsonPath, null);
  } catch (error) {
    try {
      File(jsonPath).deleteSync();
    } catch (_) {}
    return (false, null, error.toString());
  }
}

/// دمج قيمة قديمة مع قيمة من النسخة: الأرقام تأخذ الأكبر، والقوائم تتحد،
/// والخرائط تندمج بمفاتيحها. لا يُحذف أي شيء موجود على الجهاز.
Object? _mergeBackupValue(Object? current, Object? incoming) {
  if (current == null) return incoming;
  if (current is num && incoming is num) {
    return current >= incoming ? current : incoming;
  }
  if (current is List && incoming is List) {
    final out = List<dynamic>.from(current);
    for (final value in incoming) {
      if (!out.contains(value)) out.add(value);
    }
    return out;
  }
  if (current is Map && incoming is Map) {
    final out = <String, dynamic>{};
    current.forEach((key, value) => out["$key"] = value);
    incoming.forEach((key, value) {
      final k = "$key";
      out[k] = out.containsKey(k) ? _mergeBackupValue(out[k], value) : value;
    });
    return out;
  }
  return current;
}

/// يدمج محتوى النسخة داخل ملف إعدادات موجود.
void _mergeBackupObject(String path, Map incoming) {
  final merged = _readJsonObject(path);
  incoming.forEach((key, value) {
    final k = "$key";
    merged[k] = merged.containsKey(k) ? _mergeBackupValue(merged[k], value) : value;
  });
  _atomicWriteJson(path, merged);
}

/// استرجاع ملف نسخة كاملة. لا يحذف أي سجل موجود، بل يضيف الناقص فقط.
(bool, String) restoreFullBackup(Map<String, dynamic> data) {
  if (str_(data["format"]) != FULL_BACKUP_FORMAT) {
    return (false, "الملف ليس نسخة كاملة صحيحة.");
  }
  final appDir = getAppDirectory();
  final archiveDir = getPaths()["archive"]!;
  try {
    var addedRecords = 0;
    var addedDays = 0;
    var addedArchive = 0;

    for (final item in ((data["days"] as List?) ?? const [])) {
      if (item is! Map) continue;
      final name = str_(item["file"]);
      if (!_dailyRecordsName.hasMatch(name)) continue;
      final incoming = _recordsFromJson(item["records"]);
      if (incoming.isEmpty) continue;
      final path = "$appDir/$name";
      final existing = _readRecordsList(path);
      final fresh = filterNewRecords(existing, incoming).$1;
      if (fresh.isEmpty) continue;
      if (_saveRecordsFile(path, [...existing, ...fresh])) {
        addedDays++;
        addedRecords += fresh.length;
      }
    }

    final archiveItems = (data["archive"] as List?) ?? const [];
    if (archiveItems.isNotEmpty) {
      Directory(archiveDir).createSync(recursive: true);
    }
    for (final item in archiveItems) {
      if (item is! Map) continue;
      final name = str_(item["file"]);
      if (!name.toLowerCase().endsWith(".json")) continue;
      final incoming = _recordsFromJson(item["records"]);
      if (incoming.isEmpty) continue;
      final path = "$archiveDir/$name";
      final existing = _readRecordsList(path);
      final fresh = filterNewRecords(existing, incoming).$1;
      if (fresh.isEmpty) continue;
      if (_saveRecordsFile(path, [...existing, ...fresh])) {
        addedArchive++;
        addedRecords += fresh.length;
      }
    }

    final paths = getPaths();
    if (data["lists"] is Map) {
      _mergeBackupObject(paths["options_json"]!, data["lists"] as Map);
    }
    if (data["code_counters"] is Map) {
      _mergeBackupObject(paths["counters"]!, data["code_counters"] as Map);
    }
    if (data["code_rules"] is Map) {
      _mergeBackupObject(paths["code_rules"]!, data["code_rules"] as Map);
      _rulesCache = null;
    }
    regenerateTxt();
    return (
      true,
      "تم الاسترجاع: $addedRecords سجل في $addedDays يوم، و$addedArchive ملف أرشيف."
    );
  } catch (error) {
    return (false, "تعذر الاسترجاع: $error");
  }
}

// ---------------------------------------------------------------------
// ذاكرة الأسماء
// ---------------------------------------------------------------------

final Map<String, List<String>> MEMORY = {
  "males": [], "females": [], "notes": [], "ignored": []
};

/// القوايم المولّدة (assets/generated_gender_by_name.json) — أسماء مدمجة في
/// التطبيق نفسه، مش في الكور. اللي اتعلمناه (MEMORY) بيغلبها.
final Map<String, List<String>> GENERATED_MEMORY = {
  "males": [], "females": []
};

Future<void> loadGeneratedMemory() async {
  try {
    final raw =
        await rootBundle.loadString('assets/generated_gender_by_name.json');
    final data = jsonDecode(raw);
    if (data is Map) {
      for (final k in ["males", "females"]) {
        final v = data[k];
        if (v is List) {
          GENERATED_MEMORY[k] = v.map((e) => e.toString()).toList();
        }
      }
    }
  } catch (_) {}
}

String memoryPath() => "${getAppDirectory()}/$MEMORY_FILE";

void loadMemory() {
  try {
    final raw = jsonDecode(File(memoryPath()).readAsStringSync());
    if (raw is Map) {
      for (final k in MEMORY.keys) {
        final v = raw[k];
        if (v is List) MEMORY[k] = v.map((e) => e.toString()).toList();
      }
    }
  } catch (_) {}
}

/// نص الملف بنفس صيغة `generated_gender_by_name.json`: كل قايمة في سطر واحد،
/// JSON صحيح ومقروء.
String _memoryJson(Map<String, List<String>> mem) {
  const order = ["males", "females", "notes", "ignored"];
  final keys = <String>[
    ...order.where((k) => mem.containsKey(k)),
    ...mem.keys.where((k) => !order.contains(k)),
  ];
  final lines = keys.map((k) {
    final items = mem[k] ?? const <String>[];
    return '  ${jsonEncode(k)}: [${items.map(jsonEncode).join(", ")}]';
  }).toList();
  final out = StringBuffer("{\n");
  for (var i = 0; i < keys.length; i++) {
    if (i > 0) {
      // سطرين فاضيين بين قايمة الذكر وقايمة الأنثى
      final gap = (keys[i - 1] == "males" && keys[i] == "females");
      out.write(gap ? ",\n\n\n" : ",\n");
    }
    out.write(lines[i]);
  }
  out.write("\n}\n");
  return out.toString();
}

void saveMemory() {
  try {
    final path = memoryPath();
    final tmp = File("$path.tmp");
    tmp.writeAsStringSync(_memoryJson(MEMORY));
    tmp.renameSync(path);
  } catch (_) {}
}

String memoryGender(String? name) {
  // بالرسم بالظبط الأول، وبعدها بعد التطبيع (ى/ي، أ/إ/ا، ة/ه، والتشكيل)
  final raw = firstNameRaw(name);
  if (raw.isEmpty) return "";
  for (final m in [MEMORY, GENERATED_MEMORY]) {
    if ((m["females"] ?? const []).contains(raw)) return "أنثى";
    if ((m["males"] ?? const []).contains(raw)) return "ذكر";
  }
  final key = firstNameKey(name);
  if (key.isEmpty) return "";
  final fem = <String>{
    ...MEMORY["females"]!.map(firstNameKey),
    ...GENERATED_MEMORY["females"]!.map(firstNameKey),
  };
  final mal = <String>{
    ...MEMORY["males"]!.map(firstNameKey),
    ...GENERATED_MEMORY["males"]!.map(firstNameKey),
  };
  if (fem.contains(key) && !mal.contains(key)) return "أنثى";
  if (mal.contains(key) && !fem.contains(key)) return "ذكر";
  return "";
}

/// الاسم الأول برسمه زي ما هو مكتوب (للمطابقة بالظبط قبل التطبيع).
String firstNameRaw(String? name) {
  final toks = (name ?? "").split(RegExp(r"\s+")).where((t) => t.isNotEmpty).toList();
  if (toks.isEmpty) return "";
  if (const {"عبد", "ابو", "ام", "ابي"}.contains(_cmp(toks[0])) && toks.length > 1) {
    return toks[0] + " " + toks[1];
  }
  return toks[0];
}

/// ذاكرة الأسماء اللي بتتبعت للكور مع الإعدادات (المولّد + اللي اتعلمناه).
Map<String, dynamic> memoryForCore() {
  final females = <String>[...MEMORY["females"]!];
  for (final n in GENERATED_MEMORY["females"]!) {
    if (!females.contains(n)) females.add(n);
  }
  final males = <String>[...MEMORY["males"]!];
  for (final n in GENERATED_MEMORY["males"]!) {
    if (!males.contains(n)) males.add(n);
  }
  males.removeWhere(females.contains);
  return {
    "females": females,
    "males": males,
    "notes": MEMORY["notes"]!,
    "ignored": MEMORY["ignored"]!,
  };
}

void rememberGender(String name, String gender) {
  final key = firstNameRaw(name);
  if (key.isEmpty) return;
  final mine = gender == "أنثى" ? "females" : "males";
  final other = gender == "أنثى" ? "males" : "females";
  MEMORY[other]!.remove(key);
  if (!MEMORY[mine]!.contains(key)) MEMORY[mine]!.add(key);
  saveMemory();
}

String firstNameKey(String? name) {
  final toks = ws(_cmp(name ?? ""));
  if (toks.isEmpty) return "";
  if (const {"عبد", "ابو", "ام", "ابي"}.contains(toks[0]) && toks.length > 1) {
    return toks[0] + " " + toks[1];
  }
  return toks[0];
}

void applyMemoryHints(List<Map<String, dynamic>> records) {
  for (final r in records) {
    for (final d in (r["donors"] as List).cast<Map<String, dynamic>>()) {
      if (str_(d["hint"]).isEmpty) {
        d["hint"] = memoryGender(str_(d["name"]));
      }
    }
  }
}

String writeExcluded() {
  final path = "${getAppDirectory()}/excluded_records_cleaner.txt";
  if (EXCLUDED.isEmpty) return "";
  final body = <String>[];
  for (final r in EXCLUDED) {
    final rr = Map<String, dynamic>.from(r);
    rr["no"] = "-";
    body.add(formatRecord(rr));
  }
  File(path).writeAsStringSync(body.join("\n") + "\n");
  return path;
}

/// بيطبّق إعدادات الوكيل (لوجو / أرقام / اسم المؤسسة) على نسخة من السجل قبل
/// بناء الـPDF، عشان اللوجو اللي اتحدد في تاب القوائم يظهر فعلًا في الملف.
Map<String, dynamic> applyAgentSettings(Map<String, dynamic> record) {
  final st = readAgentSettings(str_(record["category"]).trim());
  if (st.isEmpty) return record;
  final out = Map<String, dynamic>.from(record);
  final logo = str_(st["logo_path"]).trim();
  if (logo.isNotEmpty && File(logo).existsSync()) {
    out["logo_override_path"] = logo;
  }
  final phones = st["phones"];
  if (phones is List && phones.any((p) => p.toString().trim().isNotEmpty)) {
    out["phones_override"] = phones;
  }
  final org = str_(st["org_name"]).trim();
  if (st["use_custom"] == true && org.isNotEmpty) out["org_name_override"] = org;
  return out;
}

/// أسماء المناديب: المحفوظين في القوائم + الافتراضيين.
List<String> listAgentNames() {
  final out = <String>[];
  try {
    final all = _readOptionsData()["agent_settings"];
    if (all is Map) out.addAll(all.keys.map((k) => k.toString()));
  } catch (_) {}
  for (final k in AGENTS.keys) {
    if (!out.contains(k)) out.add(k);
  }
  return out;
}

/// رقم البداية اللي ظبطه المستخدم لوكيل في الشهر الحالي (بيتصفّر لوحده الشهر الجاي).
int serialFloor(String agent) =>
    (_codesCall({"op": "floor", "agent": agent})["floor"] as num?)?.toInt() ?? 0;

void setSerialFloor(String agent, int n) {
  _codesCall({"op": "set_floor", "agent": agent, "n": n < 0 ? 0 : n});
}
