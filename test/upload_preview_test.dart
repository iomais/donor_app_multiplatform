import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/upload_tab.dart';

void main() {
  setUpAll(loadFonts);
  testWidgets('upload tab toolbar', (tester) async {
    final dir = Directory('/tmp/upload_test_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    saveJson([
      {
        "category": "ذبائح امه واحده",
        "coop": "امه واحده",
        "quantity": "1",
        "animal": "خروف",
        "purpose": "صدقة",
        "intention": "",
        "title": "الحاج",
        "donors": [
          {"sook": "1", "profession": "عائلة", "name": "أحمد", "gender": "m"}
        ],
        "body_text": "",
        "timestamp": "2026-12-03T09:00:00",
        "code": "Dec-UW/k2-1",
        "status": "معتمد",
        "uploaded": false,
      },
    ]);
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
          textDirection: TextDirection.rtl,
          child: UploadTab(onChanged: () {})),
    ));
    await tester.pumpAndSettle();
    expect(find.text('رفع'), findsOneWidget);
    await expectLater(
        find.byType(UploadTab), matchesGoldenFile('upload_tab.png'));
  });
}
