import 'font_helper.dart';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/add_tab.dart';
import 'package:donor_app/engine/engine.dart';

Map<String, dynamic> rec(String code, String purpose) => {
      "category": "ذبائح امه واحده", "coop": "", "quantity": "1", "animal": "خروف",
      "purpose": purpose, "intention": "", "title": "",
      "donors": [{"sook": "1", "profession": "", "name": "أحمد", "gender": "ذكر"}],
      "body_text": "", "timestamp": "2026-12-02T09:00:00", "code": code,
      "status": "معتمد", "uploaded": false,
    };

void main() {
  setUpAll(loadFonts);
  testWidgets('prev/next switches mode toggle', (tester) async {
    final d = Directory('/tmp/v914_nav');
    if (d.existsSync()) d.deleteSync(recursive: true);
    d.createSync(recursive: true);
    setAppDir(d.path);
    ensureOptionsFile();
    saveJson([rec("a", "صدقة"), rec("b", "أضحية")]);
    tester.view.physicalSize = const Size(420, 1400);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(MaterialApp(
      home: Directionality(textDirection: TextDirection.rtl,
        child: Scaffold(body: AddTab(onSaved: () {}))),
    ));
    await tester.pumpAndSettle();
    final st = tester.state<AddTabState>(find.byType(AddTab));
    expect(st.modeForTest, kModeDhabaih);
    st.navForTest(-1); // آخر سجل = أضحية
    await tester.pumpAndSettle();
    expect(st.modeForTest, kModeAdahi);
    st.navForTest(-1); // السجل الأول = صدقة
    await tester.pumpAndSettle();
    expect(st.modeForTest, kModeDhabaih);
  });
}
