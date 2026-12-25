// ============================================================
// محرك الراست: نفس مدخلات/مخرجات parseAll بالظبط، بس التحليل نفسه
// في كور الراست المشترك مع نسخة سطح المكتب.
// الخطوات اللي بتعتمد على حالة التطبيق (أكواد الوكلاء، الذاكرة) بتفضل هنا.
// ============================================================
library engine_rust;

import '../state.dart';
import 'rust_core.dart';

/// نفس خطوات parseAll الأصلية بس التحليل نفسه من محرك Rust.
(List<Map<String, dynamic>>, int) parseAllRust(String text, {int startNo = 1}) {
  loadRules();
  loadMemory();
  final core = RustCore.tryLoad();
  if (core == null) throw StateError('rust core not loaded');
  return _finish(core.parseWhatsapp(text, settingsJson: optionsJsonForCore()), startNo);
}

/// نفس الحاجة بس التحليل نفسه في isolate منفصل (الواجهة ما تتجمدش).
Future<(List<Map<String, dynamic>>, int)> parseAllRustAsync(String text,
    {int startNo = 1}) async {
  loadRules();
  loadMemory();
  if (RustCore.tryLoad() == null) throw StateError('rust core not loaded');
  final out = await RustCore.parseWhatsappAsync(text, settingsJson: optionsJsonForCore());
  return _finish(out, startNo);
}

/// الخطوات اللي بتعتمد على حالة التطبيق: بتتنفذ على الـ isolate الرئيسي
/// بعد ما التحليل نفسه يخلص.
(List<Map<String, dynamic>>, int) _finish(RustParseResult out, int startNo) {
  final records = out.records;
  for (var i = 0; i < records.length; i++) {
    final r = records[i];
    // الشكل الموحّد: title/profession/body_text — الكور بيرجّع شكل التحليل
    // الخام، فبنوحّده هنا مرة واحدة قبل أي عرض.
    migrateRecord(r);
    r['no'] = startNo + i;
  }

  EXCLUDED
    ..clear()
    ..addAll(out.excluded);
  applyMemoryHints(records);
  assignPreparedCodes(records);
  return (records, out.ignored);
}
