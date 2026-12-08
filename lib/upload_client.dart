// عميل API لموقع أمة واحدة — غلاف رفيع على عميل Rust المشترك (donor_core::site).
// الشبكة كلها هناك: دخول -> قراءة صفحة الإنشاء (توكن + خيارات) -> رفع/حذف.
// تحميل ملف الطباعة مش هنا (بيفتح في WebView من شاشة الطباعة).
import 'dart:async';
import 'dart:convert';

import 'package:http/http.dart' as http;

import 'engine/engine.dart';
import 'engine/rust/rust_core.dart';

const String kUploadSite = "https://app.ommah-waheda.org";
// بيانات الدخول بتتدخل من شاشة تسجيل الدخول وتتخزن مشفرة على الجهاز (CredsStore).

const Map<String, String> kUploadCategoryMap = {
  "مؤسسة أمة_واحدة": "ذبائح امه واحده",
};

const Map<String, String> kPurposeNameToId = {
  "أضحية": "1", "udhiyah": "1", "1": "1",
  "صدقة": "2", "sadaqah": "2", "2": "2",
  "عقيقة": "3", "aqiqah": "3", "3": "3",
  "نذر": "4", "nazr": "4", "4": "4",
};

// أكواد قايمة "النوع" في فورم الموقع — نفس خرايط السكريبت القديم بالحرف:
// خروف 1، جدي 2، ماعز 2، بقرة 3، جمل 4. (الخرايط اللي بترجع من صفحة
// /sacrifices/create بتغلب دي لو موجودة.)
const Map<String, String> kAnimalNameToId = {
  "خروف": "1", "جدي": "2", "ماعز": "2", "بقرة": "3", "عجل": "3", "جمل": "4",
};

/// كود نوع الحيوان في الموقع من اسمه (الافتراضي خروف).
String animalTypeId(String name, [Map<String, String>? dynamicIds]) {
  final a = name.trim();
  if (dynamicIds != null && dynamicIds.containsKey(a)) return dynamicIds[a]!;
  return kAnimalNameToId[a] ?? "1";
}

/// نتيجة محاولة الدخول — عشان الشاشة توضح سبب الفشل بالظبط.
enum LoginResult { success, wrongCredentials, networkError, serverError }

class OmmahApiClient {
  OmmahApiClient(
      {void Function(String msg)? log,
      this.sourceJsonPath,
      http.Client? httpClient,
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
  Map<String, String> animalIds = Map.of(kAnimalNameToId);
  Map<String, String> purposeIds = Map.of(kPurposeNameToId);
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

  Future<(List<SiteRow>, List<SiteRow>)> deleteSiteRows(List<SiteRow> rows) async {
    final done = <SiteRow>[];
    final failed = <SiteRow>[];
    if (rows.isEmpty) return (done, failed);
    try {
      final res = await _call('delete', jsonEncode([for (final r in rows) r.code]));
      final deleted = <String>{
        for (final c in (res['codes'] as List? ?? const [])) "$c".trim().toUpperCase()
      };
      for (final r in rows) {
        if (deleted.contains(r.code.trim().toUpperCase())) {
          done.add(r);
          log("🗑 تم حذف ${r.code} (رقم ${r.id})");
        } else {
          failed.add(r);
          log("⚠️ ما اتحذفتش ${r.code}");
        }
      }
    } catch (e) {
      failed.addAll(rows);
      log("❌ خطأ في الحذف: $e");
    }
    return (done, failed);
  }

  /// حذف كل الذبائح اللي على الموقع (زي زر «حذف الكل» في السكريبت القديم).
  Future<int> deleteAllSacrifices(bool Function() stopFlag) async {
    deletedCodes.clear();
    if (!loggedIn && await login() != LoginResult.success) return 0;
    final handle = await _session();
    // «إيقاف» بيوصل لـRust من هنا، والطلب نفسه شغال في isolate تاني.
    Timer? poller;
    poller = Timer.periodic(const Duration(milliseconds: 200), (_) {
      if (stopFlag()) RustSite.cancelNow(handle);
    });
    try {
      final res = await RustSite.run(handle, 'delete', jsonEncode(const <String>[]));
      if (res['ok'] != true) {
        log("❌ ${res['error']}");
        return 0;
      }
      for (final c in (res['codes'] as List? ?? const [])) {
        final t = "$c".trim();
        if (t.isNotEmpty) deletedCodes.add(t);
      }
      final n = (res['deleted'] as num?)?.toInt() ?? 0;
      log(n == 0 ? "✅ لا توجد ذبائح متبقية للحذف." : "🗑 تم حذف $n ذبيحة.");
      return n;
    } catch (e) {
      log("❌ خطأ في حذف الكل: $e");
      return 0;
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
