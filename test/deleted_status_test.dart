import 'dart:io';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

void main() {
  test('محذوف + تاريخ + إعادة الرفع', () {
    final dir = Directory('/tmp/del_status_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    saveJson([
      {"code": "A1", "animal": "خروف", "uploaded": true, "donors": []},
      {"code": "B2", "animal": "ماعز", "donors": []},
    ]);
    expect(markRecordsDeleted(['A1', 'ZZ']), 1);
    var recs = loadRecords().$1!;
    expect(recs[0]['deleted'], true);
    expect(recs[1]['deleted'], isNull);
    markRecordsUploaded(['A1']);
    recs = loadRecords().$1!;
    expect(recs[0]['deleted'], isNull);
    expect(recs[0]['uploaded'], true);
    expect(RecordsTabState.dateLabel('2026-12-03T09:00:00'), 'الخميس:٢٦/١٢/٣');
    expect(RecordsTabState.dateLabel('2027-01-15T09:00:00'), 'الجمعة:٢٧/١/١٥');
  });
}
