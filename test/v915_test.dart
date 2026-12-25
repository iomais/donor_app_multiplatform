import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

Map<String, dynamic> rec(String code, String purpose, {String animal = "خروف"}) => {
      "category": "ذبائح امه واحده",
      "coop": "",
      "quantity": "1",
      "animal": animal,
      "purpose": purpose,
      "intention": "",
      "title": "",
      "donors": [
        {"sook": "1", "profession": "", "name": "أحمد $code", "gender": "ذكر"}
      ],
      "body_text": "",
      "timestamp": "2026-12-02T09:00:00",
      "code": code,
      "status": "معتمد",
      "uploaded": false,
    };

String today() {
  final n = DateTime.now();
  return "${n.day.toString().padLeft(2, '0')}${n.month.toString().padLeft(2, '0')}";
}

void main() {
  setUpAll(loadFonts);

  test('monthly per-agent counter, import continues, arafa', () {
    final d = Directory('/tmp/v915_home');
    if (d.existsSync()) d.deleteSync(recursive: true);
    d.createSync(recursive: true);
    setAppDir(d.path);
    ensureOptionsFile();
    final mm = today().substring(2);
    expect(currentSerial("UW"), 0);
    // أكواد من أيام تانية في نفس الشهر بتتحسب للوكيل ده بس
    final taken = {"UW-01$mm-01", "UW-02$mm-02", "UA-01$mm-05"};
    final c1 = makeCode(rec("x", "صدقة"), taken);
    expect(c1.endsWith("-${today()}-03"), isTrue, reason: c1);
    setSerialFloor("UW", 40);
    expect(currentSerial("UW"), 40);
    final c2 = makeCode(rec("x", "صدقة"), taken);
    expect(c2.endsWith("-${today()}-41"), isTrue, reason: c2);
    expect(currentSerial("UA"), 0);
    // استيراد: كود الملف بيتحفظ زي ما هو (مفيش توليد ولا كتابة)
    final existing = [rec("UW-${today()}-41", "صدقة")];
    final fresh = [rec("OLD-1", "صدقة"), rec("OLD-2", "أضحية"), rec("", "صدقة")];
    assignImportCodes(existing, fresh);
    expect(fresh[0]["code"], "OLD-1");
    expect(fresh[1]["code"], "OLD-2");
    // اللي من غير كود بس هو اللي بياخد كود جديد من العداد
    expect(fresh[2]["code"], "UW-${today()}-42");
    // عرفة
    final ar = rec("z", "صدقة");
    ar["category"] = "ذبائح يوم عرفه";
    final ca = makeCode(ar, {});
    expect(ca.startsWith("عرفة-${today()}-"), isTrue, reason: ca);
    final ca2 = makeCode(ar, {"عرفة-01$mm-01", "عرفة-02$mm-02"});
    expect(ca2.endsWith("-03"), isTrue, reason: ca2);
  });

  testWidgets('prepare counter box + records type filter + count', (tester) async {
    final dir = Directory('/tmp/v914_home2');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    ensureOptionsFile();
    setSerialFloor("UW", 7);
    tester.view.physicalSize = const Size(420, 700);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
          textDirection: TextDirection.rtl,
          child: Scaffold(body: HomeTab(onSaved: () {}))),
    ));
    await tester.pumpAndSettle();
    expect(find.textContaining('العداد'), findsNothing);
    expect(find.byType(TextField), findsOneWidget);
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('v916_prepare.png'));

    saveJson([rec("c1", "صدقة"), rec("c2", "أضحية"), rec("c3", "عقيقة")]);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
          textDirection: TextDirection.rtl,
          child: Scaffold(
              body: RecordsTab(onEdit: (_, __) {}, onUploadSelected: (_) {}))),
    ));
    await tester.pumpAndSettle();
    expect(find.byType(Card), findsNWidgets(3));
    await tester.tap(find.textContaining('الوضع: الكل'));
    await tester.pumpAndSettle();
    expect(find.textContaining('الوضع: ذبائح'), findsOneWidget);
    expect(find.byType(Card), findsNWidgets(2));
    // تحديد اتنين -> (2)
    final g1 = await tester.startGesture(tester.getCenter(find.byType(Card).at(0)));
    await tester.pump(const Duration(milliseconds: 600));
    await g1.up();
    await tester.pumpAndSettle();
    await tester.tap(find.byType(Card).at(1));
    await tester.pumpAndSettle();
    expect(find.text('انتقال بالمحدد إلى تبويب رفع (2)'), findsOneWidget);
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('v915_records.png'));
    await tester.tap(find.textContaining('الوضع: ذبائح'));
    await tester.pumpAndSettle();
    expect(find.textContaining('الوضع: أضاحي'), findsOneWidget);
    expect(find.byType(Card), findsNWidgets(1));
    await tester.tap(find.textContaining('الوضع: أضاحي'));
    await tester.pumpAndSettle();
    expect(find.textContaining('الوضع: الكل'), findsOneWidget);
    expect(find.byType(Card), findsNWidgets(3));
  });
}
