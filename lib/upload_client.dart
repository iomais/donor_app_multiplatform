// عميل API لموقع أمة واحدة — غلاف رفيع على عميل Rust المشترك (donor_core::site).
// الشبكة كلها هناك: دخول -> قراءة صفحة الإنشاء (توكن + خيارات) -> رفع/حذف.
// تحميل ملف الطباعة مش هنا (بيفتح في WebView من شاشة الطباعة).
import 'dart:async';
import 'dart:convert';

import 'engine/engine.dart';
import 'engine/rust/rust_core.dart';

const String kUploadSite = "https://app.ommah-waheda.org";
// بيانات الدخول بتتدخل من شاشة تسجيل الدخول وتتخزن مشفرة على الجهاز (CredsStore).

/// نتيجة محاولة الدخول — عشان الشاشة توضح سبب الفشل بالظبط.
enum LoginResult { success, wrongCredentials, networkError, serverError }

class OmmahApiClient {
  OmmahApiClient(
      {void Function(String msg)? log,
      this.sourceJsonPath,
      required String username,
      required String password})
      : log = log ?? ((_) {}),
        _username = username,
        _password = password;

  final void Function(String msg) log;
  final String? sourceJsonPath;
  final String _username;
  final String _password;

  /// رقم الجلسة في مكتبة Rust المشتركة (-1 = لسه ماتفتحتش).
  int _handle = -1;
  Map<String, String> _cookies = {};

  bool loggedIn = false;
  Map<String, String> categoryIds = {};
  Map<String, String> animalIds = Map.of(ANIMAL_IDS);
  Map<String, String> purposeIds = Map.of(PURPOSE_IDS);
  String defaultCode = "";
  String createActionUrl = "$kUploadSite/sacrifices";

  /// أكواد الذبائح اللي اتحذفت فعلا في آخر "حذف الكل".
  final List<String> deletedCodes = [];

  /// كوكيز الجلسة بعد تسجيل الدخول — بتتحقن في WebView صفحة الطباعة.
  Map<String, String> get sessionCookies => Map<String, String>.from(_cookies);

  // ---------- الجلسة ----------
  Future<int> _session() async {
    if (_handle >= 0) return _handle;
    _handle = await RustSite.open(
        _username, _password, getAppDirectory(), optionsJsonForCore());
    return _handle;
  }

  Future<Map<String, dynamic>> _call(String op, [String arg = '']) async {
    final handle = await _session();
    return RustSite.run(handle, op, arg);
  }

  static void _fillMaps(Map<String, String> target, Object? source) {
    if (source is! Map) return;
    target.clear();
    source.forEach((k, v) => target["$k"] = "$v");
  }

  Future<void> _refreshCookies() async {
    try {
      final res = await _call('cookies');
      final list = res['cookies'];
      if (list is List) {
        _cookies = {
          for (final e in list)
            if (e is List && e.length >= 2) "${e[0]}": "${e[1]}"
        };
      }
      if (res['logged_in'] == true) loggedIn = true;
    } catch (_) {}
  }

  // ---------- دخول ----------
  Future<LoginResult> login() async {
    try {
      final res = await _call('login');
      if (res['ok'] == true) {
        loggedIn = true;
        defaultCode = (res['default_code'] ?? '').toString();
        final maps = res['maps'];
        if (maps is Map) {
          _fillMaps(categoryIds, maps['categories']);
          _fillMaps(animalIds, maps['animals']);
          _fillMaps(purposeIds, maps['purposes']);
        }
        await _refreshCookies();
        log("✅ تم تسجيل الدخول.");
        return LoginResult.success;
      }
      final err = (res['error'] ?? '').toString();
      log("❌ $err");
      if (err.contains("تعذر الاتصال")) return LoginResult.networkError;
      if (err.contains("كلمة المرور") || err.contains("تعذر تسجيل الدخول")) {
        return LoginResult.wrongCredentials;
      }
      return LoginResult.serverError;
    } catch (e) {
      log("❌ تعذر الاتصال بالموقع: $e");
      return LoginResult.networkError;
    }
  }

  /// قراءة أرقام الأنواع والأغراض من فورم الموقع (قراءة بس — مفيش أي كتابة).
  Future<Map<String, dynamic>> fetchSiteOptions() async {
    try {
      final res = await _call('site_options');
      if (res['ok'] == true) return res;
      return {
        'ok': false,
        'error': (res['error'] ?? 'تعذرت القراءة من الموقع.').toString()
      };
    } catch (e) {
      return {'ok': false, 'error': 'تعذر الاتصال بالموقع: $e'};
    }
  }

  // ---------- رفع ----------
  /// رفع سجل واحد. نفس حقول البايثون بالحرف (الفئة/النوع/الغرض أرقام، وquota).
  Future<(bool, String)> uploadRecord(Map<String, dynamic> record, int index,
      {bool forceDuplicate = true}) async {
    try {
      final res = await _call('upload', jsonEncode(record));
      if (res['ok'] == true) {
        final code = (res['code'] ?? '').toString();
        if (code.isNotEmpty) record["code"] = code;
        commitCodeSerial(record, code);
        log("✅ تم رفع السجل $index بنجاح (الكود: $code).");
        await _refreshCookies();
        return (true, "ok");
      }
      final reason = (res['reason'] ?? res['error'] ?? "رفض الموقع السجل.").toString();
      log("⚠️ السجل $index: $reason");
      return (false, reason);
    } catch (e) {
      log("❌ خطأ أثناء رفع السجل $index: $e");
      return (false, "net_error: $e");
    }
  }

  // ---------- بحث وحذف ----------
  Future<SiteMatchResult> findSiteRowsByCodes(List<String> codes) async {
    final rows = <SiteRow>[];
    try {
      final res = await _call('search', jsonEncode(codes));
      for (final r in (res['rows'] as List? ?? const [])) {
        if (r is Map) {
          rows.add(SiteRow("${r['id']}", "${r['code'] ?? ''}", "${r['names'] ?? ''}"));
        }
      }
    } catch (e) {
      log("❌ تعذر البحث على الموقع: $e");
    }
    return matchSiteRowsByCode(rows, codes);
  }

  /// حذف السجلات من الموقع **سجل ورا سجل**: كل سطر لوج بيتكتب أول ما الحذف
  /// بتاعه يخلص، زي لوج الديسكتوب — مش كله مرة واحدة في الآخر.
  /// [stopFlag] بيتفحص قبل كل سجل، و[onProgress] بيتبعتله (اللي خلص، الإجمالي)،
  /// و[onDeleted] بينده لكل سجل اتحذف فعلاً عشان حالته تتغير في نفس اللحظة.
  Future<(List<SiteRow>, List<SiteRow>)> deleteSiteRows(
    List<SiteRow> rows, {
    bool Function()? stopFlag,
    void Function(int done, int total)? onProgress,
    void Function(SiteRow row)? onDeleted,
  }) async {
    final done = <SiteRow>[];
    final failed = <SiteRow>[];
    if (rows.isEmpty) return (done, failed);
    for (var i = 0; i < rows.length; i++) {
      if (stopFlag != null && stopFlag()) {
        log("⏹ تم الإيقاف بطلب المستخدم.");
        break;
      }
      final r = rows[i];
      onProgress?.call(i + 1, rows.length);
      final label = siteRowText(r.code, r.names);
      try {
        // نداء لكل سجل لوحده عشان السطر يطلع في وقته (نفس اللي الديسكتوب بيعمله)
        final res = await _call('delete', jsonEncode([r.code]));
        if (res['ok'] != true) {
          failed.add(r);
          log("⚠️ ما اتحذفتش الذبيحة (كود $label).");
          final err = "${res['error'] ?? ''}".trim();
          if (err.isNotEmpty) log("سبب الفشل: $err");
          continue;
        }
        final deleted = <String>{
          for (final c in (res['codes'] as List? ?? const [])) "$c".trim().toUpperCase()
        };
        final failedCount = (res['failed'] as num?)?.toInt() ?? 0;
        final missingCount = (res['missing'] as num?)?.toInt() ?? 0;
        if (deleted.contains(r.code.trim().toUpperCase())) {
          done.add(r);
          log("🗑 تم حذف الذبيحة (كود $label).");
          onDeleted?.call(r);
        } else if (missingCount > 0) {
          failed.add(r);
          log("⚠️ مش موجود على الموقع: $label");
        } else if (failedCount > 0) {
          failed.add(r);
          log("⚠️ ما اتحذفتش الذبيحة (كود $label).");
        } else {
          failed.add(r);
          log("⚠️ ما اتحذفتش الذبيحة (كود $label).");
        }
      } catch (e) {
        failed.add(r);
        log("⚠️ ما اتحذفتش الذبيحة (كود $label): $e");
      }
    }
    return (done, failed);
  }

  /// حذف كل الذبائح اللي على الموقع (زي زر «حذف الكل» في السكريبت القديم).
  ///
  /// بنقرا صفوف صفحة السجلات من الموقع (نفس `page_rows` اللي الديسكتوب بيقراها
  /// في `site_rows`)، وبعدها بنحذف **سجل ورا سجل** وكل سطر بيطلع في وقته —
  /// نفس مسار «حذف المحدد» بالظبط. الصفحة 50 سجل، فبنعيد القراءة لحد ما ترجع
  /// فاضية (نفس حلقة `delete_by_codes` في الكور).
  Future<int> deleteAllSacrifices(
    bool Function() stopFlag, {
    List<SiteRow> rows = const [],
    void Function(int done, int total)? onProgress,
  }) async {
    deletedCodes.clear();
    if (!loggedIn && await login() != LoginResult.success) return 0;
    final handle = await _session();
    // «إيقاف» بيوصل لـRust من هنا، والطلب نفسه شغال في isolate تاني.
    Timer? poller;
    poller = Timer.periodic(const Duration(milliseconds: 200), (_) {
      if (stopFlag()) RustSite.cancelNow(handle);
    });
    var deleted = 0;
    var failedTotal = 0;
    // الأكواد اللي اتحاولناها: اللي فشل مش بنعيده تاني في الجولة اللي بعدها
    // (زي وقفة الكور لما جولة كاملة ما بتحذفش حاجة).
    final attempted = <String>{};
    try {
      for (var round = 0; round < 200; round++) {
        if (stopFlag()) {
          log("⏹ تم الإيقاف بطلب المستخدم.");
          return deleted;
        }
        final page = await RustSite.run(handle, 'rows');
        if (page['ok'] != true) {
          log("❌ ${page['error']}");
          break;
        }
        final fresh = <SiteRow>[];
        for (final r in (page['rows'] as List? ?? const [])) {
          if (r is! Map) continue;
          final row = SiteRow(
              "${r['id']}", "${r['code'] ?? ''}", "${r['names'] ?? ''}");
          final key = row.code.trim().toUpperCase();
          if (key.isEmpty || !attempted.add(key)) continue;
          fresh.add(row);
        }
        if (fresh.isEmpty) break;
        final base = deleted;
        for (var i = 0; i < fresh.length; i++) {
          if (stopFlag()) {
            log("⏹ تم الإيقاف بطلب المستخدم.");
            return deleted;
          }
          final r = fresh[i];
          onProgress?.call(base + i + 1, base + fresh.length);
          final label = siteRowText(r.code, r.names);
          try {
            // نداء لكل سجل لوحده عشان السطر يطلع في وقته
            final out = await RustSite.run(handle, 'delete', jsonEncode([r.code]));
            if (out['stopped'] == true) {
              log("⏹ تم الإيقاف بطلب المستخدم.");
              return deleted;
            }
            final got = <String>{
              for (final c in (out['codes'] as List? ?? const []))
                "$c".trim().toUpperCase()
            };
            final failedCount = (out['failed'] as num?)?.toInt() ?? 0;
            final missing = (out['missing'] as num?)?.toInt() ?? 0;
            if (out['ok'] == true && got.contains(r.code.trim().toUpperCase())) {
              deleted += 1;
              deletedCodes.add(r.code.trim());
              log("🗑 تم حذف الذبيحة (كود $label).");
            } else {
              failedTotal += 1;
              log("⚠️ ما اتحذفتش الذبيحة (كود $label).");
              final err = "${out['error'] ?? ''}".trim();
              if (err.isNotEmpty) {
                log("سبب الفشل: $err");
              } else if (missing > 0) {
                log("سبب الفشل: مش موجود على الموقع.");
              } else if (failedCount > 0) {
                log("سبب الفشل: الموقع رفض الحذف.");
              }
            }
          } catch (e) {
            failedTotal += 1;
            log("⚠️ ما اتحذفتش الذبيحة (كود $label): $e");
          }
        }
      }
      // سجلات التطبيق اللي مش على الموقع: عددهم مرة واحدة بدل سطر لكل واحد
      final localOnly = <String>{};
      for (final r in rows) {
        final key = r.code.trim().toUpperCase();
        if (key.isEmpty || attempted.contains(key)) continue;
        localOnly.add(key);
      }
      if (localOnly.isNotEmpty) {
        log("ℹ️ ${localOnly.length} سجل من التطبيق مش موجود على الموقع — اتخطى.");
      }
      log(deleted == 0 && failedTotal == 0
          ? "✅ لا توجد ذبائح متبقية للحذف."
          : "🗑 تم حذف $deleted ذبيحة.");
      return deleted;
    } catch (e) {
      log("❌ خطأ في حذف الكل: $e");
      return deleted;
    } finally {
      poller.cancel();
    }
  }

  void close() {
    final handle = _handle;
    _handle = -1;
    if (handle >= 0) RustSite.closeNow(handle);
  }
}

class SiteRow {
  final String id;
  final String code;
  final String names;
  const SiteRow(this.id, this.code, this.names);
}

/// نص السجل في لوج الحذف: الكود + أسماء المتبرعين (نفس شكل لوج الرفع).
String siteRowText(String code, String names) {
  final c = code.trim();
  final n = names.trim();
  final head = c.isNotEmpty ? c : '?';
  return n.isEmpty ? head : '$head — $n';
}

/// نفس الحاجة لصف جاي من الـ FFI (Map فيه code/names/id).
String siteRowLabel(Object? row) {
  if (row is! Map) return '?';
  final code = "${row['code'] ?? ''}".trim();
  final head = code.isNotEmpty ? code : "#${row['id'] ?? '?'}";
  final names = "${row['names'] ?? ''}".trim();
  return names.isEmpty ? head : '$head — $names';
}

class SiteMatchResult {
  final List<SiteRow> matched;
  final List<String> missing;
  final List<String> ambiguous;
  const SiteMatchResult(this.matched, this.missing, this.ambiguous);
}

/// منطق المطابقة (بدون شبكة): كل كود لازم يقابله صف واحد بالظبط.
/// صفر = مش موجود، أكتر من واحد = مكرر (بنرفض نحذفه).
SiteMatchResult matchSiteRowsByCode(List<SiteRow> rows, List<String> codes) {
  final matched = <SiteRow>[];
  final missing = <String>[];
  final ambiguous = <String>[];
  final seen = <String>{};
  for (final raw in codes) {
    final c = raw.trim();
    if (c.isEmpty || !seen.add(c.toUpperCase())) continue;
    final hits = <String, SiteRow>{};
    for (final r in rows) {
      if (r.code.trim().toUpperCase() == c.toUpperCase()) hits[r.id] = r;
    }
    if (hits.isEmpty) {
      missing.add(c);
    } else if (hits.length > 1) {
      ambiguous.add(c);
    } else {
      matched.add(hits.values.first);
    }
  }
  return SiteMatchResult(matched, missing, ambiguous);
}
