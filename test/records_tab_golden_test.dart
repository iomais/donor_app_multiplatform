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
      "title": "الحاج",
      "donors": [
        {"sook": "1", "profession": "عائلة", "name": "أحمد", "gender": "m"}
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
    final r1 = rec("c1", "خروف", "1", uploaded: true);
    r1["coop"] = "مؤسسة الخير";
    r1["slaughter"] = [
      "ضروري يوم الجمعة",
      "ولد",
      "الذبح في دار الأيتام بالمنطقة الصناعية",
      "ورقتين منفصلتين"
    ];
    r1["code"] = "1203-OCC-8571-LONG-CODE-X";
    r1["body_text"] = "من دار المسنين";
    r1["donors"] = [
      {"sook": "1", "profession": "عائلة", "name": "أحمد", "gender": "m"},
      {"sook": "", "profession": "", "name": "محمد علي", "gender": "m"},
    ];
    r1["timestamp"] = "2026-12-03T09:00:00";
    final r2 = rec("c2", "ماعز", "2");
    r2["deleted"] = true;
    final r3 = rec("c3", "بقرة", "1");
    r3["status"] = "مراجعة";
    saveJson([r1, r2, r3]);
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
    expect(find.textContaining('انتقال بالمحدد إلى تبويب رفع'), findsNothing);
    expect(find.text('حذف المحدد من الموقع'), findsNothing);
    expect(find.byType(Checkbox), findsNothing);
    // ضغطة عادية ما تفعّلش التحديد
    await tester.tap(find.textContaining('c3'));
    await tester.pumpAndSettle();
    expect(find.textContaining('انتقال بالمحدد إلى تبويب رفع'), findsNothing);
    // المسافة 10px بالظبط على كل جنب من "|" (عدد | متعاون)
    final coopR = tester.getRect(find.text('مؤسسة الخير'));
    final barR = tester.getRect(find.text('|'));
    final cntR = tester.getRect(find.text('2 متبرع'));
    expect(cntR.left - barR.right, closeTo(10, 0.01));
    expect(barR.left - coopR.right, closeTo(10, 0.01));
    // (أ) الصندوق بيكبر مع النص  (ب،ج) الحالة والتاريخ في أقصى شمال الكارت
    final boxR = tester.getRect(find.textContaining('الذبح في دار الأيتام'));
    expect(boxR.height, greaterThan(30), reason: 'text wraps / box grows');
    final cardR = tester.getRect(find.byType(Card).last);
    final stR = tester.getRect(find.text('الحالة: مرفوع'));
    final dtR = tester.getRect(find.text('الخميس:٢٦/١٢/٣'));
    // التاريخ والحالة في أقصى شمال الكارت، والحالة تحت التاريخ
    expect(dtR.left - cardR.left, lessThanOrEqualTo(16),
        reason: 'date at far left');
    expect(stR.left - cardR.left, lessThanOrEqualTo(16),
        reason: 'status at far left');
    expect(stR.top, greaterThan(dtR.bottom + 20),
        reason: 'status at the bottom, not right under the date');
    expect(cardR.bottom - stR.bottom, lessThanOrEqualTo(16),
        reason: 'status in last row');
    // الأيقونات في أقصى الشمال، جنب بعض أفقيًا، ومتوسطة رأسيًا
    final btns = find.descendant(
        of: find.byType(Card).last, matching: find.byType(IconButton));
    expect(btns, findsNWidgets(2));
    final b1 = tester.getRect(btns.at(0));
    final b2 = tester.getRect(btns.at(1));
    final pairLeft = b1.left < b2.left ? b1.left : b2.left;
    expect(pairLeft - cardR.left, lessThanOrEqualTo(16),
        reason: 'icons at far left of card');
    expect((b1.center.dy - b2.center.dy).abs(), lessThan(1),
        reason: 'icons side by side on one row');
    expect(b1.overlaps(b2), isFalse, reason: 'not stacked');
    final leftBtn = b1.left < b2.left ? b1 : b2;
    final rightBtn = b1.left < b2.left ? b2 : b1;
    expect((rightBtn.left - leftBtn.right).abs(), lessThan(1),
        reason: 'icons adjacent horizontally');
    expect((b1.center.dy + b2.center.dy) / 2,
        closeTo(cardR.center.dy, 8), reason: 'icons vertically centered');
    // مفيش نص في الكارت بيتصادم مع الأيقونات
    for (final t in find
        .descendant(of: find.byType(Card).last, matching: find.byType(Text))
        .evaluate()) {
      final r = tester.getRect(find.byWidget(t.widget));
      expect(r.overlaps(b1) || r.overlaps(b2), isFalse,
          reason: 'text collides with icons: ${(t.widget as Text).data}');
    }
    // (18) السطر الأول سطر واحد
    final firstR = tester.getRect(find.textContaining('3: 1203-OCC-8571-LONG'));
    expect(firstR.height, lessThan(24), reason: 'one line');
    expect(find.text('الحالة: محذوف'), findsOneWidget);
    expect(find.text('الحالة: مرفوع'), findsOneWidget);
    expect(find.text('الحالة: مراجعة'), findsOneWidget);
    await expectLater(
        find.byType(RecordsTab), matchesGoldenFile('records_none.png'));
    // select the newest record (first displayed = c3, بقرة)
    final g = await tester.startGesture(tester.getCenter(find.textContaining('c3')));
    await tester.pump(const Duration(milliseconds: 300));
    expect(find.textContaining('انتقال بالمحدد إلى تبويب رفع'), findsNothing,
        reason: 'not selected before 500ms');
    await tester.pump(const Duration(milliseconds: 300));
    await g.up();
    await tester.pumpAndSettle();
    expect(find.textContaining('انتقال بالمحدد إلى تبويب رفع'), findsOneWidget);
    expect(find.byType(Checkbox), findsNothing, reason: 'no checkbox squares');
    await expectLater(
        find.byType(RecordsTab), matchesGoldenFile('records_selected.png'));
    // select the oldest too (c1) -> non-consecutive selection, numbers sorted
    await tester.tap(find.textContaining('1203-OCC-8571-LONG'));
    await tester.pumpAndSettle();
    expect(find.textContaining('انتقال بالمحدد إلى تبويب رفع'), findsOneWidget);
    // tap upload-selected -> sends file-order numbers 1 and 3
    await tester.tap(find.textContaining('انتقال بالمحدد إلى تبويب رفع'));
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
