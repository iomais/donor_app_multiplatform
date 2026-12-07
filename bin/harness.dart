import 'dart:convert';
import 'dart:io';
import 'package:donor_app/engine/engine.dart';

void main(List<String> args) {
  setAppDir('/tmp/oracle_home');
  final useDart = args.contains('--dart');
  initEngine(preferRust: !useDart);
  final text = File(args[0]).readAsStringSync();
  final res = parseAll(text, startNo: 1);
  Map<String, dynamic> clean(Map<String, dynamic> r) {
    final rr = Map<String, dynamic>.from(r);
    rr['donors'] = [
      for (final d in (r['donors'] as List).cast<Map<String, dynamic>>())
        (Map<String, dynamic>.from(d)..removeWhere((k, v) => k.startsWith('_')))
    ];
    return rr;
  }

  final out = {
    'engine': activeEngine,
    'records': [for (final r in res.$1) clean(r)],
    'ignored': res.$2,
    'formatted': [
      for (final r in res.$1)
        formatRecord(Map<String, dynamic>.from(r)..['no'] = '-')
    ],
    'excluded': [for (final r in EXCLUDED) clean(r)],
  };
  stdout.writeln(const JsonEncoder.withIndent(' ').convert(out));
}
