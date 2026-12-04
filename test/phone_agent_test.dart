import 'dart:io';
import 'package:flutter_test/flutter_test.dart';
import 'package:donor_app/engine/engine.dart';

String cat(String hdr) {
  final r = parseAll("[10:00, 03/12/2026] أ: $hdr\n1️⃣ خروف صدقة بالاطعام عن\nمحمد أحمد علي", startNo: 1).$1.last;
  return "${r['category']}|${r['coop']}|${formatRecord(r)}";
}

void main() {
  test('phone in header selects agent', () {
    final d = Directory('/tmp/phone_agent_home');
    if (d.existsSync()) d.deleteSync(recursive: true);
    d.createSync(recursive: true);
    setAppDir(d.path);
    ensureOptionsFile();
    writeAgentSettings("وكيل تجريبي", {
      "code_letter": "TT",
      "phones": ["0122 333 4444", "+20 100 555 6666"],
      "default_coop": "",
    });
    for (final h in ["01223334444", "+201223334444", "0020 122 333 4444", "٠١٠٠٥٥٥٦٦٦٦"]) {
      final out = cat(h);
      expect(out.startsWith("وكيل تجريبي|"), isTrue, reason: h + " -> " + out);
      expect(out.contains("3334444"), isFalse, reason: 'number stripped: $h');
      expect(out.contains("5556666"), isFalse);
    }
    // رقم غير مربوط
    final u = cat("01299998888");
    expect(u.startsWith("وكيل تجريبي"), isFalse);
    expect(u.contains("99998888"), isFalse);
    // القاعدة الثابتة
    final e = cat("01096795555");
    expect(e.startsWith("ذبائح ش/ايهاب|"), isTrue, reason: e);
  });
}
