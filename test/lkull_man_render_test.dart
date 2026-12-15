import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

/// النص اللي أكده: نية = أول نيتين بترتيب الرسالة، والباقي دعاء في الملاحظات،
/// ومفيش تنبيه مراجعة.
const _msg =
    "مؤسسة أمة_واحدة بالتعاون مع فريق ومما رزقناهم ينفقون \n\n1️⃣ خروف صدقة بالاطعام بنية الشفاء و العافية شفاء لا يغادر سقما و الحفظ من كل سوء لكل من : \n\n/ نجاة ابو النور أمين \n/ رنا رضا صالح \n\nوالدعاء لهما كثيرا";

const _note = "شفاء لا يغادر سقما والحفظ من كل سوء، والدعاء لهما كثيرا";

void main() {
  setUpAll(() {
    loadFonts();
    final dir = Directory('/tmp/lkull_man_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
  });

  test('الكور بيطلع نفس النص اللي أكده', () {
    final (recs, ignored) = parseAll(_msg);
    expect(ignored, 0);
    expect(recs.length, 1, reason: 'لازم سجل واحد');
    final r = recs.first;
    expect(r['intention'], 'الشفاء والعافية');
    expect((r['notes'] as List).cast<String>(), [_note]);
    expect(((r['flags'] as List?) ?? const []).cast<String>(), isEmpty);
    expect(titleSentence(r), 'خروف صدقة بالاطعام بنية الشفاء والعافية عن كلا من:');
    final donors = <String>[
      for (var i = 0; i < (r['donors'] as List).length; i++)
        donorLine(Map<String, dynamic>.from((r['donors'] as List)[i] as Map), i == 0),
    ];
    expect(donors, ['نجاة ابو النور أمين', 'رنا رضا صالح']);
    // زي ما الواجهة بتعمل: الملاحظات بتتحول body_text مفصولة بسطر جديد
    final rec = Map<String, dynamic>.from(r);
    rec['body_text'] = ((rec['notes'] as List?) ?? const []).cast<String>().join('\n');
    expect(notesLines(rec), [_note]);
  });

  testWidgets('الكارت بيعرض نفس السطر', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final dir = Directory('/tmp/lkull_man_home2');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
          textDirection: TextDirection.rtl,
          child: Scaffold(body: HomeTab(onSaved: () {}))),
    ));
    await tester.enterText(find.byType(TextField).last, _msg);
    await tester.tap(find.byIcon(Icons.play_arrow));
    await tester.runAsync(
        () => Future.delayed(const Duration(milliseconds: 1200)));
    await tester.pumpAndSettle();
    expect(find.text('اعتماد'), findsOneWidget);
    expect(find.textContaining('الشفاء والعافية', findRichText: true), findsWidgets);
    expect(find.text('نجاة ابو النور أمين'), findsWidgets);
    expect(find.text('رنا رضا صالح'), findsWidgets);
    expect(find.textContaining('⚠', findRichText: true), findsNothing);
  });
}
