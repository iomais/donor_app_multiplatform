import 'dart:io';
import 'package:donor_app/engine/engine.dart';

Future<void> main() async {
  setAppDir('/tmp/oracle_home');
  final text = File('/tmp/parity/big.txt').readAsStringSync();
  initEngine(preferRust: true);
  print('engine=$activeEngine');
  final sync = parseAll(text, startNo: 1);
  final sw = Stopwatch()..start();
  final async1 = await parseAllAsync(text, startNo: 1);
  sw.stop();
  print('async ms=${sw.elapsedMilliseconds} records=${async1.$1.length}');
  print('same as sync: ${async1.$1.length == sync.$1.length && async1.$2 == sync.$2}');
  // ومحرك الدارت كمان
  initEngine(preferRust: false);
  final d1 = parseAll(text, startNo: 1);
  final d2 = await parseAllAsync(text, startNo: 1);
  print('dart async same as sync: ${d1.$1.length == d2.$1.length}');
}
