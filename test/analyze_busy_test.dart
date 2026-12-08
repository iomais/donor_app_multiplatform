import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

void main() {
  testWidgets('زرار تحليل بيدخل حالة انتظار قبل ما التحليل يبدأ', (tester) async {
    final dir = Directory('/tmp/busy_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    ensureOptionsFile();
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
          textDirection: TextDirection.rtl,
          child: Scaffold(body: HomeTab(onSaved: () {}))),
    ));
    await tester.enterText(find.byType(TextField).last, 'خروف صدقة عن\nمحمد أحمد علي');
    await tester.tap(find.byIcon(Icons.play_arrow));
    // إطار واحد بس: لازم الزرار يبقى مقفول ومؤشر الانتظار ظاهر
    await tester.pump();
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    final btn = tester.widget<FilledButton>(find.bySubtype<FilledButton>());
    expect(btn.onPressed, isNull, reason: 'الزرار لازم يتقفل وهو بيحلل');
    // وبعد ما يخلص: المؤشر يختفي والنتايج تظهر
    // التحليل في isolate، فبنستناه في زمن حقيقي قبل ما نستقر على الواجهة.
    await tester.runAsync(
        () => Future.delayed(const Duration(milliseconds: 1200)));
    await tester.pumpAndSettle();
    expect(find.byType(CircularProgressIndicator), findsNothing);
    expect(find.text('اعتماد'), findsWidgets);
  });
}
