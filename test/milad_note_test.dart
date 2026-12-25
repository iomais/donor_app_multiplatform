import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

/// "يوم الميلاد" + التاريخ اللي تحته لازم يروحوا الملاحظات، والاسم يفضل نضيف.
void main() {
  setUpAll(() {
    final dir = Directory('/tmp/milad_note_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
  });

  void check(String sample, String expectedDate) {
    final (recs, ignored) = parseAll(sample);
    expect(ignored, 0);
    expect(recs.length, 1, reason: 'لازم سجل واحد');
    final r = recs.first;
    expect((r["donors"] as List).map((d) => d["name"]).toList(),
        ['نوح مصطفي مجدي ابراهيم محمد'],
        reason: 'يوم الميلاد مش اسم متبرع');
    expect(
        str_(r["body_text"])
            .split('\n')
            .map((l) => l.trim())
            .where((l) => l.isNotEmpty)
            .toList(),
        ['يوم الميلاد', expectedDate],
        reason: 'المناسبة والتاريخ في الملاحظات بالترتيب');
    expect(str_(r["animal"]), 'خروف');
    expect(str_(r["purpose"]), 'عقيقة');
  }

  test('sample as he sent it (Arabic-Indic digits)', () {
    check('''مؤسسه أمة واحدة

2️⃣ خروف عقيقة بالاطعام عن

نوح مصطفي مجدي ابراهيم محمد

يوم الميلاد
١/١٢/٢٠٢٦''', '١/١٢/٢٠٢٦');
  });

  test('same with Latin digits', () {
    check('''مؤسسه أمة واحدة

2️⃣ خروف عقيقة بالاطعام عن

نوح مصطفي مجدي ابراهيم محمد

يوم الميلاد
1/12/2026''', '1/12/2026');
  });

  test('same with dash separators', () {
    check('''مؤسسه أمة واحدة

2️⃣ خروف عقيقة بالاطعام عن

نوح مصطفي مجدي ابراهيم محمد

يوم الميلاد
١٢-١-٢٠٢٦''', '١٢-١-٢٠٢٦');
  });

  test('date line without the phrase still goes to notes', () {
    final (recs, _) = parseAll('''مؤسسه أمة واحدة

2️⃣ خروف عقيقة بالاطعام عن

نوح مصطفي مجدي ابراهيم محمد

١/١٢/٢٠٢٦''');
    expect((recs.first["donors"] as List).map((d) => d["name"]).toList(),
        ['نوح مصطفي مجدي ابراهيم محمد']);
    expect(str_(recs.first["body_text"]).trim(), '١/١٢/٢٠٢٦');
  });
}
