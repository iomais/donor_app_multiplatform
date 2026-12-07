import 'dart:convert';
import 'dart:io';
import 'package:donor_app/engine/engine.dart';

const cases = <String, String>{
  'gender_walad': 'خروف عقيقة عن\nمحمد أحمد علي\nولد',
  'gender_bint': 'خروف عقيقة عن\nمحمد أحمد علي\nبنت',
  'gender_dakar': 'خروف عقيقة عن\nمحمد أحمد علي\nدكر',
  'gender_anthy': 'خروف عقيقة عن\nمحمد أحمد علي\nأنثي',
  'urgent_ghadan': 'خروف صدقة عن\nمحمد أحمد علي\nضروري غدا',
  'urgent_ghadan2': 'خروف صدقة عن\nمحمد أحمد علي\nضرورى غداً',
  'urgent_baad_ghad': 'خروف صدقة عن\nمحمد أحمد علي\nضروري بعد الغد',
  'urgent_yawm': 'خروف صدقة عن\nمحمد أحمد علي\nضروري يوم الجمعة',
  'papers': 'خروف صدقة عن\nمحمد أحمد علي\nورقتين منفصلتين',
  'slaughter_place': 'خروف صدقة عن\nمحمد أحمد علي\nالذبح في دار الأيتام',
  'none': 'خروف صدقة عن\nمحمد أحمد علي',
  'name_not_touched': 'خروف صدقة عن\nولد محمد أحمد علي',
  // pastes in his real message shape (header + body)
  'paste_a': '[10:00, 03/12/2026] أ: +20 122 333 4444\n1️⃣ خروف صدقة بالاطعام عن\nمحمد أحمد علي\nضروري يوم الجمعة',
  'paste_b': '[10:05, 03/12/2026] أ: +20 122 333 5555\nخروف عقيقة عن\nفاطمة عبد المجيد\nبنت\nورقتين منفصلتين',
  'paste_c': '[10:11, 03/12/2026] أ: +20 122 333 6666\n2 خروف صدقة\nأحمد محمود\nضروري غدا\nمنى سالم',
  'paste_d': '[10:20, 03/12/2026] أ: +20 122 333 7777\nبقرة أضحية عن\nالحاج محمد سعيد\nولد\nضروري بعد الغد\nالذبح في دار الأيتام',
};

void main() {
  setAppDir('/tmp/oracle_home');
  final out = <String, dynamic>{};
  for (final entry in cases.entries) {
    initEngine(preferRust: false);
    final d = parseAll(entry.value, startNo: 1).$1;
    initEngine(preferRust: true);
    final r = parseAll(entry.value, startNo: 1).$1;
    out[entry.key] = {
      'input': entry.value,
      'dart': d.map(_pick).toList(),
      'rust': r.map(_pick).toList(),
    };
  }
  File('/tmp/parity/slaughter_cmp.json').writeAsStringSync(
      const JsonEncoder.withIndent(' ').convert(out));
  print('wrote /tmp/parity/slaughter_cmp.json');
}

Map<String, dynamic> _pick(Map<String, dynamic> r) => {
      'category': r['category'],
      'quantity': r['quantity'],
      'animal': r['animal'],
      'purpose': r['purpose'],
      'intention': r['intention'],
      'slaughter': r['slaughter'] ?? const [],
      'notes': r['notes'] ?? const [],
      'flags': r['flags'] ?? const [],
      'donors': ((r['donors'] as List?) ?? const [])
          .map((d) => (d as Map)['name'])
          .toList(),
    };
