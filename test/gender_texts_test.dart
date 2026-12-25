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
        {"name": "عبدالغنى عشرى - بنية الشفاء", "title": "", "profession": "", "gender": "ذكر", "hint": "ذكر"},
        {"name": "السعيد عشرى - رحمه الله", "title": "", "profession": "", "gender": "", "hint": ""},
        {"name": "رسميه ماضى - رحمه الله", "title": "", "profession": "", "gender": "", "hint": ""},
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
  _animalFilterTests();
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
    // اللقب بقى على مستوى السجل (title)، والتمييز على المتبرع (profession).
    final rec = <String, dynamic>{"title": "المغفور له بإذن الله"};
    final d = <String, dynamic>{
      "name": "سعاد على - رحمه الله",
      "profession": "الحاج",
      "gender": "ذكر",
    };
    applyDonorGenderTexts(d, "أنثى", rec);
    expect(d["name"], "سعاد على - رحمها الله");
    expect(rec["title"], "المغفور لها بإذن الله");
    expect(d["profession"], "الحاجة");
  });

  test('الاسم اللي ملهوش لاحقة ترحم ما يتلمسش', () {
    final d = <String, dynamic>{"name": "عبدالغنى عشرى - بنية الشفاء", "profession": ""};
    applyDonorGenderTexts(d, "أنثى");
    expect(d["name"], "عبدالغنى عشرى - بنية الشفاء");
  });

  test('الجمع «رحمهم الله» بيفضل زي ما هو (مش مفرد)', () {
    final d = <String, dynamic>{"name": "أحمد ومحمود - رحمهم الله", "profession": ""};
    applyDonorGenderTexts(d, "أنثى");
    expect(d["name"], "أحمد ومحمود - رحمهم الله");
  });
}

// فلتر كروت الحيوانات في تبويب السجل
void _animalFilterTests() {
  Map<String, dynamic> r(String animal, {int qty = 1, String purpose = 'صدقة', String status = 'معتمد'}) =>
      <String, dynamic>{'animal': animal, 'quantity': '$qty', 'purpose': purpose, 'status': status, 'code': '$animal-$qty-$purpose'};

  final recs = <Map<String, dynamic>>[
    r('خروف', qty: 2),
    r('خروف', qty: 1),
    r('ماعز', qty: 3),
    r('بقرة', qty: 1),
    r('خروف', qty: 4, purpose: 'أضحية'),
  ];

  Map<String, int> totals(List<Map<String, dynamic>> list) {
    final t = {'خروف': 0, 'ماعز': 0, 'بقرة': 0};
    for (final x in list) {
      final a = str_(x['animal']);
      if (t.containsKey(a)) t[a] = t[a]! + pyInt(x['quantity']);
    }
    return t;
  }

  test('مفيش كارت مختار = كل السجلات', () {
    final v = filterRecords(recs);
    expect(v.length, 5);
    expect(totals(v), {'خروف': 7, 'ماعز': 3, 'بقرة': 1});
  });

  test('كارت واحد بيعزل نوعه والأرقام بتتبع الفلتر', () {
    final v = filterRecords(recs, animals: {'ماعز'});
    expect(v.length, 1);
    expect(totals(v), {'خروف': 0, 'ماعز': 3, 'بقرة': 0});
  });

  test('أكتر من كارت = الأنواع دي مع بعض', () {
    final v = filterRecords(recs, animals: {'خروف', 'بقرة'});
    expect(v.length, 4);
    expect(totals(v), {'خروف': 7, 'ماعز': 0, 'بقرة': 1});
  });

  test('الفلتر بيتجمع مع فلتر الوضع والحالة', () {
    final v = filterRecords(recs, animals: {'خروف'}, typeFilter: 1); // ذبائح بس
    expect(v.length, 2);
    expect(totals(v), {'خروف': 3, 'ماعز': 0, 'بقرة': 0});
  });
}
