import 'dart:io';
import 'package:flutter/services.dart';

Future<void> loadFonts() async {
  for (final fam in ['sans', 'Roboto']) {
    final l = FontLoader(fam);
    for (final w in ['Regular', 'Medium', 'Bold']) {
      final f = File('assets/fonts/Tajawal-$w.ttf');
      if (!f.existsSync()) continue; // الخط مش مرفق مع التطبيق
      final b = await f.readAsBytes();
      l.addFont(Future.value(ByteData.view(b.buffer)));
    }
    await l.load();
  }
}
