import 'font_helper.dart';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

Map<String, dynamic> rec(String code, String animal, String qty,
        {bool uploaded = false}) =>
    {
      "category": "اختبار",
      "coop": "",
      "quantity": qty,
      "animal": animal,
      "purpose": "صدقة",
      "intention": "",
      "title1": "الحاج",
      "donors": [
        {"sook": "1", "title2": "عائلة", "name": "أحمد", "gender": "m"}
      ],
      "body_text": "",
      "timestamp": "2026-12-02T09:00:00",
      "code": code,
      "status": uploaded ? "" : "معتمد",
      "uploaded": uploaded,
    };

void main() {
  setUpAll(loadFonts);
  testWidgets('records tab selection', (tester) async {
    final dir = Directory('/tmp/records_test_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    saveJson([
      rec("c1", "خروف", "1"),
      rec("c2", "ماعز", "2"),
      rec("c3", "بقرة", "1"),
    ]);
    tester.view.physicalSize = const Size(420, 1000);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    List<int>? sent;
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
        textDirection: TextDirection.rtl,
        child: Scaffold(
          body: RecordsTab(
            onEdit: (_, __) {},
            onUploadSelected: (nums) => sent = nums,
          ),
        ),
      ),
    ));
    await tester.pumpAndSettle();
    // nothing selected: totals for all records, no upload button,
    // checkboxes hidden (selection mode not entered yet)
    expect(find.text('رفع المحدد (1)'), findsNothing);
    expect(find.byType(Checkbox), findsNothing);
    await expectLater(
        find.byType(RecordsTab), matchesGoldenFile('records_none.png'));
    // select the newest record (first displayed = c3, بقرة)
    await tester.tap(find.byType(ListTile).first);
    await tester.pumpAndSettle();
    expect(find.text('رفع المحدد (1)'), findsOneWidget);
    // selection mode: checkboxes visible now
    expect(find.byType(Checkbox), findsNWidgets(3));
    await expectLater(
        find.byType(RecordsTab), matchesGoldenFile('records_selected.png'));
    // select the oldest too (c1) -> non-consecutive selection, numbers sorted
    await tester.tap(find.byType(ListTile).last);
    await tester.pumpAndSettle();
    expect(find.text('رفع المحدد (2)'), findsOneWidget);
    // tap upload-selected -> sends file-order numbers 1 and 3
    await tester.tap(find.text('رفع المحدد (2)'));
    await tester.pumpAndSettle();
    expect(sent, [1, 3]);
    // الإجماليات للمحدد: c3 بقرة 1 + c1 خروف 1, ماعز 0
    expect(find.text('البقر 1'), findsOneWidget);
    expect(find.text('الخراف 1'), findsOneWidget);
    expect(find.text('الماعز 0'), findsOneWidget);
    // فلتر "معتمد" اتشال، وكلمة "الحصر" مش موجودة
    expect(find.text('معتمد'), findsNothing);
    expect(find.textContaining('الحصر'), findsNothing);
  });
}
