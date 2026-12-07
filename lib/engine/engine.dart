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
