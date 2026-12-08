import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

Future<void> _run(WidgetTester tester, String msg, String tag) async {
  tester.view.physicalSize = const Size(420, 900);
  tester.view.devicePixelRatio = 1.0;
  addTearDown(tester.view.reset);
  final dir = Directory('/tmp/v912_$tag');
  if (dir.existsSync()) dir.deleteSync(recursive: true);
  dir.createSync(recursive: true);
  setAppDir(dir.path);
  await tester.pumpWidget(MaterialApp(
    home: Directionality(
        textDirection: TextDirection.rtl,
        child: Scaffold(body: HomeTab(onSaved: () {}))),
  ));
  await tester.enterText(find.byType(TextField).last, msg);
  await tester.tap(find.byIcon(Icons.play_arrow));
  // التحليل في isolate: بنستناه في زمن حقيقي الأول.
  await tester.runAsync(
      () => Future.delayed(const Duration(milliseconds: 1200)));
  await tester.pumpAndSettle();
  expect(find.text('اعتماد'), findsOneWidget);
  await expectLater(
      find.byType(MaterialApp), matchesGoldenFile('prepare_v912_$tag.png'));
}

void main() {
  setUpAll(loadFonts);
  testWidgets('v912 masq', (tester) async {
    await _run(
        tester,
        "[10:00, 03/12/2026] أ: مؤسسة أمة_واحدة\n1️⃣ خروف عقيقة بالاطعام عن\nمِسْك سمير عزت أبو العاطي",
        'a');
    expect(find.textContaining('مِسْك سمير عزت أبو العاطي'), findsWidgets);
    expect(find.textContaining('النية'), findsNothing);
    final rec = parseAll(
            "[10:00, 03/12/2026] أ: مؤسسة أمة_واحدة\n1️⃣ خروف عقيقة بالاطعام عن\nمِسْك سمير عزت أبو العاطي",
            startNo: 1)
        .$1
        .last;
    expect(str_(rec['intention']), '');
    final dn = (rec['donors'] as List).first as Map;
    expect(str_(dn['name']), 'مِسْك سمير عزت أبو العاطي');
  });
  testWidgets('v912 tia', (tester) async {
    await _run(
        tester,
        "[10:00, 03/12/2026] أ: مؤسسة أمة_واحدة\n1️⃣ خروف عقيقة بالاطعام عن\nطفله (تِيَا عوض أبو شلبي)\nوالدعاء لها بالشفاء فهي مولودة بثقب في القلب",
        'b');
    expect(find.textContaining('تِيَا عوض أبو شلبي'), findsWidgets);
    expect(find.textContaining('الطفلة'), findsWidgets);
    expect(find.textContaining('بنية الشفاء'), findsWidgets);
    final rec = parseAll(
            "[10:00, 03/12/2026] أ: مؤسسة أمة_واحدة\n1️⃣ خروف عقيقة بالاطعام عن\nطفله (تِيَا عوض أبو شلبي)\nوالدعاء لها بالشفاء فهي مولودة بثقب في القلب",
            startNo: 1)
        .$1
        .last;
    expect(str_(rec['intention']), 'الشفاء');
    expect((rec['notes'] as List).join(' '), contains('مولودة بثقب في القلب'));
    final dn = (rec['donors'] as List).first as Map;
    expect(str_(dn['title2']), 'الطفلة');
    expect(str_(dn['name']), 'تِيَا عوض أبو شلبي');
  });
}
