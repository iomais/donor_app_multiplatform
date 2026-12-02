import 'font_helper.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/add_tab.dart';
import 'package:donor_app/engine/engine.dart';

void main() {
  setUpAll(loadFonts);
  testWidgets('add tab mode switch animation', (tester) async {
    setAppDir('/tmp/oracle_home');
    tester.view.physicalSize = const Size(420, 1400);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(
        textDirection: TextDirection.rtl,
        child: Scaffold(body: AddTab(onSaved: () {})),
      ),
    ));
    await tester.pumpAndSettle();
    // ذبائح mode: no sook field
    await expectLater(find.byType(AddTab), matchesGoldenFile('add_tab_dhabaih.png'));
    // switch to أضاحي
    await tester.tap(find.text('أضاحي'));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 150));
    await expectLater(find.byType(AddTab), matchesGoldenFile('add_tab_mid.png'));
    await tester.pumpAndSettle();
    await expectLater(find.byType(AddTab), matchesGoldenFile('add_tab_adahi.png'));
  });
}
