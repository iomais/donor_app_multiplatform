import 'dart:io';
import 'dart:typed_data';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/pdf_builder.dart';

void main() {
  test('default + noor logos', () async {
    final dir = Directory('/tmp/logo_home2')..createSync(recursive: true);
    setAppDir(dir.path);
    Future<void> make(String cat, String out) async {
      final rec = {
        'category': cat, 'coop': '', 'quantity': '1', 'animal': 'خروف', 'purpose': 'صدقة',
        'intention': '', 'title1': '', 'code': 'XW-1',
        'donors': [{'sook': '', 'title1': '', 'title2': '', 'name': 'اسم تجربة', 'gender': 'ذكر'}],
        'body_text': '', 'timestamp': '2026-12-03T10:00:00',
      };
      final b = await DonorPdfBuilder.create((n) async => ByteData.sublistView(File('assets/fonts/$n').readAsBytesSync()));
      expect(b.logoImage, isNotNull);
      expect(b.noorLogoImage, isNotNull);
      b.addRecord(applyAgentSettings(rec));
      File(out).writeAsBytesSync(await b.save());
    }
    await make('ذبائح امه واحده', '/tmp/pdf_def.pdf');
    await make('ذبائح نور البخاري', '/tmp/pdf_noor.pdf');
  });
}
