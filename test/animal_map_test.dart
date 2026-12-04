import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/upload_client.dart';
import 'package:donor_app/engine/engine.dart';

void main() {
  test('animal type ids match site form (1 sheep, 2 cow, 3 goat)', () {
    expect(animalTypeId('خروف'), '1');
    expect(animalTypeId('بقرة'), '2');
    expect(animalTypeId('ماعز'), '3');
    expect(animalTypeId('عجل'), '2');
    expect(animalTypeId(''), '1');
  });
  test('goat text parses to ماعز and uploads as 3', () {
    setAppDir('/tmp/goat_home');
    final res = parseAll('1- ماعز صدقة عن\nمحمد أحمد\n', startNo: 1);
    final animals = [for (final r in res.$1) r['animal']];
    print('PARSED animals=$animals');
    expect(animals.isNotEmpty, true);
    expect(animals.first, 'ماعز');
    expect(animalTypeId(animals.first as String), '3');
  });
}
