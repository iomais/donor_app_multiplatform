// ============================================================
// نقطة الدخول: التحليل بقى في كور الراست بس (نفس كور سطح المكتب).
// مفيش محرك تاني ومفيش رجوع لمحرك الدارت.
// ============================================================
library engine;

import 'rust/engine_rust.dart';
import 'rust/rust_core.dart';
import 'state.dart';

export 'state.dart';

/// بيتنادى مرة عند بداية التطبيق. بيرجّع true لو الكور اتحمّل.
bool initEngine() => RustCore.tryLoad() != null;

/// بيحمّل القوائم المشتركة من الكور (مصدر واحد للقوائم على السطحين).
bool loadCoreLists() {
  final core = RustCore.tryLoad();
  final raw = core?.listsApi();
  if (raw == null || raw.isEmpty) return false;
  return applyCoreLists(raw);
}

/// الكور محمّل؟ (الواجهة بتستخدمه في شيب الحالة لو حبينا).
bool get coreLoaded => RustCore.instance != null;

/// بيحلل نص واتساب بكور الراست.
(List<Map<String, dynamic>>, int) parseAll(String text, {int startNo = 1}) {
  return parseAllRust(text, startNo: startNo);
}

/// نفس التحليل بس في isolate منفصل: الواجهة ما بتتجمدش أثناءه.
Future<(List<Map<String, dynamic>>, int)> parseAllAsync(String text,
    {int startNo = 1}) {
  return parseAllRustAsync(text, startNo: startNo);
}
