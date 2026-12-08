// ============================================================
// جسر التكويد المشترك: كل توليد/تصحيح الأكواد بيحصل في كور الراست
// (donor_core::codes) — نفس الكود اللي سطح المكتب بيستخدمه، فمفيش
// نسختين من النظام. لو المكتبة مش موجودة (اختبارات/ويب) بيرجع null
// والكود بيرجع للنسخة الاحتياطية في Dart.
// ============================================================
library codes_bridge;

import 'dart:convert';

import 'rust_core.dart';

class CodesBridge {
  static bool get available {
    final core = RustCore.tryLoad();
    return core != null && core.hasCodesApi;
  }

  /// بيرجّع نتيجة العملية، أو null لو المحرك مش متاح.
  static Map<String, dynamic>? request(Map<String, dynamic> req) {
    final core = RustCore.tryLoad();
    if (core == null || !core.hasCodesApi) return null;
    try {
      final raw = core.codesApi(jsonEncode(req));
      if (raw.isEmpty) return null;
      final data = jsonDecode(raw);
      if (data is! Map || data['ok'] != true) return null;
      return Map<String, dynamic>.from(data);
    } catch (_) {
      return null;
    }
  }
}
