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
  RustCore._(this._parse, this._parseTxt, this._free, this._version);

  final _ParseDart _parse;
  final _ParseDart _parseTxt;
  final _FreeDart _free;
  final _VerDart _version;

  static RustCore? _instance;
  static String? _loadError;

  static RustCore? get instance => _instance;
  static String? get loadError => _loadError;

  /// بيحمّل المكتبة مرة واحدة. بيرجّع null لو مش موجودة (ساعتها التطبيق
  /// بيرجع لمحرك Dart بدل ما يقع).
  static RustCore? tryLoad() {
    if (_instance != null) return _instance;
    try {
      final lib = _open();
      _instance = RustCore._(
        lib.lookupFunction<_ParseC, _ParseDart>('donor_parse_whatsapp'),
        lib.lookupFunction<_ParseC, _ParseDart>('donor_parse_txt'),
        lib.lookupFunction<_FreeC, _FreeDart>('donor_free'),
        lib.lookupFunction<_VerC, _VerDart>('donor_core_version'),
      );
      _loadError = null;
      return _instance;
    } catch (e) {
      _loadError = e.toString();
      return null;
    }
  }

  static DynamicLibrary _open() {
    if (Platform.isAndroid || Platform.isLinux) {
      return DynamicLibrary.open('libdonor_ffi.so');
    }
    return DynamicLibrary.process();
  }

  String get version => _version().toDartString();

  /// نص واتساب كامل -> سجلات + المستبعد + عدد المتجاهل.
  RustParseResult parseWhatsapp(String text) {
    return RustParseResult.fromData(_decode(_call(_parse, text)));
  }

  /// نفس التحليل بس في isolate منفصل: الـ UI ما يتجمدش أثناءه.
  /// الاستدعاء المتزامن بيقفل الـ isolate الرئيسي طول ما Rust بيحلل.
  static Future<RustParseResult> parseWhatsappAsync(String text) async {
    final data = await Isolate.run(() => _parseInIsolate(text));
    return RustParseResult.fromData(data);
  }

  static Map<String, dynamic> _parseInIsolate(String text) {
    final core = tryLoad();
    if (core == null) {
      throw StateError('rust core not loaded: ${_loadError ?? 'unknown'}');
    }
    return core._decode(core._call(core._parse, text));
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
