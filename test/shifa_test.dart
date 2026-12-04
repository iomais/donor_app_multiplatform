import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

void main() {
  test('الشفا -> الشفاء مع تسجيل في المراجعة', () {
    for (final msg in [
      "خروف صدقة بنية الشفا عن\nمحمد أحمد علي",
      "خروف عقيقة بنية الشفا عن\nمحمد أحمد علي",
      "خروف صدقة بنية شفا عن\nمحمد أحمد علي",
      "خروف صدقة بنية الشفاء عن\nمحمد أحمد علي",
    ]) {
      final r = parseBlockRecords(msg.split("\n"));
      if (msg.contains('الشفا ') || msg.contains(' شفا ')) {
        expect(r[0]['intention'], 'الشفاء');
        expect((r[0]['flags'] as List).join(' '), contains('الشفاء'));
      }
      print('MSG[${msg.replaceAll("\n", " | ")}] -> ${r.map((e) => "int=${e['intention']} flags=${e['flags']}").toList()}');
    }
  });
}
