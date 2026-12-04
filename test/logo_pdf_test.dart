import 'font_helper.dart';
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/pdf_builder.dart';
import 'package:donor_app/crop_screen.dart';

void main() {
  setUpAll(loadFonts);
  test('agent logo reaches the PDF', () async {
    final dir = Directory('/tmp/logo_home')..createSync(recursive: true);
    setAppDir(dir.path);
    const agent = 'ذبائح امه واحده';
    writeAgentSettings(agent, {'logo_path': '/tmp/logo_src.png', 'phones': ['01111111111'], 'use_custom': false});
    final rec = {
      'category': agent, 'coop': '', 'quantity': '1', 'animal': 'خروف', 'purpose': 'صدقة',
      'intention': '', 'title1': '', 'code': 'XW-1',
      'donors': [{'sook': '', 'title1': '', 'title2': '', 'name': 'اسم تجربة', 'gender': 'ذكر'}],
      'body_text': '', 'timestamp': '2026-12-03T10:00:00',
    };
    Future<void> make(Map<String, dynamic> r, String out) async {
      final b = await DonorPdfBuilder.create((n) async => ByteData.sublistView(File('assets/fonts/$n').readAsBytesSync()));
      b.addRecord(r);
      File(out).writeAsBytesSync(await b.save());
    }
    await make(rec, '/tmp/pdf_nologo.pdf');
    await make(applyAgentSettings(rec), '/tmp/pdf_logo.pdf');
    expect(applyAgentSettings(rec)['logo_override_path'], '/tmp/logo_src.png');
  });

  testWidgets('crop screen returns cropped png', (tester) async {
    tester.view.physicalSize = const Size(420, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    final bytes = File('/tmp/logo_src.png').readAsBytesSync();
    Uint8List? result;
    await tester.pumpWidget(MaterialApp(home: Builder(builder: (ctx) => Scaffold(
      body: TextButton(onPressed: () async { result = await CropScreen.open(ctx, bytes); }, child: const Text('open'))))));
    await tester.tap(find.text('open'));
    await tester.pump();
    await tester.runAsync(() => Future.delayed(const Duration(milliseconds: 500)));
    await tester.pumpAndSettle();
    await expectLater(find.byType(MaterialApp), matchesGoldenFile('crop_screen.png'));
    await tester.tap(find.text('تم'));
    await tester.runAsync(() => Future.delayed(const Duration(milliseconds: 800)));
    await tester.pumpAndSettle();
    expect(result, isNotNull);
    final codec = await tester.runAsync(() => ui.instantiateImageCodec(result!));
    final fi = await tester.runAsync(() => codec!.getNextFrame());
    print('CROPPED ${fi!.image.width}x${fi.image.height}');
    File('/tmp/cropped_out.png').writeAsBytesSync(result!);
  });
}
