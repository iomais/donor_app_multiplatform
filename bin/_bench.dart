import 'dart:io';
import 'package:donor_app/engine/engine.dart';
void main(List<String> a) {
  setAppDir('/tmp/oracle_home');
  final text = File(a[0]).readAsStringSync();
  for (final mode in ['dart','rust']) {
    initEngine(preferRust: mode=='rust');
    parseAll(text); // warm
    final sw = Stopwatch()..start();
    final res = parseAll(text, startNo: 1);
    sw.stop();
    print('$mode engine=${activeEngine} ms=${sw.elapsedMilliseconds} records=${res.$1.length} chars=${text.length}');
  }
}
