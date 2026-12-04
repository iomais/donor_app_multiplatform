import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/upload_client.dart';

void main() {
  test('مطابقة الكود بالصف', () {
    final rows = [
      const SiteRow('1', '1203-OCC-8571', 'أ'),
      const SiteRow('2', '1203-OCC-897B', 'ب'),
      const SiteRow('3', '1203-OCC-8571X', 'ج'), // بحث جزئي من الموقع: لازم يتجاهل
      const SiteRow('4', 'DUP-1', 'د'),
      const SiteRow('5', 'dup-1', 'هـ'),
    ];
    final m = matchSiteRowsByCode(
        rows, ['1203-OCC-8571', ' 1203-occ-897b ', 'NOPE-1', 'DUP-1', '1203-OCC-8571']);
    expect(m.matched.map((r) => r.id).toList(), ['1', '2']);
    expect(m.missing, ['NOPE-1']);
    expect(m.ambiguous, ['DUP-1']);
  });
}
