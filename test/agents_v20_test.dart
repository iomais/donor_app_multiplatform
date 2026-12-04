import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

void main() {
  test('مؤسسة/ذبائح نور البخاري -> اسم واحد', () {
    for (final h in [
      "مؤسسة نور البخاري",
      "مؤسسة نُور البُخاري",
      "ذبائح نور البخاري",
      "ذبائح نُور البُخاري",
      "مؤسسه نور البخاري",
    ]) {
      final r = parseBlockRecords([h, "خروف صدقة عن", "محمد أحمد علي"]);
      expect(r[0]['category'], 'ذبائح نور البخاري', reason: h);
    }
  });
  test('defaults', () {
    expect(DEFAULTS['categories'], [
      'ذبائح امه واحده', 'ذبائح يوم عرفه', 'ذبائح نور البخاري', 'ذبائح ش/ايهاب'
    ]);
    final ad = DEFAULTS['adahi_categories']!;
    for (final x in DEFAULTS['categories']!) {
      expect(ad.contains(x), false);
    }
    expect(ad.any((e) => e.contains('مؤسسة')), false);
    expect(ad.toSet().length, ad.length);
  });
}
