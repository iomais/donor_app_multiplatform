import 'dart:convert';
import 'dart:io';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

Map<String, dynamic> rec(String name) => {
      "category": "ذبائح امه واحده",
      "coop": "امه واحده",
      "quantity": "1",
      "animal": "خروف",
      "purpose": "صدقة",
      "intention": "",
      "title": "الحاج",
      "donors": [
        {"sook": "1", "profession": "عائلة", "name": name, "gender": "m"}
      ],
      "body_text": "",
      "timestamp": "2026-12-03T09:00:00",
      "code": "",
      "status": "معتمد",
      "uploaded": false,
    };

void main() {
  test('export writes a real JSON file that reads back the same records', () {
    final dir = Directory('/tmp/export_test');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    final records = [rec('أحمد'), rec('محمد')];
    final res = exportRecords(records, dir.path);
    expect(res.$1, isTrue, reason: '${res.$3}');
    final jsonPath = res.$2!.$2;
    expect(jsonPath.endsWith('.json'), isTrue);
    final back = jsonDecode(File(jsonPath).readAsStringSync());
    expect(back, isA<List>());
    expect((back as List).length, 2);
    expect(str_(back[0]['donors'][0]['name']), 'أحمد');
  });

  test('import merge: duplicates skipped and counted', () {
    final existing = [rec('أحمد'), rec('محمد')];
    final incoming = [rec('أحمد'), rec('سالم')];
    final res = filterNewRecords(existing, incoming);
    expect(res.$1.length, 1);
    expect(res.$2, 1);
    expect(str_(res.$1[0]['donors'][0]['name']), 'سالم');
    final merged = [...existing, ...res.$1];
    expect(merged.length, 3);
  });
}
