// طباعة الـPDF من كريت راست (donor_pdf) عن طريق الـFFI: نفس الكود اللي
// سطح المكتب بيطبعه، فالصفحة اللي بتطلع من أندرويد هي نفسها بالظبط.
import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';
import 'dart:typed_data';

import 'package:ffi/ffi.dart';

typedef _SetBytesC = Int32 Function(
    Pointer<Utf8> role, Pointer<Uint8> data, IntPtr len);
typedef _SetBytesDart = int Function(
    Pointer<Utf8> role, Pointer<Uint8> data, int len);
typedef _RenderC = Pointer<Uint8> Function(
    Pointer<Utf8> recordsJson, Pointer<IntPtr> outLen);
typedef _RenderDart = Pointer<Uint8> Function(
    Pointer<Utf8> recordsJson, Pointer<IntPtr> outLen);
typedef _FreeBytesC = Void Function(Pointer<Uint8> ptr, IntPtr len);
typedef _FreeBytesDart = void Function(Pointer<Uint8> ptr, int len);
typedef _WarningsC = Pointer<Utf8> Function();
typedef _WarningsDart = Pointer<Utf8> Function();
typedef _FreeStrC = Void Function(Pointer<Utf8> ptr);
typedef _FreeStrDart = void Function(Pointer<Utf8> ptr);

/// جسر بسيط لكريت راست بتاع الطباعة. الاستخدام:
/// 1) `setFont`/`setLogo` مرة واحدة بالخطوط واللوجوهات من أصول التطبيق.
/// 2) `renderJson` بسجلات JSON -> بايتات PDF.
class RustPdf {
  RustPdf._(this._setFontFn, this._setLogoFn, this._renderFn, this._freeBytesFn,
      this._warningsFn, this._freeStrFn);

  final _SetBytesDart _setFontFn;
  final _SetBytesDart _setLogoFn;
  final _RenderDart _renderFn;
  final _FreeBytesDart _freeBytesFn;
  final _WarningsDart _warningsFn;
  final _FreeStrDart _freeStrFn;

  static RustPdf? _instance;
  static String? loadError;

  /// بيرجّع الجسر أو null لو المكتبة مش موجودة (مثلاً على سطح المكتب أو في اختبار).
  static RustPdf? tryLoad() {
    final loaded = _instance;
    if (loaded != null) return loaded;
    if (loadError != null) return null;
    try {
      final lib = _open();
      _instance = RustPdf._(
        lib.lookupFunction<_SetBytesC, _SetBytesDart>('donor_pdf_set_font'),
        lib.lookupFunction<_SetBytesC, _SetBytesDart>('donor_pdf_set_logo'),
        lib.lookupFunction<_RenderC, _RenderDart>('donor_pdf_render'),
        lib.lookupFunction<_FreeBytesC, _FreeBytesDart>('donor_pdf_free'),
        lib.lookupFunction<_WarningsC, _WarningsDart>('donor_pdf_warnings'),
        lib.lookupFunction<_FreeStrC, _FreeStrDart>('donor_free'),
      );
      return _instance;
    } catch (e) {
      loadError = e.toString();
      return null;
    }
  }

  static DynamicLibrary _open() {
    if (Platform.isAndroid || Platform.isLinux) {
      return DynamicLibrary.open('libdonor_ffi.so');
    }
    return DynamicLibrary.process();
  }

  bool setFont(String role, Uint8List bytes) => _setBytes(_setFontFn, role, bytes);

  bool setLogo(String role, Uint8List bytes) => _setBytes(_setLogoFn, role, bytes);

  bool _setBytes(_SetBytesDart fn, String role, Uint8List bytes) {
    if (bytes.isEmpty) return false;
    final name = role.toNativeUtf8();
    final buf = malloc<Uint8>(bytes.length);
    try {
      buf.asTypedList(bytes.length).setAll(0, bytes);
      return fn(name, buf, bytes.length) == 1;
    } finally {
      malloc.free(name);
      malloc.free(buf);
    }
  }

  /// سجلات -> بايتات PDF، أو null لو الكريت رفض المدخلات.
  Uint8List? renderJson(String recordsJson) {
    final input = recordsJson.toNativeUtf8();
    final outLen = malloc<IntPtr>();
    try {
      final ptr = _renderFn(input, outLen);
      final len = outLen.value;
      if (ptr == nullptr || len <= 0) return null;
      try {
        return Uint8List.fromList(ptr.asTypedList(len));
      } finally {
        _freeBytesFn(ptr, len);
      }
    } finally {
      malloc.free(input);
      malloc.free(outLen);
    }
  }

  /// تحذيرات آخر طباعة من غير ما نحتاج الجسر بنفسه.
  static List<String> lastWarnings() => tryLoad()?.takeWarnings() ?? const [];

  /// تحذيرات آخر طباعة (زي "خط مش موجود").
  List<String> takeWarnings() {
    final ptr = _warningsFn();
    if (ptr == nullptr) return const [];
    try {
      final text = ptr.toDartString();
      final data = jsonDecode(text);
      if (data is List) return data.map((e) => e.toString()).toList();
      return const [];
    } catch (_) {
      return const [];
    } finally {
      _freeStrFn(ptr);
    }
  }
}

/// نفس الرسم بس في isolate منفصل عشان الواجهة ما تتجمّدش أثناء الطباعة.
/// الخطوط بتتسجّل في المكتبة مرة واحدة، فبتفضل متاحة للـ isolate.
Future<Uint8List?> renderJsonInIsolate(String recordsJson) => Isolate.run(() {
      final pdf = RustPdf.tryLoad();
      if (pdf == null) return null;
      return pdf.renderJson(recordsJson);
    });
