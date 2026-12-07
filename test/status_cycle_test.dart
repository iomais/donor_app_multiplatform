import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

void main() {
  testWidgets('status chip cycles الكل -> معتمد -> مراجعة -> مرفوع -> محذوف -> الكل', (tester) async {
    final dir = Directory('/tmp/status_cycle_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);

    await tester.pumpWidget(MaterialApp(
      home: Scaffold(
        body: RecordsTab(onEdit: (_, __) {}, onUploadSelected: (_) {}),
      ),
    ));
    await tester.pump();

    // زر واحد بس للحالة + زر النوع = 2
    expect(find.byType(ChoiceChip), findsNothing);
    expect(find.text('الحالة: الكل'), findsOneWidget);
    expect(find.text('الوضع: الكل'), findsOneWidget);

    const expected = ['معتمد', 'مراجعة', 'مرفوع', 'محذوف', 'الكل'];
    for (final s in expected) {
      await tester.tap(find.textContaining('الحالة: '));
      await tester.pump();
      expect(find.text('الحالة: $s'), findsOneWidget,
          reason: 'after tap expected $s');
    }
  });
}
