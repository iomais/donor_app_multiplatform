import 'font_helper.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/main.dart';

void main() {
  setUpAll(loadFonts);
  testWidgets('approval card layout', (tester) async {
    tester.view.physicalSize = const Size(420, 620);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final rec = <String, dynamic>{
      "category": "جمعية النور",
      "coop": "قوافل الخير",
      "quantity": "3",
      "animal": "خروف",
      "purpose": "صدقة",
      "intention": "الحج",
      "title": "الحاج",
      "donors": [
        {"sook": "1", "profession": "عائلة", "name": "أحمد", "gender": "ذكر"},
        {"sook": "2", "profession": "", "name": "سارة", "gender": "أنثى"},
      ],
    };
    final rec2 = <String, dynamic>{
      "category": "جمعية النور",
      "coop": "",
      "quantity": "1",
      "animal": "ماعز",
      "purpose": "نذر",
      "intention": "",
      "title": "",
      "donors": [
        {"sook": "", "profession": "", "name": "محمود", "gender": "ذكر"},
      ],
    };
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
        textDirection: TextDirection.rtl,
        child: Scaffold(
          body: Column(
            key: const Key('cards'),
            children: [
              Card(
                margin: const EdgeInsets.all(8),
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: approvalCardLines(rec),
                  ),
                ),
              ),
              Card(
                margin: const EdgeInsets.all(8),
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: approvalCardLines(rec2),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    ));
    await tester.pumpAndSettle();
    await expectLater(find.byKey(const Key('cards')),
        matchesGoldenFile('approval_card.png'));
    // الوكيل والمتعاون في سطر واحد بفاصل
    expect(find.text('جمعية النور'), findsNWidgets(2));
    expect(find.text('قوافل الخير'), findsOneWidget);
    // العدد كما هو مدخل + النوع (مسطّرين)، الغرض مسطّر وبالإطعام عادية،
    // بنية وعن ظاهرين بخط عادي، النية واللقب الأول مسطّرين
    expect(find.text('3 خروف'), findsOneWidget);
    final rich = tester.widgetList<Text>(find.byType(Text)).toList();
    TextSpan? spanOf(String marker) {
      for (final t in rich) {
        final sp = t.textSpan;
        if (sp is TextSpan && sp.toPlainText().contains(marker)) {
          return sp;
        }
      }
      return null;
    }
    TextSpan? spanOfExact(String marker) {
      for (final t in rich) {
        final sp = t.textSpan;
        if (sp is TextSpan && sp.toPlainText() == marker) return sp;
      }
      return null;
    }
    // الغرض: صدقة مسطّرة + بالإطعام عادية
    final pSpan = spanOfExact('صدقة بالإطعام');
    expect(pSpan, isNotNull);
    expect((pSpan!.children![0] as TextSpan).style?.decoration,
        TextDecoration.underline);
    expect((pSpan.children![1] as TextSpan).style?.decoration, isNull);
    final intSpan = spanOf('بنية الحج');
    expect(intSpan, isNotNull);
    final intKids = intSpan!.children!;
    expect((intKids[0] as TextSpan).style?.decoration, isNull); // بنية عادية
    expect((intKids[1] as TextSpan).style?.decoration,
        TextDecoration.underline); // النية مسطّرة
    final t1Span = spanOf('عن كلا من الحاج');
    expect(t1Span, isNotNull);
    final t1Kids = t1Span!.children!;
    expect((t1Kids[0] as TextSpan).style?.decoration, isNull); // عن عادية
    expect((t1Kids[1] as TextSpan).style?.decoration,
        TextDecoration.underline); // اللقب الأول مسطّر
    // المتبرعون: اللقب الثاني ملزوق بالسلاش
    expect(find.text('١ صك  عائلة/ أحمد'), findsOneWidget);
    expect(find.text('٢ صك  سارة'), findsOneWidget);
    // سجل بدون لقب أول ولا نية: "عن" تظهر دايما (عادية، لوحدها)
    expect(spanOfExact('عن'), isNotNull);
    // الغرض نذر: نذر مسطّرة + بالإطعام عادية
    final p2 = spanOfExact('نذر بالإطعام');
    expect(p2, isNotNull);
    expect((p2!.children![0] as TextSpan).style?.decoration,
        TextDecoration.underline);
    expect((p2.children![1] as TextSpan).style?.decoration, isNull);
  });
}
