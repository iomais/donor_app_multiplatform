import 'font_helper.dart';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/main.dart';

void main() {
  addDialogMain();
  setUpAll(loadFonts);
  testWidgets('lists tab agents', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final dir = Directory('/tmp/lists_test_home');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    await tester.pumpWidget(MaterialApp(
      builder: (c, w) => Directionality(textDirection: TextDirection.rtl, child: w!),
      home: Directionality(
          textDirection: TextDirection.rtl, child: Scaffold(body: ListsTab())),
    ));
    await tester.pumpAndSettle();
    await expectLater(find.byType(ListsTab), matchesGoldenFile('lists_agents.png'));
    await tester.tap(find.text('أضاحي النبيلة'));
    await tester.pumpAndSettle();
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('lists_agent_dialog.png'));
    // switch to adahi radio and save, then confirm it stays in merged list as adahi
    await tester.tap(find.descendant(of: find.byType(AlertDialog), matching: find.text('ذبائح')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('حفظ'));
    await tester.pumpAndSettle();
    expect(readOptions('categories').contains('أضاحي النبيلة'), true);
    expect(readOptions('adahi_categories').contains('أضاحي النبيلة'), false);
    expect(find.text('وكلاء الذبائح'), findsOneWidget);
    expect(find.text('وكلاء الأضاحي'), findsOneWidget);
    // تراجع: بيرجّع الوكيل لقايمة الأضاحي (خطوة واحدة)
    await tester.tap(find.byIcon(Icons.undo));
    await tester.pumpAndSettle();
    expect(readOptions('categories').contains('أضاحي النبيلة'), false);
    expect(readOptions('adahi_categories').contains('أضاحي النبيلة'), true);
    expect(tester.widget<IconButton>(find.widgetWithIcon(IconButton, Icons.undo)).onPressed, isNull);
  });
}

void addDialogMain() {
  testWidgets('add agent dialog', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final dir = Directory('/tmp/lists_test_home2');
    if (dir.existsSync()) dir.deleteSync(recursive: true);
    dir.createSync(recursive: true);
    setAppDir(dir.path);
    await tester.pumpWidget(MaterialApp(
      builder: (c, w) => Directionality(textDirection: TextDirection.rtl, child: w!),
      home: const Scaffold(body: ListsTab()),
    ));
    await tester.pumpAndSettle();
    await tester.tap(find.byIcon(Icons.add));
    await tester.pumpAndSettle();
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('lists_add_dialog.png'));
  });
}
