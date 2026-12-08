// تحميل خطوط الـ PDF من أصول التطبيق (Flutter assets).
import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter/services.dart' show rootBundle;

import 'pdf_builder.dart';
import 'pdf_rust.dart';

Future<DonorPdfBuilder> loadPdfBuilder() => DonorPdfBuilder.create(
    (name) => rootBundle.load(pdfAssetPath(name)));

/// أسماء الخطوط زي ما كريت راست بيستقبلها (نفس أدوار pdf_builder.dart).
const Map<String, String> rustPdfFonts = {
  "ui": "SegoeUI-Bold.ttf",
  "org": "Tajawal-Bold.ttf",
  "coop": "Alexandria-Regular.ttf",
  "title": "Cairo-Black.ttf",
  "name": "NotoKufiArabic-Regular.ttf",
  "notes": "Changa-Regular.ttf",
};

/// اللوجوهات: الافتراضي ولوجو "أمه واحده".
const Map<String, String> rustPdfLogos = {
  "logo_default": "logo_default.jpg",
  "logo_noor": "logo_noor.jpg",
};

bool _rustReady = false;

/// يجهّز كريت راست مرة واحدة: يبعت له الخطوط واللوجوهات من أصول التطبيق.
/// بيرجّع null لو المكتبة مش موجودة أو خطوط ناقصة (وقتها بنرجع لباني دارت).
Future<RustPdf?> loadRustPdf() async {
  final pdf = RustPdf.tryLoad();
  if (pdf == null) return null;
  if (_rustReady) return pdf;
  try {
    for (final entry in rustPdfFonts.entries) {
      final data = await rootBundle.load(pdfAssetPath(entry.value));
      final bytes =
          data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);
      if (!pdf.setFont(entry.key, bytes)) return null;
    }
    try {
      final emoji = await rootBundle.load(pdfAssetPath("NotoEmoji-Regular.ttf"));
      pdf.setFont(
          "emoji", emoji.buffer.asUint8List(emoji.offsetInBytes, emoji.lengthInBytes));
    } catch (_) {
      // مفيش خط إيموجي: رمز الدعاء بيتشال زي سطح المكتب.
    }
    for (final entry in rustPdfLogos.entries) {
      try {
        final data = await rootBundle.load(pdfAssetPath(entry.value));
        pdf.setLogo(
            entry.key, data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes));
      } catch (_) {
        // من غير لوجو: نفس سلوك سطح المكتب لما الصورة مش موجودة.
      }
    }
    _rustReady = true;
    return pdf;
  } catch (_) {
    return null;
  }
}

/// الكريت بيقرا الدعاء من body_text، فلو السجل جاي بملاحظات بس بنكمّلها هنا.
List<Map<String, dynamic>> _withBodyText(List<Map<String, dynamic>> records) => [
      for (final record in records)
        if ((record["body_text"] as String?)?.trim().isNotEmpty ?? false)
          record
        else
          {
            ...record,
            "body_text": ((record["notes"] as List?) ?? const [])
                .map((e) => e.toString())
                .join("\n"),
          }
    ];

/// يطبع السجلات بكريت راست. null معناها إن الكريت مش متاح، فبنرجع لباني دارت.
Future<Uint8List?> renderWithRust(List<Map<String, dynamic>> records) async {
  if (records.isEmpty) return null;
  final pdf = await loadRustPdf();
  if (pdf == null) return null;
  final bytes = await renderJsonInIsolate(jsonEncode(_withBodyText(records)));
  return bytes;
}
