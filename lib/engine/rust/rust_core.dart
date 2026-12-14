// ============================================================
// جسر الأندرويد لمحرك Rust المشترك (نفس `donor_core` اللي سطح المكتب بيستخدمه).
// مفيش أي منطق تحليل هنا: بنبعت النص وبنستقبل JSON، والتحليل كله في Rust.
// ============================================================
library rust_core;

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';

import 'package:ffi/ffi.dart';

typedef _ParseC = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _ParseDart = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _Parse2C = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _Parse2Dart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _FreeC = Void Function(Pointer<Utf8>);
typedef _FreeDart = void Function(Pointer<Utf8>);
typedef _VerC = Pointer<Utf8> Function();
typedef _VerDart = Pointer<Utf8> Function();

/// نتيجة تحليل نص واتساب من محرك Rust.
class RustParseResult {
  RustParseResult(this.records, this.excluded, this.ignored);
  final List<Map<String, dynamic>> records;
  final List<Map<String, dynamic>> excluded;
  final int ignored;

  factory RustParseResult.fromData(Map<String, dynamic> data) {
    if (data['error'] != null) {
      throw StateError('Rust core: ${data['error']}');
    }
    List<Map<String, dynamic>> asList(dynamic v) => ((v as List?) ?? const [])
        .map((e) => Map<String, dynamic>.from(e as Map))
        .toList();
    return RustParseResult(
      asList(data['records']),
      asList(data['excluded']),
      (data['ignored'] as num?)?.toInt() ?? 0,
    );
  }
}

class RustCore {
  RustCore._(this._parse, this._parseTxt, this._free, this._version,
      [this._parse2, this._codes, this._lists]);

  final _ParseDart _parse;
  /// نفس التحليل بس ومعاه إعدادات المستخدم (lists.json). بيبقى null لو
  /// المكتبة القديمة اللي على الجهاز لسه مش فيها الدالة دي.
  final _Parse2Dart? _parse2;
  final _ParseDart _parseTxt;
  /// التكويد المشترك (donor_codes_api) — null لو المكتبة قديمة.
  final _ParseDart? _codes;
  /// القوائم المشتركة (donor_lists_api) — null لو المكتبة قديمة.
  final _VerDart? _lists;
  final _FreeDart _free;
  final _VerDart _version;

  static RustCore? _instance;
  static String? _loadError;

  static RustCore? get instance => _instance;

  bool get hasCodesApi => _codes != null;

  /// نقطة التكويد الوحيدة: {"op": ...} -> JSON. بيرمي لو المكتبة قديمة.
  String codesApi(String requestJson) {
    final fn = _codes;
    if (fn == null) throw StateError('codes api not available');
    final req = requestJson.toNativeUtf8();
    try {
      final ptr = fn(req);
      if (ptr == Pointer<Utf8>.fromAddress(0)) return '';
      try {
        return ptr.toDartString();
      } finally {
        _free(ptr);
      }
    } finally {
      calloc.free(req);
    }
  }
  static String? get loadError => _loadError;

  bool get hasListsApi => _lists != null;

  /// القوائم المشتركة كلها JSON (نفس اللي سطح المكتب بياخده من الكور).
  /// بيرجّع null لو المكتبة اللي على الجهاز قديمة.
  String? listsApi() {
    final fn = _lists;
    if (fn == null) return null;
    final ptr = fn();
    if (ptr == Pointer<Utf8>.fromAddress(0)) return null;
    try {
      return ptr.toDartString();
    } finally {
      _free(ptr);
    }
  }

  /// بيحمّل المكتبة مرة واحدة. بيرجّع null لو مش موجودة (ساعتها التطبيق
  /// بيرجع لمحرك Dart بدل ما يقع).
  static RustCore? tryLoad() {
    if (_instance != null) return _instance;
    try {
      final lib = _open();
      _Parse2Dart? parse2;
      try {
        parse2 = lib.lookupFunction<_Parse2C, _Parse2Dart>(
            'donor_parse_whatsapp_settings');
      } catch (_) {
        parse2 = null;
      }
      _ParseDart? codes;
      try {
        codes = lib.lookupFunction<_ParseC, _ParseDart>('donor_codes_api');
      } catch (_) {
        codes = null;
      }
      _VerDart? lists;
      try {
        lists = lib.lookupFunction<_VerC, _VerDart>('donor_lists_api');
      } catch (_) {
        lists = null;
      }
      _instance = RustCore._(
        lib.lookupFunction<_ParseC, _ParseDart>('donor_parse_whatsapp'),
        lib.lookupFunction<_ParseC, _ParseDart>('donor_parse_txt'),
        lib.lookupFunction<_FreeC, _FreeDart>('donor_free'),
        lib.lookupFunction<_VerC, _VerDart>('donor_core_version'),
        parse2,
        codes,
        lists,
      );
      _loadError = null;
      return _instance;
    } catch (e) {
      _loadError = e.toString();
      return null;
    }
  }

  /// نفس المكتبة اللي بيحمّلها المحرك (بيستخدمها عميل الموقع).
  static DynamicLibrary openLibrary() => _open();

  static DynamicLibrary _open() {
    if (Platform.isAndroid) {
      return DynamicLibrary.open('libdonor_ffi.so');
    }
    if (!Platform.isLinux) return DynamicLibrary.process();
    // سطح المكتب والتطوير: المسار من DONOR_FFI_PATH، وإلا المكتبة اللي
    // اتبنت في target/debug أو target/release (الاختبارات بتلاقيها كده).
    final env = Platform.environment['DONOR_FFI_PATH'] ?? '';
    final candidates = <String>[
      if (env.isNotEmpty) env,
      'libdonor_ffi.so',
      'target/debug/libdonor_ffi.so',
      'target/release/libdonor_ffi.so',
    ];
    Object? lastError;
    for (final path in candidates) {
      try {
        return DynamicLibrary.open(path);
      } catch (e) {
        lastError = e;
      }
    }
    throw StateError('libdonor_ffi.so not found: $lastError');
  }

  String get version => _version().toDartString();

  /// نص واتساب كامل -> سجلات + المستبعد + عدد المتجاهل.
  /// [settingsJson] هو محتوى lists.json بتاع المستخدم (الوكلاء وأرقامهم).
  RustParseResult parseWhatsapp(String text, {String settingsJson = '{}'}) {
    return RustParseResult.fromData(_decode(_callWithSettings(text, settingsJson)));
  }

  /// نفس التحليل بس في isolate منفصل: الـ UI ما يتجمدش أثناءه.
  /// الاستدعاء المتزامن بيقفل الـ isolate الرئيسي طول ما Rust بيحلل.
  static Future<RustParseResult> parseWhatsappAsync(String text,
      {String settingsJson = '{}'}) async {
    final data = await Isolate.run(() => _parseInIsolate(text, settingsJson));
    return RustParseResult.fromData(data);
  }

  static Map<String, dynamic> _parseInIsolate(String text, String settingsJson) {
    final core = tryLoad();
    if (core == null) {
      throw StateError('rust core not loaded: ${_loadError ?? 'unknown'}');
    }
    return core._decode(core._callWithSettings(text, settingsJson));
  }

  String _callWithSettings(String text, String settingsJson) {
    final parse2 = _parse2;
    if (parse2 == null) return _call(_parse, text);
    final input = text.toNativeUtf8();
    final settings = settingsJson.toNativeUtf8();
    try {
      final out = parse2(input, settings);
      if (out == nullptr) return '{"error":"null result"}';
      try {
        return out.toDartString();
      } finally {
        _free(out);
      }
    } finally {
      malloc.free(input);
      malloc.free(settings);
    }
  }

  Map<String, dynamic> _decode(String raw) =>
      jsonDecode(raw) as Map<String, dynamic>;

  /// تصدير TXT من الموقع -> سجلات.
  List<Map<String, dynamic>> parseTxt(String text) {
    final raw = _call(_parseTxt, text);
    final data = jsonDecode(raw);
    if (data is Map && data['error'] != null) {
      throw StateError('Rust core: ${data['error']}');
    }
    return (data as List)
        .map((e) => Map<String, dynamic>.from(e as Map))
        .toList();
  }

  String _call(_ParseDart fn, String text) {
    final input = text.toNativeUtf8();
    try {
      final out = fn(input);
      if (out == nullptr) return '{"error":"null result"}';
      try {
        return out.toDartString();
      } finally {
        _free(out);
      }
    } finally {
      malloc.free(input);
    }
  }
}

// ============================================================
// عميل الموقع (دخول/رفع/حذف/تحميل) — نفس كود Rust اللي سطح المكتب بيستخدمه.
// كل الطلبات بتحصل في isolate منفصل عشان الواجهة ما تتجمدش.
// ============================================================
typedef _SiteOpenC = Pointer<Utf8> Function(
    Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>);
typedef _SiteOpenDart = Pointer<Utf8> Function(
    Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>);
typedef _Site1C = Pointer<Utf8> Function(Int64);
typedef _Site1Dart = Pointer<Utf8> Function(int);
typedef _Site2C = Pointer<Utf8> Function(Int64, Pointer<Utf8>);
typedef _Site2Dart = Pointer<Utf8> Function(int, Pointer<Utf8>);

/// واجهة الموقع من مكتبة Rust المشتركة.
class RustSite {
  RustSite._(DynamicLibrary lib)
      : _open = lib.lookupFunction<_SiteOpenC, _SiteOpenDart>('donor_site_open'),
        _login = lib.lookupFunction<_Site1C, _Site1Dart>('donor_site_login'),
        _upload = lib.lookupFunction<_Site2C, _Site2Dart>('donor_site_upload'),
        _search = lib.lookupFunction<_Site2C, _Site2Dart>('donor_site_search'),
        _rows = lib.lookupFunction<_Site1C, _Site1Dart>('donor_site_rows'),
        _delete = lib.lookupFunction<_Site2C, _Site2Dart>('donor_site_delete'),
        _cookies = lib.lookupFunction<_Site1C, _Site1Dart>('donor_site_cookies'),
        _siteOptions =
            lib.lookupFunction<_Site1C, _Site1Dart>('donor_site_options_live'),
        _cancel = lib.lookupFunction<_Site1C, _Site1Dart>('donor_site_cancel'),
        _close = lib.lookupFunction<_Site1C, _Site1Dart>('donor_site_close'),
        _free = lib.lookupFunction<_FreeC, _FreeDart>('donor_free');

  final _SiteOpenDart _open;
  final _Site1Dart _login;
  final _Site2Dart _upload;
  final _Site2Dart _search;
  final _Site1Dart _rows;
  final _Site2Dart _delete;
  final _Site1Dart _cookies;
  final _Site1Dart _siteOptions;
  final _Site1Dart _cancel;
  final _Site1Dart _close;
  final _FreeDart _free;

  static RustSite? _inst;

  static RustSite _load() =>
      _inst ??= RustSite._(RustCore.openLibrary());

  Map<String, dynamic> _read(Pointer<Utf8> out) {
    if (out == nullptr) return const <String, dynamic>{'ok': false, 'error': 'null result'};
    try {
      final data = jsonDecode(out.toDartString());
      if (data is Map<String, dynamic>) return data;
      return <String, dynamic>{'ok': false, 'error': 'bad json'};
    } catch (e) {
      return <String, dynamic>{'ok': false, 'error': '$e'};
    } finally {
      _free(out);
    }
  }

  /// نداء متزامن (بيتنفّذ في الـisolate اللي بينادي).
  static Map<String, dynamic> call(int handle, String op, [String arg = '']) {
    final api = _load();
    switch (op) {
      case 'login':
        return api._read(api._login(handle));
      case 'rows':
        return api._read(api._rows(handle));
      case 'cookies':
        return api._read(api._cookies(handle));
      case 'site_options':
        return api._read(api._siteOptions(handle));
      case 'cancel':
        return api._read(api._cancel(handle));
      case 'close':
        return api._read(api._close(handle));
      case 'upload':
      case 'search':
      case 'delete':
        final fn = op == 'upload'
            ? api._upload
            : op == 'search'
                ? api._search
                : api._delete;
        final a = arg.toNativeUtf8();
        try {
          return api._read(fn(handle, a));
        } finally {
          malloc.free(a);
        }
      default:
        return <String, dynamic>{'ok': false, 'error': 'bad op $op'};
    }
  }

  /// نفس النداء بس في isolate منفصل.
  static Future<Map<String, dynamic>> run(int handle, String op,
          [String arg = '']) =>
      Isolate.run(() => call(handle, op, arg));

  /// فتح جلسة جديدة ويرجّع رقمها.
  /// [dir] مجلد البيانات (عدادات الأكواد) و[options] محتوى lists.json —
  /// بيتستخدموا لو السجل جاي من غير كود.
  static Future<int> open(String user, String pass,
      [String dir = '', String options = '{}']) async {
    final res = await Isolate.run(() {
      final api = _load();
      final u = user.toNativeUtf8();
      final p = pass.toNativeUtf8();
      final d = dir.toNativeUtf8();
      final o = options.toNativeUtf8();
      try {
        return api._read(api._open(u, p, d, o));
      } finally {
        malloc.free(u);
        malloc.free(p);
        malloc.free(d);
        malloc.free(o);
      }
    });
    final handle = (res['handle'] as num?)?.toInt() ?? -1;
    if (res['ok'] != true || handle < 0) {
      throw StateError('${res['error'] ?? 'site open failed'}');
    }
    return handle;
  }

  /// إيقاف فوري من غير ما نستنى isolate (بيتنادى من الـisolate الرئيسي).
  static void cancelNow(int handle) {
    try {
      call(handle, 'cancel');
    } catch (_) {}
  }

  static void closeNow(int handle) {
    try {
      call(handle, 'close');
    } catch (_) {}
  }
}
