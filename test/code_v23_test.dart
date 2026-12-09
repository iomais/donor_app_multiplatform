import 'dart:io';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

Map<String, dynamic> rec(String cat, String animal, String purpose, [String code = ""]) => {
      'category': cat, 'animal': animal, 'purpose': purpose, 'code': code,
      'donors': [{'name': 'x'}],
    };

String _two(int n) => n.toString().padLeft(2, '0');
String _dm() => '${_two(DateTime.now().day)}${_two(DateTime.now().month)}';

void main() {
  parseTimeMain();
  setUpAll(() {
    // القوائم بقت من الكور المشترك، فلازم تتحمّل قبل أي فحص عليها.
    expect(loadCoreLists(), true);
  });
  setUp(() {
    final d = Directory('/tmp/code_v23_${DateTime.now().microsecondsSinceEpoch}')..createSync(recursive: true);
    setAppDir(d.path);
  });
  test('normal format + serials', () {
    final mon = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'][DateTime.now().month - 1];
    final rs = [
      rec('ذبائح امه واحده', 'خروف', 'صدقة'),
      rec('ذبائح امه واحده', 'خروف', 'صدقة'),
      rec('ذبائح امه واحده', 'بقرة', 'عقيقة'),
      rec('ذبائح امه واحده', 'ماعز', 'نذر'),
      rec('ذبائح امه واحده', 'خروف', 'أضحية'),
      rec('ذبائح امه واحده', 'خروف', 'أخرى'),
      rec('ذبائح نور البخاري', 'خروف', 'صدقة'),
      rec('مؤسسة نُور البُخاري', 'خروف', 'صدقة'),
    ];
    syncRecordCodes(rs);
    final c = rs.map((r) => r['code']).toList();
    final d = _dm();
    expect(c.sublist(0, 6), ['UW-$d-01', 'UW-$d-02', 'UW-$d-03', 'UW-$d-04', 'UW-$d-05', 'UW-$d-06']);
    expect(c[6], 'NB-$d-01');
    expect(c[7], 'NB-$d-02');
    // idempotent
    syncRecordCodes(rs);
    expect(rs.map((r) => r['code']).toList(), c);
    // العداد بيتثبت بعد تأكيد الرفع بس، وبيفضل بعد مسح السجلات
    commitCodeSerial(rs[1], rs[1]['code'] as String);
    final r2 = [rec('ذبائح امه واحده', 'خروف', 'صدقة')];
    syncRecordCodes(r2);
    // أول رقم فاضي (الرقم 2 محجوز لأنه اترفع)
    expect(r2[0]['code'], 'UW-$d-01');
  });
  test('arafa format', () {
    final rs = [
      rec('ذبائح يوم عرفه', 'خروف', 'صدقة'),
      rec('ذبائح يوم عرفه', 'ماعز', 'عقيقة'),
      rec('ذبائح يوم عرفه', 'بقرة', 'نذر'),
      rec('ذبائح يوم عرفه', 'خروف', 'صدقة'),
    ];
    syncRecordCodes(rs);
    expect(rs.map((r) => r['code']).toList(), ['عرفة-${_dm()}-01', 'عرفة-${_dm()}-02', 'عرفة-${_dm()}-03', 'عرفة-${_dm()}-04']);
  });
  test('old codes untouched, agent change regenerates', () {
    final rs = [rec('ذبائح امه واحده', 'خروف', 'صدقة', '1203-OCC-897B')];
    syncRecordCodes(rs);
    expect(rs[0]['code'], '1203-OCC-897B');
    // كود قديم غير مرفوع بيتحول للصيغة الجديدة، والمرفوع بيفضل زي ما هو
    final r = [rec('ذبائح امه واحده', 'خروف', 'صدقة', 'Dec-UW/k2-5')];
    syncRecordCodes(r);
    expect(r[0]['code'], 'UW-${_dm()}-01');
    final up = [rec('ذبائح امه واحده', 'خروف', 'صدقة', 'Dec-UW/k2-5')..['uploaded'] = true];
    syncRecordCodes(up);
    expect(up[0]['code'], 'Dec-UW/k2-5');
    r[0]['category'] = 'ذبائح ش/ايهاب';
    syncRecordCodes(r);
    expect(r[0]['code'], startsWith('EH-'));
    // مفيش حفرة: حذف غير مرفوع بيفضّي رقمه
    final g = [rec('ذبائح امه واحده', 'خروف', 'صدقة'), rec('ذبائح امه واحده', 'خروف', 'صدقة'), rec('ذبائح امه واحده', 'خروف', 'صدقة')];
    syncRecordCodes(g);
    final removed = g.removeAt(1);
    final n = [...g, rec('ذبائح امه واحده', 'خروف', 'صدقة')];
    syncRecordCodes(n);
    expect(n.last['code'], removed['code']);
  });
  test('agent defaults visible', () {
    expect(AGENTS.length, 33);
    final e = readAgentSettings('ذبائح ش/ايهاب');
    expect(e['code_letter'], 'EH');
    expect(e['phones'], ['01096795555']);
    expect(e['default_coop'], 'جروب "قوافل الخير"');
    expect(readAgentSettings('مؤسسة نُور البُخاري')['code_letter'], 'NB');
    expect(readAgentSettings('مؤسسة نُور البُخاري')['phones'], ['01559881414']);
    for (final a in [...DEFAULTS['categories']!, ...DEFAULTS['adahi_categories']!]) {
      expect(agentDefaultFor(a), isNotNull, reason: a);
    }
  });
}

void parseTimeMain() {
  test('code assigned at parse time, counter committed on save', () {
    final d = Directory('/tmp/code_v24_${DateTime.now().microsecondsSinceEpoch}')..createSync(recursive: true);
    setAppDir(d.path);
    final msg = "[10:00, 03/12/2026] أ: خروف صدقة عن\nمحمد أحمد علي\n[10:01, 03/12/2026] أ: خروف صدقة عن\nمحمود حسن علي";
    final r1 = parseAll(msg, startNo: 1).$1;
    final c1 = r1.map((r) => r['code']).toList();
    expect(c1.every((c) => RegExp(r'^UW-\d{4}-\d{2}$').hasMatch('$c')), true, reason: '$c1');
    expect(c1.toSet().length, 2);
    // re-analyze: same codes (no gaps)
    final r2 = parseAll(msg, startNo: 1).$1;
    expect(r2.map((r) => r['code']).toList(), c1);
    // محفوظ لكن لسه ما اترفعش: الكود متحجوز (مش هيتكرر) والعداد ما اتحركش
    saveJson(r1);
    final r3 = parseAll(msg, startNo: 1).$1;
    expect(r3.map((r) => r['code']).toList().first, isNot(c1.first));
    expect(orgNameFor({'category': 'ذبائح نور البخاري'}), 'مؤسسة نور البخاري');
  });
}
