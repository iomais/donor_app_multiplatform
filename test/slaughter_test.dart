import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

void main() {
  Map<String, dynamic> one(String msg) =>
      parseBlockRecords(msg.split("\n")).first;
  test('توصيات الذبح', () {
    final cases = <String, List<String>>{
      "خروف عقيقة عن\nمحمد أحمد علي\nولد": ["ولد"],
      "خروف عقيقة عن\nمحمد أحمد علي\nبنت": ["بنت"],
      "خروف عقيقة عن\nمحمد أحمد علي\nدكر": ["دكر"],
      "خروف عقيقة عن\nمحمد أحمد علي\nأنثي": ["أنثي"],
      "خروف صدقة عن\nمحمد أحمد علي\nضروري غدا": ["ضروري غدا"],
      "خروف صدقة عن\nمحمد أحمد علي\nضرورى غداً": ["ضرورى غدا"],
      "خروف صدقة عن\nمحمد أحمد علي\nضروري بعد الغد": ["ضروري بعد الغد"],
      "خروف صدقة عن\nمحمد أحمد علي\nضروري يوم الجمعة": ["ضروري يوم الجمعة"],
      "خروف صدقة عن\nمحمد أحمد علي\nورقتين منفصلتين": ["ورقتين منفصلتين"],
    };
    cases.forEach((msg, want) {
      final r = one(msg);
      expect(r['slaughter'], want, reason: msg);
      expect((r['notes'] as List).join(' '), isNot(contains(want.first.split(' ').first)),
          reason: 'notes: $msg');
      expect((r['flags'] as List).join(' '), isNot(contains('ورقتين')), reason: msg);
    });
    final r = one("خروف صدقة عن\nمحمد أحمد علي\nالذبح في دار الأيتام");
    expect(r["slaughter"], ["الذبح في دار الأيتام"]);
    print('NOTE_CASE slaughter=${r['slaughter']} notes=${r['notes']}');
    expect(one("خروف صدقة عن\nمحمد أحمد علي")['slaughter'], isEmpty);
    // الاسم نفسه ما يتأثرش
    final d = one("خروف صدقة عن\nولد محمد أحمد علي");
    print('NAME_CASE slaughter=${d['slaughter']} donors=${(d['donors'] as List).map((x) => x['name']).toList()}');
  });
}
