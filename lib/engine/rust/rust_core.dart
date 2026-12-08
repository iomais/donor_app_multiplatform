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
      [this._parse2, this._codes]);

  final _ParseDart _parse;
  /// نفس التحليل بس ومعاه إعدادات المستخدم (lists.json). بيبقى null لو
  /// المكتبة القديمة اللي على الجهاز لسه مش فيها الدالة دي.
  final _Parse2Dart? _parse2;
  final _ParseDart _parseTxt;
  /// التكويد المشترك (donor_codes_api) — null لو المكتبة قديمة.
  final _ParseDart? _codes;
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
      _instance = RustCore._(
        lib.lookupFunction<_ParseC, _ParseDart>('donor_parse_whatsapp'),
        lib.lookupFunction<_ParseC, _ParseDart>('donor_parse_txt'),
        lib.lookupFunction<_FreeC, _FreeDart>('donor_free'),
        lib.lookupFunction<_VerC, _VerDart>('donor_core_version'),
        parse2,
        codes,
      );
      _loadError = null;
      return _instance;
    } catch (e) {
      _loadError = e.toString();
      return null;
    }
  }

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
