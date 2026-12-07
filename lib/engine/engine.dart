// ============================================================
// نقطة الدخول للمحركين: محرك الدارت في dart/ ومحرك الراست في rust/.
// parseAll بتختار المحرك الشغال، وبترجع لمحرك الدارت لو الراست مش متاح.
// ============================================================
library engine_dispatch;

import 'dart/engine.dart';
import 'rust/engine_rust.dart';
import 'rust/rust_core.dart';

export 'dart/engine.dart';

/// المحرك الشغال فعليًا: 'rust' أو 'dart'.
String activeEngine = 'dart';

/// بيتنادى مرة عند بداية التطبيق.
void initEngine({bool preferRust = true}) {
  if (!preferRust) {
    activeEngine = 'dart';
    return;
  }
  final core = RustCore.tryLoad();
  activeEngine = core == null ? 'dart' : 'rust';
}

/// نسخة غير متزامنة: محرك Rust بيحلل في isolate منفصل فالواجهة ما تتجمدش.
/// محرك Dart بيفضل على الـ isolate الرئيسي لأنه بيقرا حالة التطبيق
/// (الأكواد، الذاكرة، القواعد) من الذاكرة المحمّلة، فبنسبقها بإطار واحد
/// عشان مؤشر الانتظار يظهر قبل ما يبدأ.
Future<(List<Map<String, dynamic>>, int)> parseAllAsync(String text,
    {int startNo = 1}) async {
  if (activeEngine == 'rust') {
    try {
      return await parseAllRustAsync(text, startNo: startNo);
    } catch (_) {
      activeEngine = 'dart'; // لو حصل خطأ في المكتبة، نكمل بمحرك الدارت
    }
  }
  await Future<void>.delayed(Duration.zero);
  return parseAllDart(text, startNo: startNo);
}

/// بيحلل نص واتساب بالمحرك الشغال.
(List<Map<String, dynamic>>, int) parseAll(String text, {int startNo = 1}) {
  if (activeEngine == 'rust') {
    try {
      return parseAllRust(text, startNo: startNo);
    } catch (_) {
      activeEngine = 'dart'; // لو حصل خطأ في المكتبة، نكمل بمحرك الدارت
    }
  }
  return parseAllDart(text, startNo: startNo);
}
