import 'font_helper.dart';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

Map<String, dynamic> rec(String code, String animal, String qty) => {
      "category": "اختبار",
      "coop": "",
      "quantity": qty,
      "animal": animal,
      "purpose": "صدقة",
      "intention": "",
      "title": "الحاج",
      "donors": [
        {"sook": "1", "profession": "عائلة", "name": "أحمد", "gender": "m"}
      ],
      "body_text": "",
      "timestamp": "2026-12-02T09:00:00",
      "code": code,
      "status": "معتمد",
      "uploaded": false,
    };

void main() {
  setUpAll(loadFonts);
  testWidgets('v912 adjacent selection', (tester) async {
    final dir = Directory('/tmp/v912_adj_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    saveJson([
      rec("c1", "خروف", "1"),
      rec("c2", "ماعز", "2"),
      rec("c3", "بقرة", "1"),
    ]);
    tester.view.physicalSize = const Size(420, 700);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
        textDirection: TextDirection.rtl,
        child: Scaffold(
          body: RecordsTab(onEdit: (_, __) {}, onUploadSelected: (_) {}),
        ),
      ),
    ));
    await tester.pumpAndSettle();
    for (final i in [0, 1]) {
      final g = await tester.startGesture(tester.getCenter(find.byType(Card).at(i)));
      await tester.pump(const Duration(milliseconds: 600));
      await g.up();
      await tester.pumpAndSettle();
    }
    await expectLater(
        find.byType(RecordsTab), matchesGoldenFile('v912_adjacent.png'));
  });
}
