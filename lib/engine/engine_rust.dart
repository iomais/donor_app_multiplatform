part of engine;

// ============================================================
// مسار التحليل بمحرك Rust: نفس مدخلات/مخرجات parseAll بالظبط،
// والخطوات اللي بتعتمد على حالة التطبيق (أكواد الوكلاء، الذاكرة)
// بتفضل في Dart زي ما هي.
// ============================================================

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

/// parseAll: بيختار المحرك حسب اللي اتحمّل.
(List<Map<String, dynamic>>, int) parseAll(String text, {int startNo = 1}) {
  if (activeEngine == 'rust') {
    try {
      return parseAllRust(text, startNo: startNo);
    } catch (_) {
      activeEngine = 'dart'; // لو حصل خطأ في المكتبة، نكمل بمحرك Dart
    }
  }
  return parseAllDart(text, startNo: startNo);
}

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
    // توصيات الذبح: محرك Rust لسه مش بيطلّعها، فبنطلّعها من ملاحظات السجل
    // بنفس دالة Dart، عشان خانة التوصيات ما تفضلش فاضية.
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
