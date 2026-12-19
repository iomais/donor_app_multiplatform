import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';
import 'package:flutter/material.dart';

// السجل UW-1912-01: عبدالغنى عشرى - بنية الشفاء / السعيد عشرى - رحمه الله / رسميه ماضى - رحمه الله
Map<String, dynamic> uwRecord() => <String, dynamic>{
      "category": "ذبائح امه واحده",
      "animal": "خروف",
      "purpose": "صدقة",
      "quantity": "1",
      "intention": "",
      "donors": <Map<String, dynamic>>[
        {"name": "عبدالغنى عشرى - بنية الشفاء", "title1": "", "title2": "", "gender": "ذكر", "hint": "ذكر"},
        {"name": "السعيد عشرى - رحمه الله", "title1": "", "title2": "", "gender": "", "hint": ""},
        {"name": "رسميه ماضى - رحمه الله", "title1": "", "title2": "", "gender": "", "hint": ""},
      ],
    };


void _liveCardTests() {
  testWidgets('كارت الاعتماد بيتعاد رسمه فورًا بعد اختيار النوع', (tester) async {
    final rec = uwRecord();
    late StateSetter flip;
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
        textDirection: TextDirection.rtl,
        child: Scaffold(
          body: StatefulBuilder(builder: (ctx, setSt) {
            flip = setSt;
            return SingleChildScrollView(child: Column(children: approvalCardLines(rec)));
          }),
        ),
      ),
    ));
    expect(find.text('رسميه ماضى - رحمه الله'), findsOneWidget);
    // زي ما نافذة النوع بتقفل وبترجّع الاختيار
    flip(() => applyDonorGenderTexts((rec["donors"] as List)[2] as Map<String, dynamic>, 'أنثى'));
    await tester.pump();
    expect(find.text('رسميه ماضى - رحمها الله'), findsOneWidget);
    expect(find.text('رسميه ماضى - رحمه الله'), findsNothing);
  });
}

void main() {
  _liveCardTests();
  test('كارت UW-1912-01: اختيار أنثى لرسميه بيغيّر الترحم في الكارت', () {
    final rec = uwRecord();
    final before = homeCardLines(rec);
    expect(before.contains("رسميه ماضى - رحمه الله"), isTrue, reason: "$before");

    // زي ما نافذة النوع في الاعتماد بتعمل
    applyDonorGenderTexts((rec["donors"] as List)[2] as Map<String, dynamic>, "أنثى");
    final after = homeCardLines(rec);

    expect(after.contains("رسميه ماضى - رحمها الله"), isTrue, reason: "$after");
    expect(after.contains("رسميه ماضى - رحمه الله"), isFalse, reason: "$after");
    // باقي السطور ما اتلمستش
    expect(after.contains("عبدالغنى عشرى - بنية الشفاء"), isTrue, reason: "$after");
    expect(after.contains("السعيد عشرى - رحمه الله"), isTrue, reason: "$after");
    // ونفس الحاجة في السجل المحفوظ نفسه
    expect(((rec["donors"] as List)[2] as Map)["name"], "رسميه ماضى - رحمها الله");
  });

  test('الرجوع لذكر بيرجّع «رحمه الله»', () {
    final rec = uwRecord();
    final d = (rec["donors"] as List)[2] as Map<String, dynamic>;
    applyDonorGenderTexts(d, "أنثى");
    applyDonorGenderTexts(d, "ذكر");
    expect(d["name"], "رسميه ماضى - رحمه الله");
  });

  test('اللقب الأول والتمييز بيتبعوا النوع', () {
    final d = <String, dynamic>{
      "name": "سعاد على - رحمه الله",
      "title1": "المغفور له بإذن الله",
      "title2": "الحاج",
      "gender": "ذكر",
    };
    applyDonorGenderTexts(d, "أنثى");
    expect(d["name"], "سعاد على - رحمها الله");
    expect(d["title1"], "المغفور لها بإذن الله");
    expect(d["title2"], "الحاجة");
  });

  test('الاسم اللي ملهوش لاحقة ترحم ما يتلمسش', () {
    final d = <String, dynamic>{"name": "عبدالغنى عشرى - بنية الشفاء", "title1": "", "title2": ""};
    applyDonorGenderTexts(d, "أنثى");
    expect(d["name"], "عبدالغنى عشرى - بنية الشفاء");
  });

  test('الجمع «رحمهم الله» بيفضل زي ما هو (مش مفرد)', () {
    final d = <String, dynamic>{"name": "أحمد ومحمود - رحمهم الله", "title1": "", "title2": ""};
    applyDonorGenderTexts(d, "أنثى");
    expect(d["name"], "أحمد ومحمود - رحمهم الله");
  });
}
