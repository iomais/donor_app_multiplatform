import 'package:bidi/bidi.dart';
void main() {
  final v = logicalToVisual('مؤسسة أمة واحدة 010');
  final s = String.fromCharCodes(v);
  print(s);
  print(v.map((c) => c.toRadixString(16)).take(8).toList());
}
