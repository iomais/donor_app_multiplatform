import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

void main() {
  setUpAll(() async {
    await loadFonts();
    // القوائم بقت من الكور المشترك (donor_lists_api) مش نسخة في الدارت.
    expect(loadCoreLists(), true, reason: 'مكتبة libdonor_ffi.so لازم تكون متاحة');
  });
  testWidgets('agent settings dialog has no counter field', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final dir = Directory('/tmp/v916_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    ensureOptionsFile();
    await tester.pumpWidget(MaterialApp(
      builder: (c, w) => Directionality(textDirection: TextDirection.rtl, child: w!),
      home: Directionality(
          textDirection: TextDirection.rtl, child: Scaffold(body: ListsTab())),
    ));
    await tester.pumpAndSettle();
    await tester.tap(find.text('أضاحي النبيلة'));
    await tester.pumpAndSettle();
    // العداد اتشال من واجهة الموبايل خلاص
    expect(find.byKey(const ValueKey('agentCounter')), findsNothing);
    expect(find.textContaining('عداد الشهر'), findsNothing);
    await tester.tap(find.text('حفظ'));
    await tester.pumpAndSettle();

    // والمنطق زي ما هو: التصفير الشهري جوه الكور، ورقم شهر قديم بيتجاهل
    File('${dir.path}/code_counters.json').writeAsStringSync(
        '{"serial_floor":{"ym":"202001","agents":{"KR":99}}}');
    expect(currentSerial('KR'), 0);
    setSerialFloor('KR', 17);
    expect(serialFloor('KR'), 17);
    expect(currentSerial('KR'), 17);
    expect(currentSerial('UW'), 0);
    final c = makeCode({"category": "أضاحي النبيلة", "purpose": "أضحية"}, {});
    expect(c.startsWith('KR-'), isTrue);
    expect(c.endsWith('-18'), isTrue, reason: c);
  });
}
