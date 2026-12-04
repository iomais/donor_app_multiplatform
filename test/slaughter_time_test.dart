import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

void main() {
  final samples = [
    "ضروري اليوم الخميس", "غدا الجمعه", "انهارده ضرورى السبت",
    "ضروري اليوم السبت", "غدا الأحد", "غدا ضرورى", "اليوم ضرورى",
    "انهارده ضرورى جدا الاتنين", "ضروري غدا الاربعاء", "ضروري غدا الخميس",
    "ضرورى غدا", "اليوم ضروري", "غدا الخميس ضرورى جدا", "انهارده الخميس ضرورى",
    // أخطاء إملائية وصيغ تانية
    "ضروري غداً", "غدآ الجمعة", "النهاردة ضروري", "بكرة ضروري الأحد",
    "ضروري بعد الغد", "بعد غد ضروري", "ضروري يوم الجمعة", "ضروري جدا",
  ];
  test('أسطر التوقيت = توصيات ذبح (قبل السجل)', () {
    for (final s in samples) {
      final r = parseBlockRecords(
              "$s\nخروف صدقة عن\nمحمد أحمد علي".split("\n"))
          .first;
      expect(r['slaughter'], isNotEmpty, reason: s);
      expect((r['slaughter'] as List).first.replaceAll(RegExp(r'[ًٌٍَُِّْ]'), ''),
          s.replaceAll(RegExp(r'[ًٌٍَُِّْ]'), ''),
          reason: s);
      expect((r['notes'] as List), isEmpty, reason: 'notes $s');
      expect((r['flags'] as List), isEmpty, reason: 'flags $s');
    }
  });
  test('نفس الأسطر بعد السجل', () {
    for (final s in samples) {
      final r = parseBlockRecords(
              "خروف صدقة عن\nمحمد أحمد علي\n$s".split("\n"))
          .first;
      expect(r['slaughter'], isNotEmpty, reason: s);
      expect((r['notes'] as List), isEmpty, reason: 'notes $s');
    }
  });
  test('أسماء وأسطر عادية ما تتلمسش', () {
    for (final s in ["محمد أحمد علي", "جمعه محمد", "عائلة الخميس", "الحاج احمد"]) {
      final r = parseBlockRecords("خروف صدقة عن\n$s".split("\n")).first;
      expect(r['slaughter'], isEmpty, reason: s);
    }
  });
}
