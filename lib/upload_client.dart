// عميل API لموقع أمة واحدة — منقول من OmmahAPIClient في donor_patched8.
// نفس التسلسل: دخول -> قراءة صفحة الإنشاء (توكن + خيارات) -> رفع/حذف/تحميل.
import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:http/http.dart' as http;

import 'engine/engine.dart';
import 'engine/rust/rust_core.dart';
import 'pdf_builder.dart';
import 'pdf_font_assets.dart';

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

class _Res {
  final int statusCode;
  final String body;
  final List<int> bodyBytes;
  final Map<String, String> headers;
  final String finalUrl;
  _Res(this.statusCode, this.body, this.bodyBytes, this.headers, this.finalUrl);
}

String _htmlUnescape(String s) => s
    .replaceAll("&quot;", '"')
    .replaceAll("&#039;", "'")
    .replaceAll("&#x27;", "'")
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&amp;", "&");

/// صفحة Inertia (data-page) من HTML الصفحة.
Map<String, dynamic> _extractInertiaPage(String html) {
  final m = RegExp(r'id="app"[^>]*data-page="([^"]*)"').firstMatch(html);
  if (m != null) {
    try {
      final decoded = jsonDecode(_htmlUnescape(m.group(1)!));
      if (decoded is Map<String, dynamic>) return decoded;
    } catch (_) {}
  }
  return <String, dynamic>{};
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

  // ---------- تحميل ملف الطباعة ----------
  // ده مش جزء من عميل الـAPI المشترك (سطح المكتب بينزّله من المتصفح). هنا
  // بنجيب صفحة المعاينة بكوكيز الجلسة اللي فتحها الكور، ونرسم PDF محليًا.
  Future<String?> downloadPrintFile(String saveDir,
      {Future<ByteData> Function(String name)? fontLoader}) async {
    if (!loggedIn && await login() != LoginResult.success) return null;
    await _refreshCookies();
    try {
      final client = http.Client();
      String html;
      try {
        final req = http.Request("GET", Uri.parse("$kUploadSite/sacrifices/preview"));
        req.headers.addAll({
          "User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
              "AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
          "Accept": "application/json, text/html, application/pdf, */*",
          "Accept-Language": "ar,en;q=0.9",
        });
        if (_cookies.isNotEmpty) {
          req.headers["Cookie"] =
              _cookies.entries.map((e) => "${e.key}=${e.value}").join("; ");
        }
        final streamed = await client.send(req).timeout(const Duration(seconds: 25));
        final bytes = await streamed.stream.toBytes();
        if (streamed.statusCode != 200) {
          log("⚠️ تعذر تحميل المعاينة (الحالة: ${streamed.statusCode}).");
          return null;
        }
        html = utf8.decode(bytes, allowMalformed: true);
      } finally {
        client.close();
      }
      final props = _extractInertiaPage(html)["props"];
      final sac = props is Map ? props["sacrifices"] : null;
      final rows = sac is Map && sac["data"] is List
          ? sac["data"] as List
          : (sac is List ? sac : const []);
      if (rows.isEmpty) {
        log("⚠️ المعاينة رجعت بدون بيانات.");
        return null;
      }
      final records = [
        for (final row in rows)
          if (row is Map) _siteRowToRecord(Map<String, dynamic>.from(row))
      ];
      // الطباعة من كريت راست زي سطح المكتب؛ لو مش متاح نرجع لباني دارت.
      Uint8List? bytes = await renderWithRust(records);
      if (bytes == null) {
        fontLoader ??= (name) async =>
            ByteData.view(File(pdfAssetPath(name)).readAsBytesSync().buffer);
        final builder = await DonorPdfBuilder.create(fontLoader);
        for (final record in records) {
          builder.addRecord(record);
        }
        bytes = await builder.save();
      }
      final now = DateTime.now();
      String two(int v) => v.toString().padLeft(2, "0");
      final name = "ذبائح_${now.year}-${two(now.month)}-${two(now.day)}"
          "_${two(now.hour)}-${two(now.minute)}-${two(now.second)}.pdf";
      final outPath = "$saveDir/$name";
      File(outPath).writeAsBytesSync(bytes, flush: true);
      log("✅ تم تحميل ملف الطباعة PDF (${rows.length} ذبيحة): $outPath");
      return outPath;
    } catch (e) {
      log("❌ تعذر تحميل ملف الطباعة: $e");
      return null;
    }
  }

  // تحويل صف المعاينة من الموقع لشكل سجل التطبيق اللي DonorPdfBuilder بيفهمه.
  // on_behalf بييجي جاهز من السيرفر، فبنمرر سطر العنوان كاملًا في override_title.
  static const Map<int, String> _siteAnimals = {
    1: "خروف",
    2: "ماعز",
    3: "بقرة",
    4: "جمل",
  };

  Map<String, dynamic> _siteRowToRecord(Map<String, dynamic> row) {
    int asInt(Object? v, [int d = 0]) => v is int ? v : int.tryParse("$v") ?? d;
    final type = asInt(row["type"], 1);
    final countRaw = asInt(row["count"], 1);
    final count = countRaw <= 0 ? 1 : countRaw;
    final animal = _siteAnimals[type] ?? "خروف";
    final onBehalf = (row["on_behalf"] ?? "").toString().trim();
    final title = "${animalText(animal, count)}${onBehalf.isEmpty ? "" : " $onBehalf"}";
    final donors = <Map<String, dynamic>>[];
    for (final d in (row["donors"] is List ? row["donors"] as List : const [])) {
      if (d is! Map) continue;
      final g = asInt(d["gender"]);
      donors.add({
        "name": (d["name"] ?? "").toString(),
        "title1": "",
        "title2": (d["discrimination"] ?? "").toString(),
        "gender": g == 1 ? "ذكر" : (g == 2 ? "أنثى" : ""),
        "sook": d["quota"] == null ? "" : "${d["quota"]}",
      });
    }
    final cat = row["populated_category"];
    final isMain = cat is Map && (cat["is_main"] == true || cat["is_main"] == 1);
    final coop = isMain ? "" : (row["coop"] ?? "").toString().trim();
    final prayer = (row["prayer"] ?? "").toString().trim();
    final land = asInt(row["layout"], 2) == 1;
    return {
      "animal": animal,
      "quantity": count,
      "purpose": "",
      "override_title": title,
      "donors": donors,
      "coop": coop,
      "code": (row["code"] ?? "").toString(),
      "category": (row["category_name"] ?? row["category"] ?? "").toString(),
      "body_text": prayer,
      land ? "force_landscape" : "force_portrait": true,
    };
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
