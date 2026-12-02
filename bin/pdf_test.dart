import 'dart:typed_data';
import 'dart:io';
import '../lib/pdf_builder.dart';

void main() async {
  final b = await DonorPdfBuilder.create((name) async =>
      ByteData.sublistView(File('assets/fonts/$name').readAsBytesSync()));
  // سجل 1: متبرع واحد قصير (المفروض landscape متلفلف)
  b.addRecord({
    'category': 'ذبائح امه واحده', 'coop': '', 'quantity': '1',
    'animal': 'خروف', 'purpose': 'صدقة', 'intention': '',
    'title1': '', 'code': 'XW-2511-AB12',
    'donors': [
      {'sook': '', 'title1': '', 'title2': 'الحاج', 'name': 'أحمد محمد علي', 'gender': 'ذكر'}
    ],
    'body_text': '', 'timestamp': '2026-11-30T10:00:00',
  });
  // سجل 2: متبرعين + ملاحظات (portrait)
  b.addRecord({
    'category': 'ذبائح امه واحده', 'coop': 'قوافل الخير', 'quantity': '2',
    'animal': 'خروف', 'purpose': 'عقيقة', 'intention': 'الشكر لله',
    'title1': 'المغفور له', 'code': 'XW-2511-CD34',
    'donors': [
      {'sook': '1', 'title1': '', 'title2': 'الحاج', 'name': 'محمد السيد أحمد', 'gender': 'ذكر'},
      {'sook': '2', 'title1': 'المغفور لها', 'title2': 'الحاجة', 'name': 'فاطمة الزهراء محمد', 'gender': 'أنثى'},
    ],
    'body_text': 'اللهم تقبل منا إنك أنت السميع العليم\nاللهم اشف والدته شفاء عاجلا',
    'timestamp': '2026-11-30T11:00:00',
  });
  // سجل 3: نور البخاري (اسم مؤسسة مختلف + تشكيل)
  b.addRecord({
    'category': 'ذبائح نور البخاري', 'coop': '', 'quantity': '1',
    'animal': 'بقرة', 'purpose': 'نذر', 'intention': '',
    'title1': '', 'code': 'NB-2511-EF56',
    'donors': [
      {'sook': '', 'title1': '', 'title2': '', 'name': 'سعاد عبد الرحمن', 'gender': 'أنثى'}
    ],
    'body_text': '', 'timestamp': '2026-11-30T12:00:00',
  });
  final bytes = await b.save();
  File('/tmp/dart_test.pdf').writeAsBytesSync(bytes);
  print('warnings: ${b.warnings}');
  print('wrote /tmp/dart_test.pdf ${bytes.length}');
}
