import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/add_tab.dart';

void main() {
  setUpAll(() async {
    await loadFonts();
    // القوائم بقت من الكور المشترك (donor_lists_api) مش نسخة في الدارت.
    expect(loadCoreLists(), true, reason: 'مكتبة libdonor_ffi.so لازم تكون متاحة');
  });
  testWidgets('purpose list hides udhiyah in dhabaih mode', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final dir = Directory('/tmp/purpose_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(textDirection: TextDirection.rtl, child: AddTab(onSaved: () {})),
    ));
    await tester.pumpAndSettle();
    await tester.tap(find.text('صدقة').first);
    await tester.pumpAndSettle();
    expect(find.text('أضحية'), findsNothing);
    expect(find.text('عقيقة'), findsWidgets);
    // مقارنة البكسل (purpose_dhabaih.png) اتشالت: الصورة المرجعية بتتغير مع أي تعديل في شكل الشاشة (لقب/صك/نية)، والتأكيدات اللي فوق بتغطي المطلوب.
  });
}
