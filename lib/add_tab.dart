// تبويب "إضافة": إدخال/تعديل سجل يدويًا — منقول من نموذج الإدخال في donor_patched8.
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:path_provider/path_provider.dart';
import 'package:share_plus/share_plus.dart';

import 'engine/engine.dart';
import 'pdf_font_assets.dart';
import 'undo.dart';

const String kModeDhabaih = "dhabaih";
const String kModeAdahi = "adahi";
const String kAdahiDefaultCategory = "اضاحى أمه واحده";
const String kAdahiDefaultPurpose = "أضحية";
const String kDhabaihDefaultCategory = "ذبائح امه واحده";
const String kDhabaihDefaultAnimal = "خروف";
const String kDhabaihDefaultPurpose = "صدقة";

class DonorRow {
  String sook = "";
  String title2 = "";
  String name = "";
  String gender = "ذكر";
}

class AddTab extends StatefulWidget {
  const AddTab({super.key, required this.onSaved});

  final VoidCallback onSaved;

  @override
  State<AddTab> createState() => AddTabState();
}

class AddTabState extends State<AddTab> {
  String _mode = kModeDhabaih;
  String _category = "";
  String _coop = "";
  String _quantity = "1";
  String _animal = kDhabaihDefaultAnimal;
  String _purpose = kDhabaihDefaultPurpose;
  String _intention = "";
  String _title1 = "";
  String _bodyText = "";
  final List<DonorRow> _donors = [DonorRow()];
  int? _editIndex;
  int _formVersion = 0;
  // الحقول الناقصة من آخر محاولة حفظ/طباعة — بتظهر في سطر فوق الزرار
  List<String> _missing = const [];
  String _missingLabel = "للحفظ";

  // تعدد الأنواع: صفوف إضافية للعدد/النوع/الغرض. لو فيه صف إضافي واحد على الأقل
  // الحفظ بيتقفل والزرار بيتحول لـ«طباعة» — والسجل ما بيتسجلش في «السجل».
  final List<Map<String, String>> _typeRows = [];
  bool get _isMultiType => _typeRows.isNotEmpty;

  // اختيارات وضع الأضاحي بتفضل طوال الجلسة
  String _adahiSessionCategory = "";
  String _adahiSessionCoop = "";
  String _adahiSessionAnimal = "";

  static const _animals = ["خروف", "ماعز", "بقرة"];
  // وضع الأضاحي: "أضحية" بس. وضع الذبائح: صدقة/عقيقة/نذر/أخرى بدون "أضحية"
  // (بس لو بنعدّل سجل قديم غرضه "أضحية" بنسيبه في القائمة عشان القائمة ماتقعش)
  List<String> get _purposes {
    if (_mode == kModeAdahi) return const ["أضحية"];
    return [
      "صدقة",
      "عقيقة",
      "نذر",
      if (_purpose == "أضحية") "أضحية",
      "أخرى"
    ];
  }

  List<String> get _categories =>
      readOptions(_mode == kModeAdahi ? "adahi_categories" : "categories");

  @override
  void initState() {
    super.initState();
    _applyModeDefaults();
  }

  String _agentDefaultCoop(String agent) =>
      str_(readAgentSettings(agent.trim())["default_coop"]).trim();

  void _applyModeDefaults() {
    final categories = _categories;
    if (_mode == kModeAdahi) {
      if (categories.contains(_adahiSessionCategory) && _adahiSessionCategory.isNotEmpty) {
        _category = _adahiSessionCategory;
      } else if (categories.contains(kAdahiDefaultCategory)) {
        _category = kAdahiDefaultCategory;
      } else {
        _category = categories.isNotEmpty ? categories.first : "";
      }
      _coop = _adahiSessionCoop;
      if (_coop.isEmpty) _coop = _agentDefaultCoop(_category);
      _animal = _adahiSessionAnimal.isNotEmpty ? _adahiSessionAnimal : _animal;
      _purpose = kAdahiDefaultPurpose;
    } else {
      _category = categories.contains(kDhabaihDefaultCategory)
          ? kDhabaihDefaultCategory
          : (categories.isNotEmpty ? categories.first : "");
      _coop = _agentDefaultCoop(_category);
      _animal = kDhabaihDefaultAnimal;
      _purpose = kDhabaihDefaultPurpose;
    }
  }

  @visibleForTesting
  String get modeForTest => _mode;
  @visibleForTesting
  void navForTest(int d) => _navRecord(d);

  static const _hapticCh = MethodChannel('donor_app/haptic');

  Future<void> _buzzZero() async {
    try {
      await _hapticCh.invokeMethod('vibrate', {'ms': 60});
    } catch (_) {
      try {
        await HapticFeedback.vibrate();
      } catch (_) {}
    }
  }

  void _setMode(String mode) {
    if (_mode == mode) return;
    setState(() {
      _mode = mode;
      // في وضع أضاحي النية مش بتتسجل — بنفضّي الخانة
      if (mode == kModeAdahi) _intention = '';
      // في وضع الذبائح الصك مقفول وبيتحفظ فاضي — بنصفّر القيمة عشان اللي على الشاشة = اللي هيتسجل
      if (mode == kModeDhabaih) {
        for (final d in _donors) {
          d.sook = "";
        }
      }
      if (_editIndex == null) _applyModeDefaults();
    });
  }

  /// تنقل بين السجلات المحفوظة: السابق/التالي، وبعد الأخير يرجع لنموذج جديد.
  void _navRecord(int delta) {
    final records = loadRecords().$1 ?? [];
    if (records.isEmpty) return;
    final pos = _editIndex ?? records.length;
    final next = pos + delta;
    if (next > records.length) return;
    if (next < 0 || next == records.length) {
      _clearForm();
    } else {
      startEdit(next, records[next]);
    }
  }

  void _trackAdahiSession() {
    if (_mode != kModeAdahi || _editIndex != null) return;
    _adahiSessionCategory = _category.trim();
    _adahiSessionCoop = _coop.trim();
    _adahiSessionAnimal = _animal;
  }

  /// تعديل سجل موجود: بيتحمّل في النموذج بنفس فهرسه في الملف.
  void startEdit(int index, Map<String, dynamic> record) {
    setState(() {
      _editIndex = index;
      // النوع (ذبائح/أضاحي) يتبع السجل الحالي
      _mode = str_(record["purpose"]).trim() == "أضحية"
          ? kModeAdahi
          : kModeDhabaih;
      _category = str_(record["category"]);
      _coop = str_(record["coop"]);
      _quantity = str_(record["quantity"]).isEmpty ? "1" : str_(record["quantity"]);
      _animal = str_(record["animal"]).isEmpty ? kDhabaihDefaultAnimal : str_(record["animal"]);
      _purpose = str_(record["purpose"]).isEmpty ? kDhabaihDefaultPurpose : str_(record["purpose"]);
      _intention = str_(record["intention"]);
      _title1 = str_(record["title1"]);
      _bodyText = str_(record["body_text"]);
      _donors
        ..clear()
        ..addAll(((record["donors"] as List?) ?? []).map((d) {
          final row = DonorRow();
          row.sook = str_(d["sook"]);
          row.name = str_(d["name"]);
          // نوع فاضي يرجع لنوع الاسم اللي التحليل استنتجه (hint) بدل ما يفترض ذكر
          final g = str_(d["gender"]).trim();
          row.gender = g.isNotEmpty ? g : str_(d["hint"]).trim();
          row.title2 = matchTitleGender(str_(d["title2"]), row.gender);
          return row;
        }));
      if (_donors.isEmpty) _donors.add(DonorRow());
      _typeRows.clear();
      _formVersion++;
    });
  }

  void _clearForm() {
    setState(() {
      _editIndex = null;
      _quantity = "1";
      _intention = "";
      _title1 = "";
      _bodyText = "";
      _missing = const [];
      _typeRows.clear();
      _donors
        ..clear()
        ..add(DonorRow());
      _applyModeDefaults();
      _formVersion++;
    });
  }

  void _snack(String msg, {bool error = false}) {
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(
      content: Text(msg),
      backgroundColor: error ? Colors.red.shade700 : null,
    ));
  }

  // ===== تعدد الأنواع =====
  void _addTypeRow() {
    final last = _typeRows.isEmpty
        ? <String, String>{
            "quantity": _quantity,
            "animal": _animal,
            "purpose": _purpose,
          }
        : _typeRows.last;
    setState(() {
      _typeRows.add(<String, String>{
        "quantity": last["quantity"] ?? "1",
        "animal": last["animal"] ?? kDhabaihDefaultAnimal,
        // الغرض تابع للسطر الأول
        "purpose": _purpose,
      });
    });
  }

  void _removeTypeRow(int i) {
    if (i < 0 || i >= _typeRows.length) return;
    setState(() => _typeRows.removeAt(i));
  }

  /// حذف السطر الأول: اللي بعده يبقى هو الأول (بعدده ونوعه) والغرض يفضل مفتوح
  void _removeFirstType() {
    if (_typeRows.isEmpty) return;
    setState(() {
      final next = _typeRows.removeAt(0);
      _quantity = next["quantity"] ?? "1";
      _animal = next["animal"] ?? kDhabaihDefaultAnimal;
    });
  }

  /// سجل واحد فيه كل الأنواع — الكارت بيطلع ورقة واحدة بعنوان سطرين
  /// (الأعداد والأنواع / الغرض والنية) والمحرك هو اللي بيبني العنوان.
  Map<String, dynamic>? _typeRecord() {
    final base = _collectRecord();
    if (base == null) return null;
    final types = <Map<String, String>>[
      {
        "quantity": str_(base["quantity"]).isEmpty ? "1" : str_(base["quantity"]),
        "animal": str_(base["animal"]),
        "purpose": str_(base["purpose"]),
      },
      ..._typeRows.map((row) => <String, String>{
            "quantity": (row["quantity"] ?? "1"),
            "animal": row["animal"] ?? kDhabaihDefaultAnimal,
            "purpose": row["purpose"] ?? kDhabaihDefaultPurpose,
          }),
    ];
    final rec = Map<String, dynamic>.from(base);
    rec["types"] = types;
    return rec;
  }

  /// طباعة كل الأنواع في ملف PDF واحد — من غير ما يتسجل أي سجل في «السجل».
  Future<void> _printTypes() async {
    // الطباعة مقفولة لحد ما الحقول الأساسية تكتمل — نفس قائمة الحفظ
    final missing = _missingFields();
    if (missing.isNotEmpty) {
      setState(() {
        _missingLabel = "للطباعة";
        _missing = missing;
      });
      return;
    }
    setState(() => _missing = const []);
    final rec = _typeRecord();
    if (rec == null) return;
    try {
      Uint8List? bytes = await renderWithRust([rec]);
      if (bytes == null) {
        final builder = await loadPdfBuilder();
        builder.addRecord(rec);
        bytes = await builder.save();
      }
      final dir = await getApplicationDocumentsDirectory();
      final now = DateTime.now();
      String two(int v) => v.toString().padLeft(2, "0");
      final name =
          "طباعة_ذبائح_${now.year}-${two(now.month)}-${two(now.day)}_${two(now.hour)}-${two(now.minute)}-${two(now.second)}.pdf";
      final path = "${dir.path}/$name";
      await File(path).writeAsBytes(bytes, flush: true);
      await Share.shareXFiles(
          [XFile(path)], text: "ملف طباعة الذبائح");
    } catch (e) {
      _snack("تعذر تجهيز ملف الطباعة: $e", error: true);
    }
  }

  /// شيب الحالة: «ذبيحة موحدة» أخضر لصف واحد، «متعدد الذبائح» كهرماني لأكتر.
  Widget _countBadge() {
    final multi = _isMultiType;
    final color = multi ? const Color(0xFFE0A32E) : const Color(0xFF176B43);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: multi ? const Color(0xFFFDF0D5) : const Color(0xFFE3F3E9),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: color),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 7,
            height: 7,
            decoration: BoxDecoration(shape: BoxShape.circle, color: color),
          ),
          const SizedBox(width: 6),
          Text(
            multi ? "متعدد الذبائح" : "ذبيحة موحدة",
            style: TextStyle(
              fontSize: 11,
              fontWeight: FontWeight.bold,
              color: multi ? const Color(0xFF8A5A00) : const Color(0xFF125633),
            ),
          ),
        ],
      ),
    );
  }

  /// خط منقط خفيف (نفس اللي قبل «بيانات المتبرعين» على سطح المكتب).
  Widget _dashedLine() {
    return LayoutBuilder(builder: (context, box) {
      final n = (box.maxWidth / 9).floor().clamp(1, 400);
      return Row(
        children: List.generate(
          n,
          (_) => Container(
            width: 5,
            height: 1,
            color: const Color(0xFFD9E1EA),
            margin: const EdgeInsets.only(left: 4),
          ),
        ),
      );
    });
  }

  /// صف العدد + النوع + الغرض — مستخدم للصف الأساسي وللصفوف الإضافية.
  Widget _typeRowFields({
    required String quantity,
    required String animal,
    required String purpose,
    required ValueChanged<String> onAnimal,
    required ValueChanged<String> onPurpose,
    required ValueChanged<String> onQuantity,
    VoidCallback? onZero,
    Widget? trailing,
    bool purposeEnabled = true,
  }) {
    return Row(
      children: [
        Expanded(child: _combo("النوع", animal, _animals, onAnimal)),
        const SizedBox(width: 8),
        Expanded(
            child: _combo("الغرض", purpose, _purposes, onPurpose,
                enabled: purposeEnabled)),
        const SizedBox(width: 8),
        SizedBox(
          width: 90,
          // عداد باللمس: لمسة = +1، لمسة مطولة = يرجع لـ 1 (العدد مينفعش يكون صفر)
          child: GestureDetector(
            onTap: () {
              final q = (_parseIntAr(quantity) ?? 0) + 1;
              onQuantity((q > 999 ? 999 : q).toString());
            },
            onLongPress: onZero,
            child: InputDecorator(
              decoration: _dec("العدد"),
              child: Text(
                quantity,
                textAlign: TextAlign.center,
                style:
                    const TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
              ),
            ),
          ),
        ),
        if (trailing != null) ...[
          const SizedBox(width: 4),
          trailing,
        ],
      ],
    );
  }

  /// يقبل الأرقام العربية (٢ = 2) زي int() في بايثون.
  static int? _parseIntAr(String raw) {
    var t = raw.trim();
    final buf = StringBuffer();
    for (final ch in t.codeUnits) {
      if (ch >= 0x0660 && ch <= 0x0669) {
        buf.writeCharCode(ch - 0x0660 + 0x30);
      } else if (ch >= 0x06F0 && ch <= 0x06F9) {
        buf.writeCharCode(ch - 0x06F0 + 0x30);
      } else {
        buf.writeCharCode(ch);
      }
    }
    return int.tryParse(buf.toString());
  }

  /// مجموع الصكوك المختارة (من غير صف معين لو اتحدد).
  int _sookTotal({int? exceptIndex}) {
    var total = 0;
    for (var i = 0; i < _donors.length; i++) {
      if (i == exceptIndex) continue;
      total += _parseIntAr(_donors[i].sook) ?? 0;
    }
    return total;
  }

  // الحقول الإلزامية عند الحفظ — نفس قايمة شرط الاعتماد: الوكيل، العدد، النوع،
  // الغرض، اسم المتبرع، ونوعه. بترجع أسماء اللي ناقص بس.
  List<String> _missingFields() {
    final out = <String>[];
    if (_category.trim().isEmpty) out.add("الوكيل");
    final qty = _parseIntAr(_quantity) ?? -1;
    if (qty < 1 || qty > 999) out.add("العدد");
    if (_animal.trim().isEmpty) out.add("نوع الذبيحة");
    if (_purpose.trim().isEmpty) out.add("الغرض");
    if (_donors.isEmpty) {
      out.add("المتبرعين");
    } else {
      for (var i = 0; i < _donors.length; i++) {
        final who = _donors.length > 1 ? "المتبرع ${i + 1}" : "المتبرع";
        if (_donors[i].name.trim().isEmpty) out.add("اسم $who");
        if (_donors[i].gender.trim().isEmpty) out.add("نوع $who");
      }
    }
    return out;
  }

  Map<String, dynamic>? _collectRecord() {
    final category = _category.trim();
    if (category.isEmpty) {
      _snack("يرجى اختيار أو كتابة الوكيل.", error: true);
      return null;
    }
    final quantity = _parseIntAr(_quantity) ?? -1;
    if (quantity < 1 || quantity > 999) {
      _snack("يجب أن يكون العدد رقمًا صحيحًا من 1 إلى 999.", error: true);
      return null;
    }
    if (_donors.isEmpty) {
      _snack("يجب إضافة متبرع واحد على الأقل.", error: true);
      return null;
    }
    final donorsData = <Map<String, String>>[];
    for (var i = 0; i < _donors.length; i++) {
      final d = _donors[i];
      if (d.title2.trim().isEmpty && d.name.trim().isEmpty) {
        _snack("يرجى إدخال اسم أو لقب للمتبرع رقم ${i + 1}.", error: true);
        return null;
      }
      donorsData.add({
        "sook": _mode == kModeAdahi
            ? (d.sook.trim() == "0" ? "" : d.sook.trim())
            : "",
        "title2": d.title2.trim(),
        "name": d.name.trim(),
        "gender": d.gender,
      });
    }
    final sookSum = donorsData
        .map((d) => d["sook"]!)
        .where((s) => RegExp(r"^[0-9]+$").hasMatch(s))
        .fold<int>(0, (a, s) => a + int.parse(s));
    if (sookSum > 7) {
      _snack("مجموع أرقام الصكوك للمتبرعين يتجاوز الحد الأقصى (7 صكوك). راجع وعدّل أرقام الصكوك.", error: true);
      return null;
    }
    var timestamp = DateTime.now().toIso8601String().split(".").first;
    if (_editIndex != null) {
      final lr = loadRecords();
      final records = lr.$1 ?? [];
      if (_editIndex! >= 0 && _editIndex! < records.length) {
        timestamp = str_(records[_editIndex!]["timestamp"]).isEmpty
            ? timestamp
            : str_(records[_editIndex!]["timestamp"]);
      }
    }
    return {
      "category": category,
      "coop": _coop.trim(),
      "quantity": quantity.toString(),
      "animal": _animal,
      "purpose": _purpose,
      // في وضع أضاحي النية بتتسجل فاضية (زي الصك في وضع الذبائح)
      "intention": _mode == kModeAdahi ? "" : _intention.trim(),
      "title1": _title1.trim(),
      "donors": donorsData,
      "body_text": _bodyText.trim(),
      "timestamp": timestamp,
    };
  }

  Future<void> _save() async {
    final missing = _missingFields();
    if (missing.isNotEmpty) {
      setState(() {
        _missingLabel = "للحفظ";
        _missing = missing;
      });
      return;
    }
    setState(() => _missing = const []);
    final record = _collectRecord();
    if (record == null) return;

    final lr = loadRecords();
    if (lr.$2 != null) {
      _snack("تعذر الحفظ - حماية البيانات: ${lr.$2}", error: true);
      return;
    }
    final records = lr.$1 ?? [];

    if (_editIndex != null) {
      record["code"] = str_(records[_editIndex!]["code"]);
      records[_editIndex!] = record;
      final undoSnap = AppUndo.snapshotFiles();
      final saved = saveJson(records);
      if (!saved.$1) {
        _snack("فشل التعديل: ${saved.$2}", error: true);
        return;
      }
      AppUndo.pushSnapshot("تعديل سجل ${record["code"]}", undoSnap);
      final txt = regenerateTxt();
      _snack(txt.$1
          ? "تم تحديث السجل رقم ${_editIndex! + 1} في مكانه الأصلي بنجاح."
          : "تم التعديل في JSON لكن تعذر تحديث TXT: ${txt.$2}");
      _clearForm();
      widget.onSaved();
      return;
    }

    // فحص التكرار: نفس الفئة والنوع والغرض وأسماء المتبرعين
    final newNames = (record["donors"] as List)
        .map((d) => str_(d["name"]).trim())
        .where((n) => n.isNotEmpty)
        .toList()
      ..sort();
    final duplicate = records.any((old) {
      final oldNames = ((old["donors"] as List?) ?? [])
          .map((d) => str_(d["name"]).trim())
          .where((n) => n.isNotEmpty)
          .toList()
        ..sort();
      return str_(old["category"]) == record["category"] &&
          str_(old["animal"]) == record["animal"] &&
          str_(old["purpose"]) == record["purpose"] &&
          oldNames.join("\n") == newNames.join("\n");
    });
    if (duplicate) {
      final ok = await showDialog<bool>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: const Text("سجل مكرر"),
          content: const Text(
              "يوجد سجل بنفس الفئة ونوع الذبيحة والغرض وأسماء المتبرعين.\n\nهل تريد حفظه مرة أخرى؟"),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(ctx, false),
                child: const Text("لا")),
            FilledButton(
                onPressed: () => Navigator.pop(ctx, true),
                child: const Text("نعم")),
          ],
        ),
      );
      if (ok != true) return;
    }

    final undoSnap = AppUndo.snapshotFiles();
    final res = appendRecord(record);
    if (!res.$1) {
      _snack(res.$3 ?? "فشل الحفظ", error: true);
      return;
    }
    AppUndo.pushSnapshot("إضافة سجل", undoSnap);
    if (res.$2 == "txt_error") {
      _snack("تم الحفظ في JSON لكن تعذرت إضافته إلى TXT: ${res.$3}");
    } else {
      _snack("تم حفظ السجل وإضافته إلى الملفات بنجاح.");
    }
    _clearForm();
    widget.onSaved();
  }

  InputDecoration _dec(String label, {bool enabled = true}) => InputDecoration(
        labelText: label,
        isDense: true,
        border: const OutlineInputBorder(),
        filled: true,
        // الحقل المقفول بيمشي باهت زي أي حقل معطّل في التطبيق
        fillColor: enabled ? Colors.white : const Color(0xFFF1F3F5),
      );

  Widget _combo(String label, String value, List<String> options,
      ValueChanged<String> onChanged,
      {bool editable = false, bool enabled = true}) {
    if (editable) {
      return _EditableCombo(
          label: label, value: value, options: options, onChanged: onChanged);
    }
    final items = options.toSet().toList();
    return DropdownButtonFormField<String>(
      initialValue: items.contains(value) ? value : null,
      isExpanded: true,
      decoration: _dec(label, enabled: enabled),
      items: items.map((o) => DropdownMenuItem(value: o, child: Text(o))).toList(),
      onChanged: enabled ? (v) => onChanged(v ?? "") : null,
    );
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: const Color(0xFFF2F4F7),
      body: SafeArea(
        child: Column(
          children: [
            Container(
              color: const Color(0xFF173B59),
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
              child: Row(
                children: [
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text("نظام تسجيل الذبائح والأضاحي",
                            style: TextStyle(color: Color(0xFFDCE8F1), fontSize: 11)),
                        Text(
                          _editIndex == null
                              ? "وضع الإدخال الجديد"
                              : "وضع التعديل - سجل رقم ${_editIndex! + 1}",
                          style: const TextStyle(
                              color: Color(0xFFFFEB3B),
                              fontSize: 12,
                              fontWeight: FontWeight.bold),
                        ),
                      ],
                    ),
                  ),
                  _countBadge(),
                  const SizedBox(width: 8),
                  _ModeToggle(
                    mode: _mode,
                    onChanged: _setMode,
                  ),
                ],
              ),
            ),
            Expanded(
              child: ListView(
                key: ValueKey(_formVersion),
                padding: const EdgeInsets.all(10),
                children: [
                  Card(
                    color: Colors.white,
                    child: Padding(
                      padding: const EdgeInsets.all(10),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          Row(
                            children: [
                              const Text("بيانات الذبيحة",
                                  style: TextStyle(
                                      fontWeight: FontWeight.bold,
                                      color: Color(0xFF173B59))),
                              const Spacer(),
                              TextButton.icon(
                                onPressed: _addTypeRow,
                                icon: const Icon(Icons.add, size: 16),
                                label: const Text("إضافة ذبيحة"),
                                style: TextButton.styleFrom(
                                  foregroundColor: const Color(0xFF173B59),
                                  padding:
                                      const EdgeInsets.symmetric(horizontal: 8),
                                  minimumSize: const Size(0, 34),
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 4),
                          _dashedLine(),
                          const SizedBox(height: 8),
                          _combo("الوكيل", _category, _categories, (v) {
                            setState(() {
                              _category = v;
                              // المتعاون الافتراضي للوكيل (لو متسجل في تاب قوائم)
                              final dc = str_(readAgentSettings(v.trim())["default_coop"]).trim();
                              if (dc.isNotEmpty) _coop = dc;
                            });
                            _trackAdahiSession();
                          }),
                          const SizedBox(height: 8),
                          _combo("بالتعاون مع", _coop, readOptions("coop_options"),
                              (v) {
                            setState(() => _coop = v);
                            _trackAdahiSession();
                          }, editable: true),
                          const SizedBox(height: 8),
                          _typeRowFields(
                            quantity: _quantity,
                            animal: _animal,
                            purpose: _purpose,
                            onAnimal: (v) {
                              setState(() => _animal = v);
                              _trackAdahiSession();
                            },
                            onPurpose: (v) => setState(() {
                              _purpose = v;
                              // الغرض في السطور الإضافية تابع لغرض السطر الأول
                              for (final r in _typeRows) {
                                r["purpose"] = v;
                              }
                            }),
                            onQuantity: (v) => setState(() => _quantity = v),
                            onZero: () {
                              setState(() => _quantity = "1");
                              _buzzZero();
                            },
                            // السطر الأول بيتحذف لما يبقى فيه سطور تانية
                            trailing: _typeRows.isEmpty
                                ? null
                                : IconButton(
                                    icon: const Icon(Icons.close,
                                        color: Color(0xFFB42318)),
                                    onPressed: _removeFirstType,
                                  ),
                          ),
                          for (var i = 0; i < _typeRows.length; i++) ...[
                            const SizedBox(height: 8),
                            _typeRowFields(
                              quantity: _typeRows[i]["quantity"] ?? "1",
                              animal: _typeRows[i]["animal"] ??
                                  kDhabaihDefaultAnimal,
                              purpose: _purpose,
                              purposeEnabled: false,
                              onAnimal: (v) =>
                                  setState(() => _typeRows[i]["animal"] = v),
                              onPurpose: (v) {},
                              onQuantity: (v) =>
                                  setState(() => _typeRows[i]["quantity"] = v),
                              onZero: () {
                                setState(() => _typeRows[i]["quantity"] = "1");
                                _buzzZero();
                              },
                              trailing: IconButton(
                                icon: const Icon(Icons.close,
                                    color: Color(0xFFB42318)),
                                onPressed: () => _removeTypeRow(i),
                              ),
                            ),
                          ],
                          const SizedBox(height: 8),
                          // النية واللقب في صف واحد بنفس العرض (زي الديسكتوب).
                          // النية بتختفي في وضع الأضاحي بنفس حركة خانة الصك:
                          // تضييق العرض مع قصّ المحتوى (خروج/دخول من اليمين)،
                          // واللقب بيتمدد مكانها.
                          LayoutBuilder(builder: (context, box) {
                            final half = ((box.maxWidth - 8) / 2)
                                .clamp(0.0, double.infinity)
                                .toDouble();
                            final showIntention = _mode != kModeAdahi;
                            return Row(
                              children: [
                                AnimatedContainer(
                                  duration: const Duration(milliseconds: 300),
                                  curve: Curves.easeOutCubic,
                                  width: showIntention ? half : 0,
                                  child: ClipRect(
                                    clipper: _HorizontalClip(),
                                    // SingleChildScrollView بدل OverflowBox: بيشتغل مع الارتفاع غير المحدود جوه الـListView
                                    child: SingleChildScrollView(
                                      scrollDirection: Axis.horizontal,
                                      physics: const NeverScrollableScrollPhysics(),
                                      clipBehavior: Clip.none,
                                      child: SizedBox(
                                        width: half,
                                        child: _combo("النية", _intention,
                                            readOptions("intentions"),
                                            (v) =>
                                                setState(() => _intention = v),
                                            editable: true),
                                      ),
                                    ),
                                  ),
                                ),
                                AnimatedContainer(
                                  duration: const Duration(milliseconds: 300),
                                  curve: Curves.easeOutCubic,
                                  width: showIntention ? 8 : 0,
                                ),
                                Expanded(
                                  child: _combo("اللقب", _title1,
                                      readOptions("titles"),
                                      (v) => setState(() => _title1 = v),
                                      editable: true),
                                ),
                              ],
                            );
                          }),
                        ],
                      ),
                    ),
                  ),
                  Card(
                    color: Colors.white,
                    child: Padding(
                      padding: const EdgeInsets.all(10),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          const Text("بيانات المتبرعين",
                              style: TextStyle(
                                  fontWeight: FontWeight.bold,
                                  color: Color(0xFF173B59))),
                          const SizedBox(height: 6),
                          for (var i = 0; i < _donors.length; i++) _donorRow(i),
                          Row(
                            children: [
                              // زر الإضافة (يمين) وإجمالي الصكوك في نفس الصف
                              Align(
                                alignment: Alignment.centerRight,
                                child: TextButton.icon(
                                  onPressed: () =>
                                      setState(() => _donors.add(DonorRow())),
                                  icon: const Icon(Icons.add),
                                  label: const Text("إضافة متبرع آخر"),
                                ),
                              ),
                              const Spacer(),
                              // الإجمالي بيظهر في وضع الأضاحي بس، بدخول تدريجي سريع
                              Flexible(
                                child: AnimatedOpacity(
                                  opacity: _mode == kModeAdahi ? 1.0 : 0.0,
                                  duration: const Duration(milliseconds: 250),
                                  child: Builder(builder: (context) {
                                    final total = _sookTotal();
                                    final over = total > 7;
                                    return Text(
                                      "الصكوك: $total من 7",
                                      maxLines: 1,
                                      overflow: TextOverflow.ellipsis,
                                      style: TextStyle(
                                        fontSize: 12,
                                        fontWeight: FontWeight.bold,
                                        color: over
                                            ? const Color(0xFFB42318)
                                            : Colors.grey.shade600,
                                      ),
                                    );
                                  }),
                                ),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ),
                  ),
                  Card(
                    color: Colors.white,
                    child: Padding(
                      padding: const EdgeInsets.all(10),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          const Text("تفاصيل إضافية وملاحظات (اختياري)",
                              style: TextStyle(
                                  fontWeight: FontWeight.bold,
                                  color: Color(0xFF173B59))),
                          const SizedBox(height: 6),
                          TextFormField(
                            initialValue: _bodyText,
                            maxLines: 3,
                            decoration: _dec("الملاحظات"),
                            onChanged: (v) => _bodyText = v,
                          ),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),
            if (_missing.isNotEmpty)
              Container(
                width: double.infinity,
                color: const Color(0xFFFDF1EE),
                padding:
                    const EdgeInsets.symmetric(horizontal: 12, vertical: 9),
                child: Text(
                  "ينقص $_missingLabel: ${_missing.join("، ")}",
                  textAlign: TextAlign.right,
                  style: const TextStyle(
                    color: Color(0xFFA02A12),
                    fontWeight: FontWeight.w700,
                    fontSize: 13,
                  ),
                ),
              ),
            Container(
              color: const Color(0xFFF2F4F7),
              padding: const EdgeInsets.all(10),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  TextButton(
                    onPressed: () => _navRecord(-1),
                    child: const Text("السابق"),
                  ),
                  TextButton(
                    onPressed: () => _navRecord(1),
                    child: const Text("التالي"),
                  ),
                  const Spacer(),
                  FilledButton.icon(
                    style: FilledButton.styleFrom(
                      backgroundColor: _isMultiType
                          ? const Color(0xFF1565C0)
                          : (_editIndex == null
                              ? const Color(0xFF176B43)
                              : const Color(0xFF1565C0)),
                      fixedSize: const Size(96, 44),
                      padding: const EdgeInsets.symmetric(horizontal: 8),
                    ),
                    onPressed: _isMultiType ? _printTypes : _save,
                    icon: Icon(
                        _isMultiType
                            ? Icons.print
                            : (_editIndex == null ? Icons.save : Icons.update),
                        size: 18),
                    label: Text(_isMultiType
                        ? "طباعة"
                        : (_editIndex == null ? "حفظ" : "تحديث")),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _donorRow(int i) {
    final d = _donors[i];
    return Card(
      margin: const EdgeInsets.symmetric(vertical: 4),
      elevation: 0,
      color: const Color(0xFFF7F9FB),
      child: Padding(
        padding: const EdgeInsets.all(6),
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.only(top: 6),
              child: IntrinsicHeight(
              child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // خانة الصك: بتظهر في وضع الأضاحي بس — دخول بالانزلاق من اليمين
                // للشمال وخروج من الشمال لليمين، واللقب الثاني بيتمدد/يضيق معاها
                AnimatedContainer(
                  duration: const Duration(milliseconds: 300),
                  curve: Curves.easeOutCubic,
                  width: _mode == kModeAdahi ? 60 : 0,
                  child: ClipRect(
                    clipper: _HorizontalClip(),
                    child: OverflowBox(
                        alignment: Alignment.centerRight,
                        minWidth: 60,
                        maxWidth: 60,
                        child: Row(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            SizedBox(
                              width: 54,
                              // عداد الصك زي عداد العدد: لمسة = +1،
                              // الحد الأقصى = 7 ناقص مجموع صكوك باقي المتبرعين،
                              // بعد الحد يرجع 0، لمسة مطولة = تصفير في أي وقت
                              child: GestureDetector(
                                // في وضع الذبائح الصك مقفول: القيمة تفضل 0 ومينفعش تتعدل
                                onTap: () {
                                  if (_mode != kModeAdahi) return;
                                  setState(() {
                                    final max =
                                        (7 - _sookTotal(exceptIndex: i)).clamp(0, 7);
                                    final v = (_parseIntAr(d.sook) ?? 0) + 1;
                                    d.sook = (v > max ? 0 : v).toString();
                                  });
                                },
                                onLongPress: () {
                                  if (_mode != kModeAdahi) return;
                                  setState(() => d.sook = "0");
                                  _buzzZero();
                                },
                                child: InputDecorator(
                                  decoration: _dec("الصك").copyWith(
                                      contentPadding: const EdgeInsets.symmetric(
                                          horizontal: 2, vertical: 10)),
                                  child: Center(child: Text(
                                    d.sook.isEmpty ? "0" : d.sook,
                                    textAlign: TextAlign.center,
                                    style: const TextStyle(
                                        fontSize: 18,
                                        fontWeight: FontWeight.bold),
                                  )),
                                ),
                              ),
                            ),
                            const SizedBox(width: 6),
                          ],
                        ),
                      ),
                  ),
                ),
                Expanded(
                  child: _EditableCombo(
                    label: "التمييز",
                    value: d.title2,
                    options: readOptions("professions"),
                    onChanged: (v) => d.title2 = v,
                  ),
                ),
                const SizedBox(width: 6),
                SizedBox(
                  width: 120,
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      Expanded(
                        child: _genderChip(context, "ذكر", d.gender == "ذكر",
                            () => setState(() {
                                  d.gender = "ذكر";
                                  d.title2 = matchTitleGender(d.title2, "ذكر");
                                })),
                      ),
                      const SizedBox(width: 3),
                      Expanded(
                        child: _genderChip(context, "أنثى", d.gender == "أنثى",
                            () => setState(() {
                                  d.gender = "أنثى";
                                  d.title2 = matchTitleGender(d.title2, "أنثى");
                                })),
                      ),
                    ],
                  ),
                ),
              ],
              ),
            )),
            const SizedBox(height: 6),
            Row(
              children: [
                Expanded(
                  child: TextFormField(
                    initialValue: d.name,
                    decoration: _dec("اسم المتبرع"),
                    onChanged: (v) => d.name = v,
                  ),
                ),
                // زرار حذف المتبرع في سطر الاسم
                IconButton(
                  icon: const Icon(Icons.close, color: Color(0xFFB42318)),
                  onPressed: () {
                    if (_donors.length <= 1) {
                      _snack("يجب أن يبقى متبرع واحد على الأقل.", error: true);
                      return;
                    }
                    setState(() => _donors.removeAt(i));
                  },
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// خانة قابلة للكتابة مع اقتراحات (زي الـ Combobox العادية في سطح المكتب).
class _EditableCombo extends StatefulWidget {
  const _EditableCombo({
    required this.label,
    required this.value,
    required this.options,
    required this.onChanged,
  });

  final String label;
  final String value;
  final List<String> options;
  final ValueChanged<String> onChanged;

  @override
  State<_EditableCombo> createState() => _EditableComboState();
}

class _EditableComboState extends State<_EditableCombo> {
  TextEditingController? _ctrl;

  @override
  void didUpdateWidget(covariant _EditableCombo old) {
    super.didUpdateWidget(old);
    // لو القيمة اتغيّرت من بره (مثلًا متعاون افتراضي للوكيل) نحدّث الحقل نفسه،
    // وأثناء الكتابة القيمة بتساوي النص فمفيش تأثير.
    final c = _ctrl;
    if (c != null && c.text != widget.value) {
      c.text = widget.value;
    }
  }

  @override
  Widget build(BuildContext context) {
    return Autocomplete<String>(
      initialValue: TextEditingValue(text: widget.value),
      optionsBuilder: (t) {
        if (t.text.isEmpty) return widget.options;
        return widget.options.where((o) => o.contains(t.text));
      },
      onSelected: widget.onChanged,
      fieldViewBuilder: (ctx, ctrl, focus, onSubmit) {
        _ctrl = ctrl;
        return TextField(
          controller: ctrl,
          focusNode: focus,
          decoration: InputDecoration(
            labelText: widget.label,
            isDense: true,
            border: const OutlineInputBorder(),
            filled: true,
            fillColor: Colors.white,
          ),
          onChanged: widget.onChanged,
        );
      },
    );
  }
}

Widget _genderChip(
    BuildContext context, String label, bool selected, VoidCallback onTap) {
  final cs = Theme.of(context).colorScheme;
  return Material(
    color: selected ? cs.secondaryContainer : Colors.transparent,
    shape: RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(8),
      side: selected ? BorderSide.none : BorderSide(color: cs.outlineVariant),
    ),
    child: InkWell(
      customBorder:
          RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
      onTap: onTap,
      child: SizedBox(
        child: Center(
          child: FittedBox(
            fit: BoxFit.scaleDown,
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (selected) ...[
                  const Icon(Icons.check, size: 16),
                  const SizedBox(width: 2),
                ],
                Text(label, style: const TextStyle(fontSize: 13)),
              ],
            ),
          ),
        ),
      ),
    ),
  );
}

/// قص أفقي بس: بيسيب العنوان العائم لحقل الصك يطلع فوق الحافة من غير ما يتقص.
class _HorizontalClip extends CustomClipper<Rect> {
  @override
  Rect getClip(Size size) =>
      Rect.fromLTRB(0, -24, size.width, size.height + 24);

  @override
  bool shouldReclip(covariant CustomClipper<Rect> oldClipper) => false;
}


/// مفتاح ذبائح/أضاحي: عرض ثابت (عرض وضع الأضاحي) في كل الأوضاع، الزرارين
/// ملزوقين، وعلامة الصح بتظهر بفيد + تكبير والمجموعة (علامة + كلمة) في النص.
class _ModeToggle extends StatelessWidget {
  const _ModeToggle({required this.mode, required this.onChanged});
  final String mode;
  final void Function(String) onChanged;

  static const double width = 170;
  static const double height = 40;
  static const _dur = Duration(milliseconds: 250);

  Widget _seg(BuildContext context, String value, String label) {
    final cs = Theme.of(context).colorScheme;
    final sel = mode == value;
    final fg = sel ? cs.onSecondaryContainer : cs.secondaryContainer;
    return Expanded(
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () => onChanged(value),
        child: AnimatedContainer(
          duration: _dur,
          curve: Curves.easeInOut,
          color: sel ? cs.secondaryContainer : Colors.transparent,
          alignment: Alignment.center,
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              AnimatedContainer(
                duration: _dur,
                curve: Curves.easeInOut,
                width: sel ? 18 : 0,
                child: ClipRect(
                  child: OverflowBox(
                    maxWidth: 18,
                    alignment: Alignment.center,
                    child: AnimatedOpacity(
                      duration: _dur,
                      opacity: sel ? 1 : 0,
                      child: AnimatedScale(
                        duration: _dur,
                        curve: Curves.easeOut,
                        scale: sel ? 1 : 0.2,
                        child: Icon(Icons.check, size: 18, color: fg),
                      ),
                    ),
                  ),
                ),
              ),
              AnimatedContainer(
                  duration: _dur, width: sel ? 8 : 0),
              Text(label,
                  style: TextStyle(
                      color: fg,
                      fontSize: 14,
                      fontWeight: FontWeight.w500)),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final cs = Theme.of(context).colorScheme;
    return Container(
      width: width,
      height: height,
      clipBehavior: Clip.antiAlias,
      decoration: ShapeDecoration(
        shape: StadiumBorder(side: BorderSide(color: cs.outline)),
      ),
      child: Row(
        children: [
          _seg(context, kModeDhabaih, "ذبائح"),
          Container(width: 1, color: cs.outline),
          _seg(context, kModeAdahi, "أضاحي"),
        ],
      ),
    );
  }
}
