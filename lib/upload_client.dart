// عميل API لموقع أمة واحدة — منقول من OmmahAPIClient في donor_patched8.
// نفس التسلسل: دخول -> قراءة صفحة الإنشاء (توكن + خيارات) -> رفع/حذف/تحميل.
import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:http/http.dart' as http;

import 'engine/engine.dart';
import 'pdf_builder.dart';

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

<<<<<<< HEAD
// أكواد قايمة "النوع" في فورم الموقع (اتقرت من /sacrifices/create):
// 1 خروف، 2 بقرة، 3 ماعز. (كانت ماعز=2 وبقرة=3 بالغلط فالماعز كان بيتسجّل بقرة.)
const Map<String, String> kAnimalNameToId = {
  "خروف": "1", "بقرة": "2", "عجل": "2", "ماعز": "3", "جدي": "3",
};

/// كود نوع الحيوان في الموقع من اسمه (الافتراضي خروف).
String animalTypeId(String name, [Map<String, String>? dynamicIds]) {
  final a = name.trim();
  if (dynamicIds != null && dynamicIds.containsKey(a)) return dynamicIds[a]!;
  return kAnimalNameToId[a] ?? "1";
}

=======
const Map<String, String> kAnimalNameToId = {
  "خروف": "1", "جدي": "2", "ماعز": "2", "بقرة": "3", "جمل": "4",
};

>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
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

/// نتيجة محاولة الدخول — عشان الشاشة توضح سبب الفشل بالظبط.
enum LoginResult { success, wrongCredentials, networkError, serverError }

class OmmahApiClient {
  OmmahApiClient(
      {void Function(String msg)? log,
      this.sourceJsonPath,
<<<<<<< HEAD
      http.Client? httpClient,
      required String username,
      required String password})
      : log = log ?? ((_) {}),
        _client = httpClient ?? http.Client(),
=======
      required String username,
      required String password})
      : log = log ?? ((_) {}),
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
        _username = username,
        _password = password;

  final void Function(String msg) log;
  final String? sourceJsonPath;
  final String _username;
  final String _password;

<<<<<<< HEAD
  final http.Client _client;
=======
  final http.Client _client = http.Client();
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  final Map<String, String> _cookies = {};
  final Map<String, String> _headers = {
    "User-Agent":
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
            "(KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
    "Accept": "application/json, text/html, application/pdf, */*",
    "Accept-Language": "ar,en;q=0.9",
  };

  bool loggedIn = false;
  Map<String, String> categoryIds = {};
  Map<String, String> animalIds = Map.of(kAnimalNameToId);
  Map<String, String> purposeIds = Map.of(kPurposeNameToId);
  String defaultCode = "";
  String createActionUrl = "$kUploadSite/sacrifices";

  // ---------- كوكيز وطلبات ----------
  String _cookieHeader() =>
      _cookies.entries.map((e) => "${e.key}=${e.value}").join("; ");

  void _storeCookies(http.BaseResponse res) {
    final setCookies = res.headers["set-cookie"];
    if (setCookies == null) return;
    for (final part in setCookies.split(RegExp(r",(?=[^;,]+=)"))) {
      final first = part.split(";").first.trim();
      final eq = first.indexOf("=");
      if (eq > 0) _cookies[first.substring(0, eq).trim()] = first.substring(eq + 1).trim();
    }
  }

  Future<_Res> _send(String method, String url,
      {Map<String, String>? headers, Object? body, bool jsonBody = false, int timeoutSec = 20}) async {
    var current = url;
    var m = method;
    Object? b = body;
    for (var hop = 0; hop < 10; hop++) {
      final req = http.Request(m, Uri.parse(current));
      req.followRedirects = false;
      req.headers.addAll(_headers);
      final cookie = _cookieHeader();
      if (cookie.isNotEmpty) req.headers["Cookie"] = cookie;
      if (headers != null) req.headers.addAll(headers);
      if (b != null) {
        if (jsonBody) {
          req.headers["Content-Type"] = "application/json";
          req.body = jsonEncode(b);
        } else if (b is Map<String, String>) {
          req.bodyFields = b;
        }
      }
      final streamed = await _client.send(req).timeout(Duration(seconds: timeoutSec));
      _storeCookies(streamed);
      final bodyBytes = await streamed.stream.toBytes();
      final res = _Res(streamed.statusCode, utf8.decode(bodyBytes, allowMalformed: true),
          bodyBytes, streamed.headers, current);
      // dart:io بيرجع isRedirect=false للـ POST لو الرد 302 (بيشوف 303 بس)،
      // فبنشيك على كود الحالة نفسه زي requests في بايثون.
      final isRedirect = const {301, 302, 303, 307, 308}.contains(streamed.statusCode);
      if (isRedirect) {
        final loc = streamed.headers["location"];
        if (loc == null || loc.isEmpty) return res;
        current = Uri.parse(current).resolve(loc).toString();
        if (streamed.statusCode == 301 ||
            streamed.statusCode == 302 ||
            streamed.statusCode == 303) {
          if (m != "GET" && m != "HEAD") {
            m = "GET";
            b = null;
          }
        }
        continue;
      }
      return res;
    }
    throw Exception("too many redirects");
  }

  // ---------- توكن ----------
  String _syncXsrfHeader() {
    final xsrf = _cookies["XSRF-TOKEN"];
    if (xsrf != null && xsrf.isNotEmpty) {
      final tok = Uri.decodeComponent(xsrf).trim();
      _headers["X-XSRF-TOKEN"] = tok;
      return tok;
    }
    return "";
  }

  Map<String, dynamic> _extractInertiaPage(String html) {
    try {
      final m = RegExp(r'id="app"[^>]*data-page="([^"]*)"').firstMatch(html);
      if (m != null) {
        final decoded = jsonDecode(_htmlUnescape(m.group(1)!));
        if (decoded is Map<String, dynamic>) return decoded;
      }
    } catch (_) {}
    return {};
  }

  String _extractToken(String html) {
    final cookieTok = _syncXsrfHeader();
    final page = _extractInertiaPage(html);
    final props = page["props"];
    if (props is Map && props["csrf_token"] != null) {
      final tok = props["csrf_token"].toString().trim();
      if (tok.isNotEmpty) {
        _headers["X-CSRF-TOKEN"] = tok;
        return tok;
      }
    }
    final input = RegExp(r'<input[^>]+name="_token"[^>]+value="([^"]*)"').firstMatch(html) ??
        RegExp(r'<input[^>]+value="([^"]*)"[^>]+name="_token"').firstMatch(html);
    if (input != null && input.group(1)!.trim().isNotEmpty) {
      final tok = input.group(1)!.trim();
      _headers["X-CSRF-TOKEN"] = tok;
      return tok;
    }
    final meta = RegExp(r'<meta[^>]+name="csrf-token"[^>]+content="([^"]*)"').firstMatch(html);
    if (meta != null && meta.group(1)!.trim().isNotEmpty) {
      final tok = meta.group(1)!.trim();
      _headers["X-CSRF-TOKEN"] = tok;
      return tok;
    }
    if (cookieTok.isNotEmpty) {
      _headers["X-CSRF-TOKEN"] = cookieTok;
      return cookieTok;
    }
    return "";
  }

  Map<String, String> _postHeaders(String token, {String? referer}) {
    final xsrfTok = _syncXsrfHeader();
    final headers = <String, String>{
      "Referer": referer ?? "$kUploadSite/sacrifices/create",
      "Origin": kUploadSite,
      "Accept": "application/json, text/html, */*",
      "X-Requested-With": "XMLHttpRequest",
    };
    final csrf = token.isNotEmpty ? token : (_headers["X-CSRF-TOKEN"] ?? "");
    if (csrf.isNotEmpty) headers["X-CSRF-TOKEN"] = csrf;
    if (xsrfTok.isNotEmpty) headers["X-XSRF-TOKEN"] = xsrfTok;
    return headers;
  }

  // ---------- دخول ----------
  Future<LoginResult> login() async {
    log("جاري الاتصال بصفحة الدخول...");
    try {
      final r = await _send("GET", "$kUploadSite/login", timeoutSec: 15);
      _extractToken(r.body);
      for (final fieldName in ["email", "username", "login"]) {
        var tokenRejected = false;
        var advanceToNextField = false;
        for (var retry = 0; retry < 2 && !advanceToNextField; retry++) {
          final xsrfTok = _syncXsrfHeader();
          final headers = <String, String>{
            "Accept": "application/json, text/html, */*",
            "Referer": "$kUploadSite/login",
            "Origin": kUploadSite,
          };
          if (xsrfTok.isNotEmpty) headers["X-XSRF-TOKEN"] = xsrfTok;
          final postRes = await _send("POST", "$kUploadSite/login",
              headers: headers,
              body: <String, dynamic>{
                fieldName: _username,
                "password": _password,
                "remember": true,
              },
              jsonBody: true,
              timeoutSec: 15);
          _extractToken(postRes.body);
          if (postRes.statusCode == 419) {
            tokenRejected = true;
            final r2 = await _send("GET", "$kUploadSite/login", timeoutSec: 15);
            _extractToken(r2.body);
            continue;
          }
          tokenRejected = false;
          final low = postRes.body.toLowerCase();
          final wrongCreds = postRes.body.contains("غير صحيحة") ||
              low.contains("these credentials") ||
              low.contains("invalid credentials");
          if (postRes.statusCode == 422) {
            if (wrongCreds) {
              log("❌ اسم المستخدم أو كلمة المرور غير صحيحة.");
              return LoginResult.wrongCredentials;
            }
            // خطأ تحقق تاني (زي خانة مش موجودة) -> نجرب اسم الخانة اللي بعده
            advanceToNextField = true;
            continue;
          }
          if (postRes.statusCode == 200 || postRes.statusCode == 204) {
            if (!postRes.finalUrl.contains("/login")) {
              loggedIn = true;
              log("✅ تم تسجيل الدخول بنجاح ($fieldName).");
              return LoginResult.success;
            }
            // رجعنا لصفحة الدخول تاني = رفض
            if (wrongCreds) {
              log("❌ اسم المستخدم أو كلمة المرور غير صحيحة.");
              return LoginResult.wrongCredentials;
            }
            advanceToNextField = true;
            continue;
          }
          log("⚠️ الموقع رد بحالة غير متوقعة (${postRes.statusCode}) أثناء الدخول.");
          return LoginResult.serverError;
        }
        if (tokenRejected) {
          log("⚠️ الموقع رفض رمز الأمان أكتر من مرة (419).");
          return LoginResult.serverError;
        }
      }
      log("❌ اسم المستخدم أو كلمة المرور غير صحيحة.");
      return LoginResult.wrongCredentials;
    } catch (e) {
      log("❌ خطأ في الشبكة أثناء تسجيل الدخول: $e");
      return LoginResult.networkError;
    }
  }

  // ---------- خيارات النموذج ----------
  void _mapOptionsFromProps(Map<String, dynamic> props) {
    final categories = props["categories"];
    if (categories is List) {
      for (final item in categories) {
        if (item is Map && item["name"] != null && item["id"] != null) {
          categoryIds[item["name"].toString().trim()] = item["id"].toString().trim();
        }
      }
    } else if (categories is Map) {
      categories.forEach((k, v) {
        if (v is Map && v["name"] != null) {
          categoryIds[v["name"].toString().trim()] = (v["id"] ?? k).toString().trim();
        }
      });
    }
    final purposeOpts = props["purposeOptions"];
    if (purposeOpts is Map) {
      purposeOpts.forEach((k, v) {
        final kid = k.toString().trim();
        final vstr = v.toString().trim();
        if (kid.isNotEmpty) {
          purposeIds[kid] = kid;
          if (vstr.isNotEmpty) purposeIds[vstr] = kid;
        }
      });
    }
    final sacrifice = props["sacrifice"];
    if (sacrifice is Map && sacrifice["code"] != null) {
      defaultCode = sacrifice["code"].toString().trim();
    }
    props.forEach((key, val) {
      final kl = key.toLowerCase();
      if ((kl.contains("type") || kl.contains("animal") || kl.contains("نوع") || kl.contains("حيوان")) &&
          (val is List || val is Map)) {
        final items = val is List ? val : val.values.toList();
        for (final item in items) {
          if (item is Map && item["name"] != null && item["id"] != null) {
            animalIds[item["name"].toString().trim()] = item["id"].toString().trim();
          }
        }
      }
    });
  }

  String _resolveCategoryId(String catName) {
    if (categoryIds.containsKey(catName)) return categoryIds[catName]!;
    for (final e in categoryIds.entries) {
      if (catName.isNotEmpty && (e.key.contains(catName) || catName.contains(e.key))) {
        return e.value;
      }
    }
    return "11"; // ذبائح امه واحده
  }

  String _resolvePurposeId(String purposeName) {
    final p = purposeName.trim();
    if (purposeIds.containsKey(p)) return purposeIds[p]!;
    if (kPurposeNameToId.containsKey(p)) return kPurposeNameToId[p]!;
    return "1";
  }

  String _resolveTypeId(String animalName) {
<<<<<<< HEAD
    return animalTypeId(animalName, animalIds);
=======
    final a = animalName.trim();
    if (animalIds.containsKey(a)) return animalIds[a]!;
    if (kAnimalNameToId.containsKey(a)) return kAnimalNameToId[a]!;
    return "1";
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  }

  Future<String> _loadFormMetadata() async {
    var res = await _send("GET", "$kUploadSite/sacrifices/create", timeoutSec: 15);
    if (res.statusCode == 419 || res.finalUrl.contains("/login")) {
      loggedIn = false;
      if (await login() == LoginResult.success) {
        res = await _send("GET", "$kUploadSite/sacrifices/create", timeoutSec: 15);
      }
    }
    final token = _extractToken(res.body);
    final page = _extractInertiaPage(res.body);
    final props = page["props"];
    if (props is Map<String, dynamic>) _mapOptionsFromProps(props);
    final form = RegExp(r'<form[^>]+action="([^"]*)"', caseSensitive: false).firstMatch(res.body);
    if (form != null && form.group(1)!.trim().isNotEmpty) {
      createActionUrl =
          Uri.parse(kUploadSite).resolve(form.group(1)!.trim()).toString();
    } else {
      createActionUrl = "$kUploadSite/sacrifices";
    }
    return token;
  }

  // ---------- رفع سجل ----------
<<<<<<< HEAD
  Future<(bool, String)> _uploadOnce(Map<String, dynamic> record, int index,
=======
  Future<(bool, String)> uploadRecord(Map<String, dynamic> record, int index,
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
      {bool forceDuplicate = true}) async {
    if (!loggedIn && await login() != LoginResult.success) return (false, "login_failed");
    for (var attempt = 0; attempt < 2; attempt++) {
      try {
        final token = await _loadFormMetadata();
        final catName = kUploadCategoryMap[str_(record["category"])] ?? str_(record["category"]);
        final catId = _resolveCategoryId(catName);
        final typeId = _resolveTypeId(str_(record["animal"]).isEmpty ? "خروف" : str_(record["animal"]));
        final purposeId = _resolvePurposeId(str_(record["purpose"]).isEmpty ? "أضحية" : str_(record["purpose"]));
        final quantity = str_(record["quantity"]).isEmpty ? "1" : str_(record["quantity"]);
        final coop = str_(record["coop"]);
        final intention = str_(record["intention"]).trim();
        final bodyText = str_(record["body_text"]).trim();
        final donors = (record["donors"] as List?)?.cast<Map<String, dynamic>>() ?? [];

        final purposeName = str_(record["purpose"]).isEmpty ? "أضحية" : str_(record["purpose"]);
        final String baseText;
        if (purposeName == "أضحية") {
          baseText = "أضحية";
        } else if (["عقيقة", "نذر", "صدقة"].contains(purposeName)) {
          baseText = "$purposeName بالاطعام";
        } else {
          baseText = purposeName.isEmpty ? "أضحية" : purposeName;
        }
        final parts = <String>[baseText];
        if (intention.isNotEmpty) parts.add("بنية $intention");
        parts.add(donors.length > 1 ? "عن كلا من" : "عن");
        if (donors.isNotEmpty) {
          var t1 = recordTitle1(record);
          if (t1.isNotEmpty) {
            if (t1.contains("المغفور")) t1 = "$t1 بإذن الله";
            parts.add(t1);
          }
        }
        final onBehalfText = parts.join(" ");

        var uniqueCode = str_(record["code"]).trim();
        if (uniqueCode.isEmpty) uniqueCode = makeCode(record, {});

        final payload = <String, String>{
          "_token": token,
          "code": uniqueCode,
          "category": catId,
          "category_id": catId,
          "type": typeId,
          "type_id": typeId,
          "purpose": purposeId,
          "purpose_id": purposeId,
          "coop": coop,
          "count": quantity,
          "on_behalf": onBehalfText,
          "prayer": bodyText == "??" ? "" : bodyText,
        };
        if (forceDuplicate) {
          payload["confirm_duplicate"] = "1";
          payload["force"] = "1";
        }
        for (var i = 0; i < donors.length; i++) {
          final d = donors[i];
<<<<<<< HEAD
          // اسم الحقل في نموذج الموقع الحقيقي (DonorItem): discrimination
          payload["donors[$i][discrimination]"] = str_(d["title2"]).trim();
=======
          payload["donors[$i][distinction]"] = str_(d["title2"]).trim();
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
          payload["donors[$i][name]"] = str_(d["name"]).trim();
          payload["donors[$i][gender]"] = str_(d["gender"]) == "أنثى" ? "2" : "1";
          if (str_(d["sook"]).isNotEmpty) {
            payload["donors[$i][sook]"] = str_(d["sook"]).trim();
          }
        }

        final headers = _postHeaders(token, referer: "$kUploadSite/sacrifices/create");
        final res = await _send("POST", createActionUrl,
            headers: headers, body: payload, timeoutSec: 20);

        if (res.statusCode == 419) {
          log("⚠️ 419 في السجل $index (محاولة ${attempt + 1}/2) - تجديد الجلسة...");
          loggedIn = false;
          await login();
          continue;
        }
        if (res.statusCode == 422) {
          final errMsg = res.body.substring(0, res.body.length > 350 ? 350 : res.body.length).replaceAll("\n", " ");
          log("⚠️ خطأ تحقق (422) في السجل $index: $errMsg");
<<<<<<< HEAD
          if (_isCodeExistsBody(res.body)) return (false, "code_exists");
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
          return (false, "http_422");
        }
        if (res.statusCode == 200 || res.statusCode == 201 || res.statusCode == 302) {
          if (res.body.contains("مكرر") && !forceDuplicate) {
            return (false, "duplicate_warning");
          }
          record["code"] = uniqueCode;
          log("✅ تم رفع السجل رقم $index بنجاح (الكود: $uniqueCode).");
          return (true, "ok");
        }
        log("⚠️ السيرفر أعاد حالة (${res.statusCode}) في السجل $index");
        return (false, "http_${res.statusCode}");
      } catch (e) {
        log("❌ خطأ أثناء رفع السجل $index: $e");
<<<<<<< HEAD
        return (false, "net_error: $e");
=======
        return (false, e.toString());
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
      }
    }
    return (false, "http_419");
  }

<<<<<<< HEAD
  // ---------- تصادم الكود / أخطاء الاتصال ----------
  /// نص رد الخطأ (بيفك JSON لو الحروف العربية جاية escaped).
  static String _flattenBody(String body) {
    try {
      final d = jsonDecode(body);
      final out = <String>[];
      void walk(Object? v) {
        if (v is String) {
          out.add(v);
        } else if (v is Map) {
          v.values.forEach(walk);
        } else if (v is List) {
          v.forEach(walk);
        }
      }
      walk(d);
      if (out.isNotEmpty) return out.join(" ");
    } catch (_) {}
    return body;
  }

  /// 422 بسبب إن الكود موجود مسبقًا؟
  static bool _isCodeExistsBody(String body) {
    final t = _flattenBody(body);
    final n = t.replaceAll(RegExp(r"[\u064B-\u065F]"), "");
    return (n.contains("موجود") && n.contains("مسبق")) ||
        n.toLowerCase().contains("already been taken") ||
        n.toLowerCase().contains("already exists");
  }

  static String _nm(String x) => x
      .replaceAll(RegExp(r"[\u064B-\u065F\u0670\u0640]"), "")
      .replaceAll(RegExp(r"[أإآ]"), "ا")
      .replaceAll("ى", "ي")
      .replaceAll("ة", "ه")
      .replaceAll(RegExp(r"\s+"), " ")
      .trim()
      .toLowerCase();

  /// مقارنة المتبرعين: same لو كل أسماء السجل موجودة في الصف، different لو ولا واحد،
  /// ambiguous غير كده.
  static String compareDonors(Map<String, dynamic> record, SiteRow row) {
    final donors = (record["donors"] as List?)?.cast<Map<String, dynamic>>() ?? [];
    final names = [
      for (final d in donors)
        if (_nm(str_(d["name"])).isNotEmpty) _nm(str_(d["name"]))
    ];
    if (names.isEmpty || row.names.trim().isEmpty) return "ambiguous";
    final rowN = _nm(row.names);
    final hits = names.where((n) => rowN.contains(n)).length;
    if (hits == names.length) return "same";
    if (hits == 0) return "different";
    return "ambiguous";
  }

  /// بحث للقراءة بس عن الكود. نتيجته: same / different / ambiguous / none / unavailable.
  Future<String> _reconcileCode(Map<String, dynamic> record, String code) async {
    try {
      final rows = await _searchRowsByCode(code);
      final exact = [
        for (final r in rows)
          if (r.code.trim().toUpperCase() == code.trim().toUpperCase()) r
      ];
      if (exact.isEmpty) return rows.isEmpty ? "none" : "ambiguous";
      if (exact.length > 1) return "ambiguous";
      return compareDonors(record, exact.first);
    } catch (e) {
      log("⚠️ تعذر البحث عن الكود $code على الموقع: $e");
      return "unavailable";
    }
  }

  /// رفع سجل مع التعامل مع تصادم الكود وانقطاع الاتصال من غير تكرار تبرع.
  Future<(bool, String)> uploadRecord(Map<String, dynamic> record, int index,
      {bool forceDuplicate = true}) async {
    var bumps = 0;
    while (true) {
      var code = str_(record["code"]).trim();
      var netTries = 0;
      var collided = false;
      while (true) {
        final r = await _uploadOnce(record, index, forceDuplicate: forceDuplicate);
        if (r.$1) {
          final c = str_(record["code"]).trim();
          commitCodeSerial(record, c);
          return r;
        }
        code = str_(record["code"]).trim();
        if (code.isEmpty) return r;
        String verdict;
        if (r.$2 == "code_exists") {
          verdict = await _reconcileCode(record, code);
          if (verdict == "none") verdict = "ambiguous"; // الموقع قال موجود بس مش لاقيينه
        } else if (r.$2.startsWith("net_error")) {
          if (netTries >= 2) return r;
          verdict = await _reconcileCode(record, code);
          if (verdict == "none") {
            netTries++;
            log("🔁 انقطاع اتصال، مفيش سجل بالكود على الموقع. إعادة المحاولة $netTries/2.");
            continue;
          }
        } else {
          return r;
        }
        if (verdict == "same") {
          commitCodeSerial(record, code);
          log("ℹ️ السجل $index موجود على الموقع بنفس الكود ($code)، اتعلّم مرفوع.");
          return (true, "already_uploaded");
        }
        if (verdict == "different") {
          collided = true;
          break;
        }
        // ambiguous / unavailable: يتسيب للمراجعة من غير زيادة رقم
        log("⚠️ السجل $index: الكود $code محتاج مراجعة (نتيجة: $verdict).");
        return (false, "code_review");
      }
      if (!collided || bumps >= 3) return (false, "code_collision");
      bumps++;
      final old = str_(record["code"]).trim();
      commitCodeSerial(record, old); // الرقم ده مستخدم على الموقع فعلًا
      // كود جديد أكبر من الكود المتصادم (مش بنرجع لأرقام أقل)
      final om = RegExp(r"^(.*)-(\d+)$").firstMatch(old);
      final oldN = int.tryParse(om?.group(2) ?? "") ?? 0;
      final oldPre = om?.group(1) ?? old;
      final newCode = makeCode(record, {
        old,
        for (var k = 1; k <= oldN; k++) codeWithSerial(oldPre, k),
      });
      log("🔢 الكود $old مستخدم لسجل تاني على الموقع. كود جديد: $newCode");
      record["code"] = newCode;
      updateRecordCode(old, newCode);
    }
  }

=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
  // ---------- حذف كل الذبائح ----------
  List<String> _extractSacrificeIds(String html, Map<String, dynamic> props) {
    final ids = <String>[];
    final sacrifices = props["sacrifices"];
    List rows = [];
    if (sacrifices is List) {
      rows = sacrifices;
    } else if (sacrifices is Map && sacrifices["data"] is List) {
      rows = sacrifices["data"];
    }
    for (final r in rows) {
      if (r is Map && r["id"] != null) {
        final sid = r["id"].toString().trim();
        if (sid.isNotEmpty && !ids.contains(sid)) ids.add(sid);
      }
    }
    if (ids.isEmpty) {
      for (final m in RegExp(r'/sacrifices/(\d+)').allMatches(html)) {
        final sid = m.group(1)!;
        if (!ids.contains(sid)) ids.add(sid);
      }
    }
    return ids;
  }

<<<<<<< HEAD
  // ---------- حذف محدد بالكود ----------
  /// بيدوّر على الذبائح بالكود (كل الأيام) ويرجّع الصفوف الخام {id, code, names}.
  Future<List<SiteRow>> _searchRowsByCode(String code) async {
    final url = "$kUploadSite/sacrifices?date_from=2000-01-01&date_to=2099-12-31"
        "&search=${Uri.encodeQueryComponent(code)}";
    final res = await _send("GET", url, timeoutSec: 20);
    final page = _extractInertiaPage(res.body);
    final props = page["props"] is Map<String, dynamic>
        ? page["props"] as Map<String, dynamic>
        : <String, dynamic>{};
    final sac = props["sacrifices"];
    final rows = sac is Map && sac["data"] is List
        ? sac["data"] as List
        : (sac is List ? sac : const []);
    return [
      for (final r in rows)
        if (r is Map && r["id"] != null)
          SiteRow(r["id"].toString(), str_(r["code"]).trim(),
              str_(r["donors_names"]).trim())
    ];
  }

  /// بيلاقي صف الموقع لكل كود. يرجّع (متطابق، مش موجود، مكرر).
  Future<SiteMatchResult> findSiteRowsByCodes(List<String> codes) async {
    if (!loggedIn && await login() != LoginResult.success) {
      throw Exception("login_failed");
    }
    final all = <SiteRow>[];
    for (final c in codes) {
      if (c.trim().isEmpty) continue;
      all.addAll(await _searchRowsByCode(c.trim()));
    }
    return matchSiteRowsByCode(all, codes);
  }

  /// بيحذف الصفوف المحددة بس. يرجّع (اتحذف، فشل).
  Future<(List<SiteRow>, List<SiteRow>)> deleteSiteRows(List<SiteRow> rows) async {
    final done = <SiteRow>[];
    final failed = <SiteRow>[];
    for (final r in rows) {
      try {
        final pageRes = await _send("GET", "$kUploadSite/sacrifices", timeoutSec: 15);
        final token = _extractToken(pageRes.body);
        final headers = _postHeaders(token, referer: "$kUploadSite/sacrifices");
        final delRes = await _send("POST", "$kUploadSite/sacrifices/${r.id}",
            headers: headers, body: {"_token": token, "_method": "DELETE"}, timeoutSec: 15);
        if ([200, 204, 302].contains(delRes.statusCode)) {
          // تأكيد إنها اختفت فعلا
          final left = (await _searchRowsByCode(r.code)).where((x) => x.id == r.id);
          if (left.isEmpty) {
            done.add(r);
            log("🗑 تم حذف ${r.code} (رقم ${r.id})");
            continue;
          }
        }
        failed.add(r);
        log("⚠️ ما اتحذفتش ${r.code} (حالة ${delRes.statusCode})");
      } catch (e) {
        failed.add(r);
        log("❌ خطأ في حذف ${r.code}: $e");
      }
    }
    return (done, failed);
  }

  /// أكواد الذبائح اللي اتحذفت فعلا في آخر "حذف الكل".
  final List<String> deletedCodes = [];

  Future<int> deleteAllSacrifices(bool Function() stopFlag) async {
    deletedCodes.clear();
=======
  Future<int> deleteAllSacrifices(bool Function() stopFlag) async {
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
    if (!loggedIn && await login() != LoginResult.success) return 0;
    var deleted = 0;
    while (!stopFlag()) {
      final res = await _send("GET", "$kUploadSite/sacrifices", timeoutSec: 15);
      final token = _extractToken(res.body);
      final page = _extractInertiaPage(res.body);
      final props = page["props"] is Map<String, dynamic> ? page["props"] as Map<String, dynamic> : <String, dynamic>{};
      final ids = _extractSacrificeIds(res.body, props);
<<<<<<< HEAD
      final idToCode = <String, String>{};
      final sacAll = props["sacrifices"];
      final rowsAll = sacAll is Map && sacAll["data"] is List
          ? sacAll["data"] as List
          : (sacAll is List ? sacAll : const []);
      for (final r in rowsAll) {
        if (r is Map && r["id"] != null) {
          idToCode[r["id"].toString()] = str_(r["code"]).trim();
        }
      }
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
      if (ids.isEmpty) {
        log("✅ لا توجد ذبائح متبقية للحذف.");
        break;
      }
      final before = deleted;
      for (final sid in ids) {
        if (stopFlag()) break;
        final headers = _postHeaders(token, referer: "$kUploadSite/sacrifices");
        final delRes = await _send("POST", "$kUploadSite/sacrifices/$sid",
            headers: headers, body: {"_token": token, "_method": "DELETE"}, timeoutSec: 15);
        if ([200, 204, 302].contains(delRes.statusCode)) {
          deleted++;
<<<<<<< HEAD
          final dc = idToCode[sid] ?? "";
          if (dc.isNotEmpty) deletedCodes.add(dc);
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
          log("🗑 تم حذف الذبيحة رقم $sid (الإجمالي: $deleted)");
        }
      }
      if (deleted == before && !stopFlag()) {
        log("⚠️ السيرفر لم يقبل حذف أي ذبيحة في هذه الجولة، تم الإيقاف.");
        break;
      }
    }
    return deleted;
  }

  // ---------- تحميل ملف الطباعة ----------
  // بيبني PDF حقيقي من بيانات المعاينة (نفس شكل نافذة طباعة الموقع) بدل حفظ
  // صفحة الـ HTML الخام اللي كانت بتتنزل وتفتح فاضية.
  Future<String?> downloadPrintFile(String saveDir,
      {Future<ByteData> Function(String name)? fontLoader}) async {
    if (!loggedIn && await login() != LoginResult.success) return null;
    try {
      // المعاينة بدون ids بترجع كل الذبائح (نفس "تحديد الكل" في الموقع)،
      // وصفحة الفهرس أحيانًا بترجع فاضية للحساب — فبنجيبها على طول.
      final dlRes = await _send("GET", "$kUploadSite/sacrifices/preview", timeoutSec: 25);
      if (dlRes.statusCode != 200 || dlRes.finalUrl.contains("/login")) {
        log("⚠️ تعذر تحميل المعاينة (الحالة: ${dlRes.statusCode}).");
        return null;
      }
      final previewPage = _extractInertiaPage(dlRes.body);
      final pprops = previewPage["props"];
      final sac = pprops is Map ? pprops["sacrifices"] : null;
      final rows = sac is Map && sac["data"] is List ? sac["data"] as List : const [];
      if (rows.isEmpty) {
        log("⚠️ المعاينة رجعت بدون بيانات.");
        return null;
      }
      fontLoader ??= (name) async =>
          ByteData.view(File("assets/fonts/$name").readAsBytesSync().buffer);
      final builder = await DonorPdfBuilder.create(fontLoader);
      for (final row in rows) {
        if (row is Map) {
          builder.addRecord(_siteRowToRecord(Map<String, dynamic>.from(row)));
        }
      }
      final bytes = await builder.save();
      final now = DateTime.now();
      final name =
          "ذبائح_${now.year}-${now.month.toString().padLeft(2, "0")}-${now.day.toString().padLeft(2, "0")}_${now.hour.toString().padLeft(2, "0")}-${now.minute.toString().padLeft(2, "0")}-${now.second.toString().padLeft(2, "0")}.pdf";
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
<<<<<<< HEAD
  static const Map<int, String> _siteAnimals = {1: "خروف", 2: "بقرة", 3: "ماعز"};
=======
  static const Map<int, String> _siteAnimals = {1: "خروف", 2: "ماعز", 3: "بقرة", 4: "جمل"};
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f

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

  // ---------- أدوات فحص (تشخيص) ----------
  Future<(int, String)> debugGet(String path) async {
    final res = await _send("GET", "$kUploadSite$path", timeoutSec: 25);
    return (res.statusCode, res.body);
  }

  void debugSetCookie(String name, String value) { _cookies[name] = value; }

  Map<String, String> debugCookies() => Map<String, String>.from(_cookies);

  /// كوكيز الجلسة بعد تسجيل الدخول — بتتحقن في WebView صفحة الطباعة.
  Map<String, String> get sessionCookies => Map<String, String>.from(_cookies);

  Future<(int, String)> debugGetH(String path, Map<String, String> headers) async {
    final res = await _send("GET", "$kUploadSite$path", timeoutSec: 25, headers: headers);
    return (res.statusCode, res.body);
  }

  Future<(int, List<int>, String)> debugGetRaw(String path) async {
    final res = await _send("GET", "$kUploadSite$path", timeoutSec: 25);
    return (res.statusCode, res.bodyBytes,
        (res.headers["content-type"] ?? "").toLowerCase());
  }

  Future<Map<String, dynamic>?> debugProps(String path) async {
    final res = await _send("GET", "$kUploadSite$path", timeoutSec: 25);
    final page = _extractInertiaPage(res.body);
    final props = page["props"];
    return props is Map<String, dynamic> ? props : null;
  }

  void close() => _client.close();
}
<<<<<<< HEAD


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
=======
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
