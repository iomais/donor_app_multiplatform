import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

void main() {
  setUpAll(() {
    expect(loadCoreLists(), true,
        reason: 'مكتبة الكور لازم تكون متاحة (libdonor_ffi.so) عشان القوائم تتحمّل');
  });

  test('animal type ids match the python script (خروف1 جدي2 ماعز2 بقرة3 جمل4)', () {
    expect(ANIMAL_IDS['خروف'], '1');
    expect(ANIMAL_IDS['جدي'], '2');
    expect(ANIMAL_IDS['ماعز'], '2');
    expect(ANIMAL_IDS['بقرة'], '3');
    expect(ANIMAL_IDS['جمل'], '4');
  });

  test('goat text parses to ماعز and its site id is 2', () {
    setAppDir('/tmp/goat_home');
    final res = parseAll('1- ماعز صدقة عن\nمحمد أحمد\n', startNo: 1);
    final animals = [for (final r in res.$1) r['animal']];
    expect(animals.isNotEmpty, true);
    expect(animals.first, 'ماعز');
    expect(ANIMAL_IDS[animals.first as String], '2');
  });
}
