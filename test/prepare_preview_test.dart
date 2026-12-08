import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

void main() {
  setUpAll(loadFonts);
  testWidgets('prepare approval card', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final dir = Directory('/tmp/prep_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(textDirection: TextDirection.rtl, child: Scaffold(body: HomeTab(onSaved: () {}))),
    ));
    await tester.enterText(find.byType(TextField).last, "[10:00, 03/12/2026] أ: ذبائح امه واحده\nخروف صدقة بنية الشفاء عن\nمحمد أحمد علي\nمحمود حسن علي");
    await tester.tap(find.byIcon(Icons.play_arrow));
    // التحليل بيحصل في isolate، فبنستناه في زمن حقيقي قبل ما نستقر على الواجهة.
    await tester.runAsync(
        () => Future.delayed(const Duration(milliseconds: 1200)));
    await tester.pumpAndSettle();
    expect(find.text('اعتماد'), findsOneWidget);
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('prepare_card.png'));
  });
}
