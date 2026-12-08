import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

void main() {
  setUpAll(loadFonts);
  testWidgets('v913 phone agent', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final dir = Directory('/tmp/v913_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    ensureOptionsFile();
    writeAgentSettings("وكيل تجريبي", {"code_letter": "TT", "phones": ["0122 333 4444"], "default_coop": ""});
    await tester.pumpWidget(MaterialApp(
      home: Directionality(textDirection: TextDirection.rtl, child: Scaffold(body: HomeTab(onSaved: () {}))),
    ));
    await tester.enterText(find.byType(TextField).last, "[10:00, 03/12/2026] أ: +20 122 333 4444\n1️⃣ خروف صدقة بالاطعام عن\nمحمد أحمد علي");
    await tester.tap(find.byIcon(Icons.play_arrow));
    // التحليل بيحصل في isolate، فبنستناه في زمن حقيقي قبل ما نستقر على الواجهة.
    await tester.runAsync(
        () => Future.delayed(const Duration(milliseconds: 1200)));
    await tester.pumpAndSettle();
    expect(find.text('اعتماد'), findsOneWidget);
    expect(find.textContaining('وكيل تجريبي'), findsWidgets);
    expect(find.textContaining('3334444'), findsNothing);
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('prepare_v913.png'));
  });
}
