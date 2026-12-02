part of engine;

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
  };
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
    DEFAULTS.forEach((key, defaultValues) {
      if (!data.containsKey(key)) {
        data[key] = defaultValues;
        changed = true;
      }
    });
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

Map<String, dynamic> readAgentSettings(String category) {
  final data = _readOptionsData();
  final all = data["agent_settings"];
  if (all is Map && all[category] is Map) {
    return Map<String, dynamic>.from(all[category] as Map);
  }
  return <String, dynamic>{};
}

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
      normalizeRecordTitle1(record);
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
      normalizeRecordTitle1(record);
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
      normalizeRecordTitle1(record);
    }
    syncRecordCodes(records);
    _atomicWriteJson(path, records);
    return true;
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
  normalizeRecordTitle1(record);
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
      ("اللقب الثاني", "title2"), ("النوع", "gender"), ("الاسم", "name")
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
  normalizeRecordTitle1(record);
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
            str_(d["title2"]).trim(),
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
    normalizeRecordTitle1(record);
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
    normalizeRecordTitle1(record);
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
    normalizeRecordTitle1(record);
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
// ذاكرة الأسماء
// ---------------------------------------------------------------------

final Map<String, List<String>> MEMORY = {
  "males": [], "females": [], "notes": [], "ignored": []
};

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

void saveMemory() {
  try {
    _atomicWriteJson(memoryPath(), MEMORY);
  } catch (_) {}
}

String memoryGender(String key) {
  if (MEMORY["females"]!.contains(key)) return "أنثى";
  if (MEMORY["males"]!.contains(key)) return "ذكر";
  return "";
}

void rememberGender(String key, String gender) {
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
        d["hint"] = memoryGender(firstNameKey(str_(d["name"])));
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
