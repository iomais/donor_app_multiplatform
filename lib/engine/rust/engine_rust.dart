// ============================================================
// محرك الراست: نفس مدخلات/مخرجات parseAll بالظبط، بس التحليل نفسه
// في كور الراست المشترك مع نسخة سطح المكتب.
// الخطوات اللي بتعتمد على حالة التطبيق (أكواد الوكلاء، الذاكرة) بتفضل هنا.
// ============================================================
library engine_rust;

import '../dart/engine.dart';
import 'rust_core.dart';

/// نفس خطوات parseAll الأصلية بس التحليل نفسه من محرك Rust.
(List<Map<String, dynamic>>, int) parseAllRust(String text, {int startNo = 1}) {
  loadRules();
  loadMemory();
  final core = RustCore.tryLoad();
  if (core == null) throw StateError('rust core not loaded');
  final out = core.parseWhatsapp(text);

  final records = out.records;
  for (var i = 0; i < records.length; i++) {
    final r = records[i];
    r['no'] = startNo + i;
    // توصيات الذبح: كور الراست لسه مش بيطلّعها، فبنطلّعها من ملاحظات السجل
    // بنفس دالة الدارت، عشان خانة التوصيات ما تفضلش فاضية.
    final notes = ((r['notes'] as List?) ?? const []).cast<String>();
    if (notes.isNotEmpty && !r.containsKey('slaughter')) {
      final found = <String>[];
      final kept = extractSlaughterLines(notes, found);
      if (found.isNotEmpty) {
        r['slaughter'] = found;
        r['notes'] = kept;
      }
    }
  }

  EXCLUDED
    ..clear()
    ..addAll(out.excluded);
  applyMemoryHints(records);
  assignPreparedCodes(records);
  return (records, out.ignored);
}
