// تبويب "رفع": رفع/حذف السجلات على الموقع عن طريق API + تحميل ملف الطباعة.
// منقول من UploadTab في donor_patched8 (وضع API فقط؛ Playwright غير ممكن على الموبايل).
import 'dart:async';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:path_provider/path_provider.dart';
import 'package:share_plus/share_plus.dart';

import 'creds.dart';
import 'engine/engine.dart';
import 'login_screen.dart';
import 'pdf_font_assets.dart';
import 'pdf_rust.dart';
import 'site_print_screen.dart';
import 'upload_client.dart';

class UploadTab extends StatefulWidget {
  const UploadTab({super.key, required this.onChanged});

  final VoidCallback onChanged;

  @override
  State<UploadTab> createState() => UploadTabState();
}

class UploadTabState extends State<UploadTab> {
  List<Map<String, dynamic>> _records = [];
  String _start = "1";
  String _end = "1";
  String _scatter = "";
  final TextEditingController _scatterCtrl = TextEditingController();
  String _mode = "idle"; // idle / upload / delete / print
  String _lastKind = "";
  bool _stopRequested = false;
  int _uploaded = 0;
  int _totalJobs = 0;
  int _deleted = 0;
  /// إجمالي السجلات المطلوب حذفها في العملية الحالية (0 = مش معروف).
  int _deleteTotal = 0;
  String _printPath = "";
  final List<String> _logs = [];
  final Set<String> _pendingUploaded = {};
  OmmahApiClient? _client;
  (String, String)? _creds;
  final ScrollController _logScroll = ScrollController();

  @override
  void initState() {
    super.initState();
    reload();
    CredsStore.load().then((c) => _creds = c);
  }

  /// يتأكد إن في بيانات دخول محفوظة، ولو مفيش يفتح شاشة الدخول.
  Future<bool> _ensureCreds() async {
    _creds ??= await CredsStore.load();
    if (_creds != null) return true;
    if (!mounted) return false;
    final done = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => LoginScreen(
          onDone: (loggedIn) => Navigator.of(context).pop(loggedIn),
        ),
      ),
    );
    _creds = await CredsStore.load();
    return done == true && _creds != null;
  }

  Future<OmmahApiClient?> _getClient() async {
    if (!await _ensureCreds()) {
      _log("⚠️ سجّل الدخول الأول من الشاشة الافتتاحية أو من هنا.");
      return null;
    }
    return _client ??= OmmahApiClient(
        log: _log, username: _creds!.$1, password: _creds!.$2);
  }

  void reload() {
    final lr = loadRecords();
    final records = lr.$1 ?? [];
    setState(() {
      _records = records;
      _start = "1";
      _end = records.isEmpty ? "" : records.length.toString();
      _scatter = "";
      _scatterCtrl.text = "";
    });
  }

  /// يملأ خانة الأرقام المتفرقة بأرقام سجلات محددة (من تبويب السجل).
  void prefillScatter(List<int> numbers) {
    final text = numbers.join(", ");
    setState(() {
      _scatter = text;
      _scatterCtrl.text = text;
    });
  }

  @override
  void dispose() {
    _scatterCtrl.dispose();
    super.dispose();
  }

  void _log(String msg) {
    if (!mounted) return;
    setState(() => _logs.add(msg));
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (_logScroll.hasClients) {
        _logScroll.jumpTo(_logScroll.position.maxScrollExtent);
      }
    });
  }

  void _snack(String msg) {
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(msg)));
  }

  List<(int, Map<String, dynamic>)>? _buildJobs() {
    final total = _records.length;
    if (total == 0) {
      _snack("لا توجد سجلات في السجل الحالي.");
      return null;
    }
    final text = _scatter.trim();
    List<int> nums;
    if (text.isNotEmpty) {
      nums = [];
      for (final m in RegExp(r"[0-9]+").allMatches(text)) {
        final n = int.parse(m.group(0)!);
        if (!nums.contains(n)) nums.add(n);
      }
      final bad = nums.where((n) => n < 1 || n > total).toList();
      if (bad.isNotEmpty || nums.isEmpty) {
        _snack(bad.isNotEmpty
            ? "أرقام خارج النطاق (1 - $total): ${bad.join("، ")}"
            : "لا توجد أرقام صحيحة.");
        return null;
      }
    } else {
      final a = int.tryParse(_start) ?? 1;
      final b = int.tryParse(_end) ?? total;
      if (a < 1 || b > total || a > b) {
        _snack("المدى غير صحيح: لازم 1 ≤ البداية ≤ النهاية ≤ $total.");
        return null;
      }
      nums = [for (var i = a; i <= b; i++) i];
    }
    return nums.map((n) => (n, _records[n - 1])).toList();
  }

  Future<void> _startUpload() async {
    final jobs = _buildJobs();
    if (jobs == null) return;
    setState(() {
      _mode = _lastKind = "upload";
      _uploaded = 0;
      _totalJobs = jobs.length;
      _stopRequested = false;
    });
    _log("=== بدء رفع ${jobs.length} سجل (API) ===");
    final client = await _getClient();
    if (client == null) {
      setState(() => _mode = "idle");
      return;
    }
    var done = 0;
    for (final (number, record) in jobs) {
      if (_stopRequested) {
        _log("⏹ تم الإيقاف بطلب المستخدم.");
        break;
      }
      _log("--- رفع السجل رقم $number (API) ---");
      final res = await client.uploadRecord(record, number);
      if (res.$1) {
        done++;
        final code = str_(record["code"]).trim();
        if (code.isNotEmpty) _pendingUploaded.add(code);
        if (mounted) setState(() => _uploaded = done);
        // علّم المرفوع أول بأول
        if (_pendingUploaded.isNotEmpty) {
          markRecordsUploaded(_pendingUploaded.toList());
          _pendingUploaded.clear();
        }
      } else {
        _log("❌ فشل رفع السجل رقم $number: ${res.$2}");
      }
    }
    _log("=== تم الانتهاء: اترفع $done من ${jobs.length} ===");
    if (mounted) setState(() => _mode = "idle");
    widget.onChanged();
  }

  /// حذف سجلات محددة من الموقع بالكود (من تبويب السجلات).
  Future<void> deleteByCodes(List<String> codes, Map<String, String> localNames) async {
    if (_mode != "idle") return;
    final client = await _getClient();
    if (client == null || !mounted) return;
    setState(() => _mode = _lastKind = "delete");
    _log("=== حذف المحدد من الموقع (${codes.length}) ===");
    try {
      final m = await client.findSiteRowsByCodes(codes);
      if (!mounted) return;
      if (m.ambiguous.isNotEmpty) {
        _log("⛔ رفض: أكواد ليها أكتر من ذبيحة على الموقع: ${m.ambiguous.join(', ')}");
        await _info("اتوقف الحذف",
            "الأكواد دي ظهرت أكتر من مرة على الموقع وما اتحذفش حاجة:\n${m.ambiguous.join('\n')}");
        return;
      }
      if (m.matched.isEmpty) {
        await _info("مفيش حاجة تتحذف",
            "الأكواد دي مش موجودة على الموقع:\n${m.missing.join('\n')}");
        return;
      }
      final lines = m.matched
          .map((r) => "• ${r.code}  ${r.names.isNotEmpty ? r.names : (localNames[r.code] ?? '')}")
          .join("\n");
      final miss = m.missing.isEmpty
          ? ""
          : "\n\nمش موجودة على الموقع (هتتخطى):\n${m.missing.join('\n')}";
      final ok = await showDialog<bool>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text("حذف ${m.matched.length} من الموقع؟"),
          content: SingleChildScrollView(
              child: Text("$lines$miss\n\nلا يمكن التراجع عن الحذف.")),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(ctx, false),
                child: const Text("إلغاء")),
            FilledButton(
                style: FilledButton.styleFrom(backgroundColor: Colors.red),
                onPressed: () => Navigator.pop(ctx, true),
                child: const Text("حذف")),
          ],
        ),
      );
      if (ok != true) {
        _log("تم الإلغاء، ما اتحذفش حاجة.");
        return;
      }
      // سجل ورا سجل: السطر بيطلع أول ما الحذف بتاعه يخلص، والعداد بيتحرك معاه
      _stopRequested = false;
      _deleteTotal = m.matched.length;
      if (mounted) setState(() => _deleted = 0);
      _log("--- بدء الحذف سجل ورا سجل (${m.matched.length}) ---");
      final (done, failed) = await client.deleteSiteRows(
        m.matched,
        stopFlag: () => _stopRequested,
        onProgress: (i, total) {
          if (mounted) setState(() => _deleted = i);
        },
        onDeleted: (r) => markRecordsDeleted([r.code]),
      );
      if (done.isNotEmpty) markRecordsDeleted(done.map((r) => r.code).toList());
      widget.onChanged();
      if (!mounted) return;
      setState(() => _deleted = done.length);
      await _info(
          "تقرير الحذف",
          "اتحذف: ${done.length}\n"
          "${failed.isEmpty ? '' : 'فشل: ${failed.map((r) => r.code).join(', ')}\n'}"
          "${m.missing.isEmpty ? '' : 'مش موجود على الموقع: ${m.missing.join(', ')}'}");
    } catch (e) {
      _log("❌ خطأ في الحذف: $e");
      if (mounted) await _info("خطأ", "$e");
    } finally {
      if (mounted) setState(() => _mode = "idle");
    }
  }

  Future<void> _info(String title, String body) => showDialog<void>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(title),
          content: SingleChildScrollView(child: Text(body)),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(ctx), child: const Text("تمام"))
          ],
        ),
      );

  Future<void> _startDelete() async {
    // متفرقة (لو فيها قيمة) ليها الأولوية، وبعدها من/إلى لو مش المدى الكامل.
    // مخزن فاضي = مفيش مدى مطلوب: الحذف بيمسح كل اللي على الموقع (زي الديسكتوب)،
    // وإلا كان «إلى» الافتراضي (1) بيتحسب مدى مختار فيفشل الحذف.
    final total = _records.length;
    final a = int.tryParse(_start) ?? 1;
    final b = int.tryParse(_end) ?? total;
    final specified =
        _scatter.trim().isNotEmpty || (total > 0 && (a != 1 || b != total));
    if (specified) {
      final jobs = _buildJobs();
      if (jobs == null) return;
      final codes = [for (final j in jobs) str_(j.$2["code"])];
      final names = {
        for (final j in jobs)
          str_(j.$2["code"]): (j.$2["donors"] is List &&
                  (j.$2["donors"] as List).isNotEmpty)
              ? str_(((j.$2["donors"] as List).first as Map)["name"])
              : ""
      };
      await deleteByCodes(codes, names);
      return;
    }
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text("تأكيد الحذف"),
        content: const Text(
            "سيتم حذف كل الذبائح الظاهرة في صفحة الذبائح على الموقع.\nلا يمكن التراجع عن هذا الإجراء.\n\nهل أنت متأكد؟"),
        actions: [
          TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text("إلغاء")),
          FilledButton(
              style: FilledButton.styleFrom(backgroundColor: Colors.red),
              onPressed: () => Navigator.pop(ctx, true),
              child: const Text("حذف")),
        ],
      ),
    );
    if (ok != true) return;
    setState(() {
      _mode = _lastKind = "delete";
      _deleted = 0;
      _deleteTotal = 0;
      _stopRequested = false;
    });
    _log("=== بدء حذف الذبائح من الموقع (API) ===");
    final client = await _getClient();
    if (client == null) {
      setState(() => _mode = "idle");
      return;
    }
    // سجلات التطبيق بتتحذف سجل ورا سجل وسطره في وقته، وبعدها نداء «حذف الكل»
    // الأخير للي فاضل على الموقع (سجلات مش موجودة في التطبيق).
    final rows = <SiteRow>[];
    for (final rec in _records) {
      final code = str_(rec["code"]).trim();
      if (code.isEmpty) continue;
      final donors = rec["donors"];
      final names = (donors is List && donors.isNotEmpty && donors.first is Map)
          ? str_((donors.first as Map)["name"])
          : "";
      rows.add(SiteRow("", code, names));
    }
    if (mounted) setState(() => _deleted = 0);
    _log("--- حذف الكل: بنقرا سجلات الموقع ونحذف سجل ورا سجل ---");
    final deleted = await client.deleteAllSacrifices(
      () => _stopRequested,
      rows: rows,
      onProgress: (done, total) {
        if (!mounted) return;
        setState(() {
          _deleted = done;
          _deleteTotal = total;
        });
      },
    );
    if (client.deletedCodes.isNotEmpty) {
      markRecordsDeleted(List<String>.from(client.deletedCodes));
      widget.onChanged();
    }
    if (mounted) {
      setState(() {
        _deleted = deleted;
        _mode = "idle";
      });
    }
  }

  Future<void> _startPrintDownload() async {
    // تحميل = ملف الموقع الحقيقي: بنفتح صفحة معاينة الطباعة للموقع في WebView
    // بنفس جلسة الدخول، والطباعة/الحفظ PDF بتتم من زرار الطباعة جوه الشاشة
    // (معاينة طباعة أندرويد) — نفس تنسيق الموقع وخطوطه ولوجو الموقع بالظبط.
    // المدى: «متفرقة» ليها الأولوية، وبعدها «من/إلى» لو مش المدى الكامل.
    // مفيش مدى = ذبائح اليوم زي الأول.
    final total = _records.length;
    final a = int.tryParse(_start) ?? 1;
    final b = int.tryParse(_end) ?? total;
    final specified =
        _scatter.trim().isNotEmpty || (total > 0 && (a != 1 || b != total));
    var codes = <String>[];
    if (specified) {
      final jobs = _buildJobs();
      if (jobs == null || !mounted) return;
      codes = [
        for (final j in jobs)
          if (str_(j.$2["code"]).isNotEmpty) str_(j.$2["code"])
      ];
      if (codes.isEmpty) {
        _snack("مفيش أكواد في المدى المختار.");
        return;
      }
    }
    _log(codes.isEmpty
        ? "تحميل PDF: ذبائح اليوم (مفيش مدى مختار)"
        : "تحميل PDF: ${codes.length} سجل من المدى المختار");
    final client = await _getClient();
    if (client == null || !mounted) return;
    // لازم جلسة دخول حقيقية قبل فتح صفحة الطباعة: الكوكيز بتتملى جوه login()
    // بس، والـ client بتاع شاشة البداية بيتقفل بعد الدخول — فلو المستخدم دخل
    // من بره (شاشة البداية) الكوكيز هنا فاضية والموقع بيطلب تسجيل دخول تاني.
    if (!client.loggedIn || client.sessionCookies.isEmpty) {
      setState(() {
        _mode = _lastKind = "print";
      });
      _log("جاري تسجيل الدخول للموقع...");
      final res = await client.login();
      if (!mounted) return;
      setState(() => _mode = "idle");
      if (res != LoginResult.success || client.sessionCookies.isEmpty) {
        _log("❌ تعذر تسجيل الدخول، مش هنقدر نفتح صفحة الطباعة.");
        _snack("تعذر تسجيل الدخول للموقع. حاول تاني.");
        return;
      }
    }
    if (!mounted) return;
    await Navigator.of(context).push(MaterialPageRoute(
      builder: (_) =>
          SitePrintScreen(cookies: client.sessionCookies, codes: codes),
    ));
  }

  Future<void> _startPdf() async {
    final jobs = _buildJobs();
    if (jobs == null) return;
    setState(() {
      _mode = _lastKind = "pdf";
      _printPath = "";
    });
    _log("=== إنشاء ملف PDF (${jobs.length} سجل) ===");
    try {
      final records = [
        for (final (_, record) in jobs) applyAgentSettings(record)
      ];
      // الطباعة بقت من كريت راست — نفس كود سطح المكتب ونفس صفحة أندرويد.
      // لو المكتبة مش متاحة بنرجع لباني دارت القديم.
      final warnings = <String>[];
      Uint8List? bytes = await renderWithRust(records);
      if (bytes == null) {
        final builder = await loadPdfBuilder();
        for (final record in records) {
          builder.addRecord(record);
        }
        bytes = await builder.save();
        warnings.addAll(builder.warnings);
      } else {
        warnings.addAll(RustPdf.lastWarnings());
      }
      final dir = await getApplicationDocumentsDirectory();
      final now = DateTime.now();
      final name =
          "ذبائح_${now.year}-${now.month.toString().padLeft(2, "0")}-${now.day.toString().padLeft(2, "0")}_${now.hour.toString().padLeft(2, "0")}-${now.minute.toString().padLeft(2, "0")}-${now.second.toString().padLeft(2, "0")}.pdf";
      final path = "${dir.path}/$name";
      await File(path).writeAsBytes(bytes, flush: true);
      _log("✅ تم إنشاء ملف PDF: $name");
      for (final w in warnings.toSet()) {
        _log("⚠️ $w");
      }
      if (!mounted) return;
      setState(() {
        _printPath = path;
        _mode = "idle";
      });
      await Share.shareXFiles([XFile(path)], text: "ملف طباعة الذبائح");
    } catch (e) {
      _log("❌ تعذر إنشاء ملف PDF: $e");
      if (mounted) setState(() => _mode = "idle");
    }
  }

  void _stop() {
    _stopRequested = true;
    _log("⏹ جاري الإيقاف...");
  }

  String get _counterText {
    if (_lastKind == "delete") {
      return _mode == "delete"
          ? (_deleteTotal > 0
              ? "جاري الحذف: $_deleted / $_deleteTotal"
              : "جاري الحذف...")
          : "تم حذف: $_deleted";
    }
    if (_lastKind == "print" || _lastKind == "pdf") {
      if (_mode == "print") return "جاري تحميل ملف الطباعة...";
      if (_mode == "pdf") return "جاري إنشاء ملف PDF...";
      return _printPath.isNotEmpty ? "تم حفظ الملف" : "لم يتم حفظ الملف";
    }
    if (_lastKind == "upload") return "تم رفع: $_uploaded / $_totalJobs";
    return "";
  }

  Color get _counterColor {
    if (_lastKind == "delete") return const Color(0xFFC62828);
    if (_lastKind == "print" || _lastKind == "pdf") {
      if (_mode == "print") return const Color(0xFF1565C0);
      if (_mode == "pdf") return const Color(0xFF6A1B9A);
      return _printPath.isNotEmpty ? const Color(0xFF2E7D32) : const Color(0xFFC62828);
    }
    return const Color(0xFF2E7D32);
  }

  @override
  Widget build(BuildContext context) {
    final idle = _mode == "idle";
    return Scaffold(
      backgroundColor: const Color(0xFFF2F4F7),
      body: SafeArea(
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(12, 12, 12, 4),
              child: Row(
                children: [
                  Expanded(
                    child: Text("السجل الحالي",
                        style: TextStyle(color: Colors.grey.shade700),
                        overflow: TextOverflow.ellipsis),
                  ),
                  Text("عدد السجلات: ${_records.length}",
                      style: const TextStyle(fontWeight: FontWeight.bold)),
                  IconButton(icon: const Icon(Icons.refresh), onPressed: idle ? reload : null),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
              child: Row(
                children: [
                  const Text("من:"),
                  const SizedBox(width: 4),
                  SizedBox(
                    width: 48,
                    child: TextFormField(
                      initialValue: _start,
                      key: ValueKey("s$_start${_records.length}"),
                      keyboardType: TextInputType.number,
                      textAlign: TextAlign.center,
                      decoration: const InputDecoration(
                          isDense: true, border: OutlineInputBorder(), filled: true, fillColor: Colors.white),
                      onChanged: (v) => _start = v,
                    ),
                  ),
                  const SizedBox(width: 8),
                  const Text("إلى:"),
                  const SizedBox(width: 4),
                  SizedBox(
                    width: 48,
                    child: TextFormField(
                      initialValue: _end,
                      key: ValueKey("e$_end${_records.length}"),
                      keyboardType: TextInputType.number,
                      textAlign: TextAlign.center,
                      decoration: const InputDecoration(
                          isDense: true, border: OutlineInputBorder(), filled: true, fillColor: Colors.white),
                      onChanged: (v) => _end = v,
                    ),
                  ),
                  const SizedBox(width: 8),
                  const Text("متفرقة:"),
                  const SizedBox(width: 4),
                  Expanded(
                    child: TextFormField(
                      controller: _scatterCtrl,
                      textAlign: TextAlign.right,
                      decoration: const InputDecoration(
                          hintText: "مثال: 1, 3, 7",
                          isDense: true,
                          border: OutlineInputBorder(),
                          filled: true,
                          fillColor: Colors.white),
                      onChanged: (v) => _scatter = v,
                    ),
                  ),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.all(8),
              child: Column(
                children: [
                  Row(
                    children: [
                      Expanded(
                        child: FilledButton.icon(
                          style: FilledButton.styleFrom(
                              backgroundColor: const Color(0xFF176B43)),
                          onPressed: idle ? _startUpload : null,
                          icon: const Icon(Icons.cloud_upload_outlined, size: 18),
                          label: const Text("رفع"),
                        ),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: FilledButton.icon(
                          style: FilledButton.styleFrom(
                              backgroundColor: const Color(0xFFC0392B)),
                          onPressed: idle ? _startDelete : null,
                          icon: const Icon(Icons.delete_outline, size: 18),
                          label: const Text("حذف"),
                        ),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: FilledButton.icon(
                          style: FilledButton.styleFrom(
                              backgroundColor: const Color(0xFFB26A00)),
                          onPressed: idle ? null : _stop,
                          icon: const Icon(Icons.stop_circle_outlined, size: 18),
                          label: const Text("إيقاف"),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 8),
                  Row(
                    children: [
                      Expanded(
                        child: FilledButton.icon(
                          style: FilledButton.styleFrom(
                              backgroundColor: const Color(0xFF1565C0)),
                          onPressed: idle ? _startPrintDownload : null,
                          icon: const Icon(Icons.download, size: 18),
                          label: const Text("تحميل PDF"),
                        ),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: FilledButton.icon(
                          style: FilledButton.styleFrom(
                              backgroundColor: const Color(0xFF6A1B9A)),
                          onPressed: idle ? _startPdf : null,
                          icon: const Icon(Icons.picture_as_pdf, size: 18),
                          label: const Text("إنشاء PDF"),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
            Expanded(
              child: Container(
                margin: const EdgeInsets.symmetric(horizontal: 12),
                decoration: BoxDecoration(
                  color: const Color(0xFFFBFCFD),
                  border: Border.all(color: Colors.grey.shade300),
                ),
                child: ListView.builder(
                  controller: _logScroll,
                  padding: const EdgeInsets.all(8),
                  itemCount: _logs.length,
                  itemBuilder: (ctx, i) => Text(_logs[i],
                      textAlign: TextAlign.right,
                      style: const TextStyle(fontSize: 12)),
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.all(10),
              child: Text(_counterText,
                  style: TextStyle(
                      fontSize: 15,
                      fontWeight: FontWeight.bold,
                      color: _counterColor)),
            ),
          ],
        ),
      ),
    );
  }
}
