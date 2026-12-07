// إنشاء ملف PDF للطباعة (صفحة لكل سجل) — منقول من PdfBuilder في donor_patched8.
// التنسيق (المقاسات والمسافات والأحجام والألوان ومربع الصكوك) مطابق لمخرَج fpdf2
// في سكربت البايثون.
// الخطوط: أول خط في كل سطر من إعدادات السكربت — Tajawal لاسم المؤسسة، Alexandria
// لسطر التعاون، Cairo Black لسطر الأضحية ورقم الصك، Noto Kufi Arabic للأسماء،
// Changa للملاحظات/الدعاء (هو المقصود بـ"Change" في السكربت)، Noto Emoji لرمز
// الدعاء، وSegoe UI Bold للكود وأرقام التواصل.
import 'dart:io';
import 'dart:math' as math;
import 'dart:typed_data';

import 'package:bidi/bidi.dart';
import 'package:pdf/pdf.dart';
import 'package:vector_math/vector_math_64.dart' show Matrix4;

import 'engine/engine.dart';

// ------------------------- مفاتيح التحكم (نفس donor_patched8) -------------------------
const double kLogoWidthMm = 40;
const int kPageWidthMm = 210;
const int kPageHeightMm = 297;
const double kPx = 25.4 / 96;
const double kPt = 25.4 / 72;

const bool kLandscapeEnabled = true;
const int kLandscapeMaxTitleWords = 6;
const bool kLandscapeCountNiyyaWord = true;
const int kLandscapeMaxNotesLines = 1;
const bool kLandscapeRotatedOnPortrait = true;
const int kLandscapeMaxLines = 4; // أقصى عدد سطور مطبوعة في جسم صفحة العرض
const double kTitleSizePtLandscapeShrink = 32; // حجم العنوان المخفّض لو المحتوى أطول من المساحة المتاحة
const double kLandscapeBottomReserveMm = 21.78; // الهامش السفلي المحجوز في صفحة العرض (343 px عند 400 dpi)
const double kLandscapeCenterInkAdjustMm = 2.5; // تعديل بسيط لأن حبر العربي أعلى من صندوق السطر
const double kLandscapeBandHeightMm = 111.0; // ارتفاع المساحة المتاحة في صفحة العرض (مقاس من الرندر)

const int kCardOuterPaddingPx = 5;
const String kFrameBorderColor = "#29A5D9";
const int kFrameBorderWidthPx = 3;
const int kFrameRadiusPx = 15;
const String kFramePadding = "9mm 8mm 8mm 8mm";

const double kFontScalePortrait = 1.0;
const double kFontScaleLandscape = 1.0;

const double kCodeSizePt = 17;
const double kOrgSizePt = 30;
const double kContactSizePt = 16;
const double kCoopSizePt = 20;
const double kTitleSizePt = 30;
const double kNameSizePt = 33;
const double kNotesSizePt = 13;

const double kCodeSizePtLandscape = 15;
const double kOrgSizePtLandscape = 40;
const double kContactSizePtLandscape = 16;
const double kCoopSizePtLandscape = 23;
const double kTitleSizePtLandscape = 38;
const double kNameSizePtLandscape = 42;
const double kNotesSizePtLandscape = 13;

const double kCodeMarginBottomMm = 4;
const double kCodeMarginBottomMmLandscape = 1.4;
const double kNormalLineHeight = 2.5;
const double kContactLineHeight = 1.9;
const double kContactFrameGapMm = 8;
const double kContactFrameGapMmLandscape = 8;
const double kContactTopAdjustEm = -0.45;

const double kBodyTopPaddingMm = 14;
const double kBodyTopPaddingMmLandscape = 15;

const String kCoopColor = "#777";
const String kCoopLabelColor = "#222";
const double kCoopMarginBottomMm = 9;

const String kTitleColor = "#0e4d5c";
const double kTitleLineHeight = 1.45;
const double kTitleMarginBottomMm = 6;

const double kNameLineHeight = 1.5;
const double kNameMarginMm = 1;
const String kMaleColor = "#0000ff";
const String kFemaleColor = "#ff0000";

const String kNotesColor = "#555";
const double kNotesLineHeight = 1.8;
const double kNotesMarginTopMm = 8;
const double kNotesMaxWidthPct = 92;
// رمز الدعاء قبل أول سطر في الملاحظات/الدعاء ("" لإلغائه). بيتطبع بخط الإيموجي لوحده.
const String kNotesEmoji = "🤲 ";

const double kFakeBoldStroke = 0.03;

// ------------------------- مربع عدد الصكوك (جنب اسم المتبرع) -------------------------
// نفس مفاتيح SOOK_* في سكربت البايثون: بيتطبع جوه مربع بحواف دائرية جنب الاسم.
// كل الأحجام نسبة من حجم خط الأسماء فالمربع بيكبر ويصغر معاه تلقائيًا.
const bool kSookBoxEnabled = true;
const bool kSookShowWhenOne = true;
const String kSookBoxSide = "left"; // "left" = على يسار الاسم / "right" = على يمينه
const String kSookText = "{n}";
const bool kSookArabicDigits = false;
const double kSookBoxHeightEm = 0.94;
const double kSookBoxMinWidthRatio = 1.0;
const double kSookBoxPaddingXEm = 0.45;
const double kSookBoxRadiusRatio = 0.25;
const double kSookBoxBorderWidthPx = 2;
const String? kSookBoxBorderColor = null; // null = نفس لون اسم المتبرع
const String? kSookBoxFillColor = "#fff8e1";
const double kSookBoxGapEm = 0.5;
const double kSookBoxYAdjustMm = 0;
const double kSookFontSizeRatio = 0.62;
const String? kSookFontColor = null; // null = نفس لون اسم المتبرع
const double kSookTextYAdjustMm = 0.35;

const String kTextColor = "#222";

double _fsize(double portrait, double landscape, bool land) =>
    (land ? landscape * kFontScaleLandscape : portrait * kFontScalePortrait);

PdfColor _color(String hex) {
  var v = hex.trim().replaceFirst("#", "");
  if (v.length == 3) v = v.split("").map((c) => c + c).join();
  return PdfColor.fromInt(int.parse(v, radix: 16) | 0xFF000000);
}

/// نص منطقي -> نص جاهز للرسم (حروف متصلة + ترتيب بصري).
String shapeText(String text) =>
    String.fromCharCodes(logicalToVisual(text));

double _parseLenMm(String value, double refMm) {
  final v = value.trim().toLowerCase();
  if (v.endsWith("%")) return refMm * double.parse(v.substring(0, v.length - 1)) / 100;
  if (v.endsWith("px")) return double.parse(v.substring(0, v.length - 2)) * kPx;
  if (v.endsWith("mm")) return double.parse(v.substring(0, v.length - 2));
  return double.parse(v);
}

List<double> _parsePaddingMm(String value) {
  var parts = value.split(RegExp(r"\s+")).map((p) => _parseLenMm(p, 0)).toList();
  if (parts.length == 1) parts = [parts[0], parts[0], parts[0], parts[0]];
  if (parts.length == 2) parts = [parts[0], parts[1], parts[0], parts[1]];
  if (parts.length == 3) parts = [parts[0], parts[1], parts[2], parts[1]];
  return parts.sublist(0, 4);
}

class PdfFonts {
  late final PdfFont tajawalMedium;
  late final PdfFont tajawalBold;
  late final PdfFont tajawalExtraBold;
  late final PdfFont tajawalBlack;
  late final PdfFont alexandria; // سطر التعاون (FONT_COOP)
  late final PdfFont cairoBlack; // سطر الأضحية ورقم الصك (FONT_TITLE / FONT_SOOK)
  late final PdfFont notoKufi; // أسماء المتبرعين (FONT_DONOR)
  late final PdfFont changa; // الملاحظات/الدعاء (FONT_NOTES = "Change")
  late final PdfFont segoeBold; // الكود وأرقام التواصل (HEADER_FONT_FAMILY bold)
  PdfFont? notoEmoji; // رمز الدعاء (FONT_EMOJI) — مش إلزامي
}

/// مسار الأصل حسب نوعه: الصور في assets/images والخطوط في assets/fonts
String pdfAssetPath(String name) =>
    RegExp(r"\.(jpe?g|png)$", caseSensitive: false).hasMatch(name)
        ? "assets/images/$name"
        : "assets/fonts/$name";

class DonorPdfBuilder {
  DonorPdfBuilder._(this.fonts, this.doc);

  /// fontLoader: بيرجع بايتات ملف الخط بالاسم (من assets في التطبيق أو من القرص في الاختبار).
  static Future<DonorPdfBuilder> create(
      Future<ByteData> Function(String name) fontLoader) async {
    final doc = PdfDocument();
    Future<PdfFont> t(String name) async =>
        PdfTtfFont(doc, await fontLoader(name));
    final f = PdfFonts();
    f.tajawalMedium = await t("Tajawal-Medium.ttf");
    f.tajawalBold = await t("Tajawal-Bold.ttf");
    f.tajawalExtraBold = await t("Tajawal-ExtraBold.ttf");
    f.tajawalBlack = await t("Tajawal-Black.ttf");
    // زي السكربت بالظبط: أول خط متاح من القائمة، ولو الملف مش موجود بنرجع للخط اللي بعده
    Future<PdfFont> pick(List<String> names, PdfFont fallback) async {
      for (final n in names) {
        try {
          return await t(n);
        } catch (_) {}
      }
      return fallback;
    }

    f.alexandria = await pick(["Alexandria-Regular.ttf"], f.tajawalMedium);
    f.cairoBlack = await pick(["Cairo-Black.ttf"], f.tajawalBlack);
    f.notoKufi = await pick(["NotoKufiArabic-Regular.ttf"], f.tajawalExtraBold);
    f.changa = await pick(["Changa-Regular.ttf"], f.tajawalMedium);
    f.segoeBold = await pick(["SegoeUI-Bold.ttf", "SegoeUI.ttf"], f.tajawalBold);
    try {
      f.notoEmoji = await t("NotoEmoji-Regular.ttf");
    } catch (_) {
      f.notoEmoji = null; // مفيش خط إيموجي: رمز الدعاء بيتشال زي سطح المكتب
    }
    final b = DonorPdfBuilder._(f, doc);
    try {
      final bytes = await fontLoader("logo_default.jpg");
      b.logoImage = PdfImage.file(doc, bytes: bytes.buffer.asUint8List());
    } catch (_) {
      b.logoImage = null; // بدون لوجو: نفس سلوك سطح المكتب لما logo.jpg مش موجود
    }
    try {
      final bytes = await fontLoader("logo_noor.jpg");
      b.noorLogoImage = PdfImage.file(doc, bytes: bytes.buffer.asUint8List());
    } catch (_) {
      b.noorLogoImage = null;
    }
    return b;
  }

  final PdfFonts fonts;
  final PdfDocument doc;
  PdfImage? logoImage;
  PdfImage? noorLogoImage;
  final Map<String, PdfImage?> _logoCache = {};

  /// لوجو السجل: لوجو الوكيل لو متسجل بمسار صورة صالح، غير كده لوجو المؤسسة الافتراضي.
  PdfImage? _logoFor(Map<String, dynamic> record) {
    final path = str_(record["logo_override_path"]).trim();
    if (path.isEmpty) {
      return isNoor(record) ? (noorLogoImage ?? logoImage) : logoImage;
    }
    if (_logoCache.containsKey(path)) return _logoCache[path];
    PdfImage? img;
    try {
      final bytes = File(path).readAsBytesSync();
      if (bytes.isNotEmpty) img = PdfImage.file(doc, bytes: bytes);
    } catch (_) {}
    img ??= (isNoor(record) ? (noorLogoImage ?? logoImage) : logoImage);
    _logoCache[path] = img;
    return img;
  }
  final List<String> warnings = [];

  // بدون رمز دعاء (🤲): مفيش خط إيموجي مدمج — نفس سلوك سطح المكتب لما Noto Emoji مش موجود.

  /// NFKC للأشكال العربية (FB50-FEFF) — زي prep في donor_patched8:
  /// لو الخط مفيهوش الشكل المتصل بنرجع للحرف الأساسي (معكوس لأن الأسطر بالترتيب البصري).
  static const Map<int, List<int>> _nfkc = {
  0xFB50: [0x0671],
  0xFB51: [0x0671],
  0xFB52: [0x067B],
  0xFB53: [0x067B],
  0xFB54: [0x067B],
  0xFB55: [0x067B],
  0xFB56: [0x067E],
  0xFB57: [0x067E],
  0xFB58: [0x067E],
  0xFB59: [0x067E],
  0xFB5A: [0x0680],
  0xFB5B: [0x0680],
  0xFB5C: [0x0680],
  0xFB5D: [0x0680],
  0xFB5E: [0x067A],
  0xFB5F: [0x067A],
  0xFB60: [0x067A],
  0xFB61: [0x067A],
  0xFB62: [0x067F],
  0xFB63: [0x067F],
  0xFB64: [0x067F],
  0xFB65: [0x067F],
  0xFB66: [0x0679],
  0xFB67: [0x0679],
  0xFB68: [0x0679],
  0xFB69: [0x0679],
  0xFB6A: [0x06A4],
  0xFB6B: [0x06A4],
  0xFB6C: [0x06A4],
  0xFB6D: [0x06A4],
  0xFB6E: [0x06A6],
  0xFB6F: [0x06A6],
  0xFB70: [0x06A6],
  0xFB71: [0x06A6],
  0xFB72: [0x0684],
  0xFB73: [0x0684],
  0xFB74: [0x0684],
  0xFB75: [0x0684],
  0xFB76: [0x0683],
  0xFB77: [0x0683],
  0xFB78: [0x0683],
  0xFB79: [0x0683],
  0xFB7A: [0x0686],
  0xFB7B: [0x0686],
  0xFB7C: [0x0686],
  0xFB7D: [0x0686],
  0xFB7E: [0x0687],
  0xFB7F: [0x0687],
  0xFB80: [0x0687],
  0xFB81: [0x0687],
  0xFB82: [0x068D],
  0xFB83: [0x068D],
  0xFB84: [0x068C],
  0xFB85: [0x068C],
  0xFB86: [0x068E],
  0xFB87: [0x068E],
  0xFB88: [0x0688],
  0xFB89: [0x0688],
  0xFB8A: [0x0698],
  0xFB8B: [0x0698],
  0xFB8C: [0x0691],
  0xFB8D: [0x0691],
  0xFB8E: [0x06A9],
  0xFB8F: [0x06A9],
  0xFB90: [0x06A9],
  0xFB91: [0x06A9],
  0xFB92: [0x06AF],
  0xFB93: [0x06AF],
  0xFB94: [0x06AF],
  0xFB95: [0x06AF],
  0xFB96: [0x06B3],
  0xFB97: [0x06B3],
  0xFB98: [0x06B3],
  0xFB99: [0x06B3],
  0xFB9A: [0x06B1],
  0xFB9B: [0x06B1],
  0xFB9C: [0x06B1],
  0xFB9D: [0x06B1],
  0xFB9E: [0x06BA],
  0xFB9F: [0x06BA],
  0xFBA0: [0x06BB],
  0xFBA1: [0x06BB],
  0xFBA2: [0x06BB],
  0xFBA3: [0x06BB],
  0xFBA4: [0x06C0],
  0xFBA5: [0x06C0],
  0xFBA6: [0x06C1],
  0xFBA7: [0x06C1],
  0xFBA8: [0x06C1],
  0xFBA9: [0x06C1],
  0xFBAA: [0x06BE],
  0xFBAB: [0x06BE],
  0xFBAC: [0x06BE],
  0xFBAD: [0x06BE],
  0xFBAE: [0x06D2],
  0xFBAF: [0x06D2],
  0xFBB0: [0x06D3],
  0xFBB1: [0x06D3],
  0xFBD3: [0x06AD],
  0xFBD4: [0x06AD],
  0xFBD5: [0x06AD],
  0xFBD6: [0x06AD],
  0xFBD7: [0x06C7],
  0xFBD8: [0x06C7],
  0xFBD9: [0x06C6],
  0xFBDA: [0x06C6],
  0xFBDB: [0x06C8],
  0xFBDC: [0x06C8],
  0xFBDD: [0x06C7, 0x0674],
  0xFBDE: [0x06CB],
  0xFBDF: [0x06CB],
  0xFBE0: [0x06C5],
  0xFBE1: [0x06C5],
  0xFBE2: [0x06C9],
  0xFBE3: [0x06C9],
  0xFBE4: [0x06D0],
  0xFBE5: [0x06D0],
  0xFBE6: [0x06D0],
  0xFBE7: [0x06D0],
  0xFBE8: [0x0649],
  0xFBE9: [0x0649],
  0xFBEA: [0x0626, 0x0627],
  0xFBEB: [0x0626, 0x0627],
  0xFBEC: [0x0626, 0x06D5],
  0xFBED: [0x0626, 0x06D5],
  0xFBEE: [0x0626, 0x0648],
  0xFBEF: [0x0626, 0x0648],
  0xFBF0: [0x0626, 0x06C7],
  0xFBF1: [0x0626, 0x06C7],
  0xFBF2: [0x0626, 0x06C6],
  0xFBF3: [0x0626, 0x06C6],
  0xFBF4: [0x0626, 0x06C8],
  0xFBF5: [0x0626, 0x06C8],
  0xFBF6: [0x0626, 0x06D0],
  0xFBF7: [0x0626, 0x06D0],
  0xFBF8: [0x0626, 0x06D0],
  0xFBF9: [0x0626, 0x0649],
  0xFBFA: [0x0626, 0x0649],
  0xFBFB: [0x0626, 0x0649],
  0xFBFC: [0x06CC],
  0xFBFD: [0x06CC],
  0xFBFE: [0x06CC],
  0xFBFF: [0x06CC],
  0xFC00: [0x0626, 0x062C],
  0xFC01: [0x0626, 0x062D],
  0xFC02: [0x0626, 0x0645],
  0xFC03: [0x0626, 0x0649],
  0xFC04: [0x0626, 0x064A],
  0xFC05: [0x0628, 0x062C],
  0xFC06: [0x0628, 0x062D],
  0xFC07: [0x0628, 0x062E],
  0xFC08: [0x0628, 0x0645],
  0xFC09: [0x0628, 0x0649],
  0xFC0A: [0x0628, 0x064A],
  0xFC0B: [0x062A, 0x062C],
  0xFC0C: [0x062A, 0x062D],
  0xFC0D: [0x062A, 0x062E],
  0xFC0E: [0x062A, 0x0645],
  0xFC0F: [0x062A, 0x0649],
  0xFC10: [0x062A, 0x064A],
  0xFC11: [0x062B, 0x062C],
  0xFC12: [0x062B, 0x0645],
  0xFC13: [0x062B, 0x0649],
  0xFC14: [0x062B, 0x064A],
  0xFC15: [0x062C, 0x062D],
  0xFC16: [0x062C, 0x0645],
  0xFC17: [0x062D, 0x062C],
  0xFC18: [0x062D, 0x0645],
  0xFC19: [0x062E, 0x062C],
  0xFC1A: [0x062E, 0x062D],
  0xFC1B: [0x062E, 0x0645],
  0xFC1C: [0x0633, 0x062C],
  0xFC1D: [0x0633, 0x062D],
  0xFC1E: [0x0633, 0x062E],
  0xFC1F: [0x0633, 0x0645],
  0xFC20: [0x0635, 0x062D],
  0xFC21: [0x0635, 0x0645],
  0xFC22: [0x0636, 0x062C],
  0xFC23: [0x0636, 0x062D],
  0xFC24: [0x0636, 0x062E],
  0xFC25: [0x0636, 0x0645],
  0xFC26: [0x0637, 0x062D],
  0xFC27: [0x0637, 0x0645],
  0xFC28: [0x0638, 0x0645],
  0xFC29: [0x0639, 0x062C],
  0xFC2A: [0x0639, 0x0645],
  0xFC2B: [0x063A, 0x062C],
  0xFC2C: [0x063A, 0x0645],
  0xFC2D: [0x0641, 0x062C],
  0xFC2E: [0x0641, 0x062D],
  0xFC2F: [0x0641, 0x062E],
  0xFC30: [0x0641, 0x0645],
  0xFC31: [0x0641, 0x0649],
  0xFC32: [0x0641, 0x064A],
  0xFC33: [0x0642, 0x062D],
  0xFC34: [0x0642, 0x0645],
  0xFC35: [0x0642, 0x0649],
  0xFC36: [0x0642, 0x064A],
  0xFC37: [0x0643, 0x0627],
  0xFC38: [0x0643, 0x062C],
  0xFC39: [0x0643, 0x062D],
  0xFC3A: [0x0643, 0x062E],
  0xFC3B: [0x0643, 0x0644],
  0xFC3C: [0x0643, 0x0645],
  0xFC3D: [0x0643, 0x0649],
  0xFC3E: [0x0643, 0x064A],
  0xFC3F: [0x0644, 0x062C],
  0xFC40: [0x0644, 0x062D],
  0xFC41: [0x0644, 0x062E],
  0xFC42: [0x0644, 0x0645],
  0xFC43: [0x0644, 0x0649],
  0xFC44: [0x0644, 0x064A],
  0xFC45: [0x0645, 0x062C],
  0xFC46: [0x0645, 0x062D],
  0xFC47: [0x0645, 0x062E],
  0xFC48: [0x0645, 0x0645],
  0xFC49: [0x0645, 0x0649],
  0xFC4A: [0x0645, 0x064A],
  0xFC4B: [0x0646, 0x062C],
  0xFC4C: [0x0646, 0x062D],
  0xFC4D: [0x0646, 0x062E],
  0xFC4E: [0x0646, 0x0645],
  0xFC4F: [0x0646, 0x0649],
  0xFC50: [0x0646, 0x064A],
  0xFC51: [0x0647, 0x062C],
  0xFC52: [0x0647, 0x0645],
  0xFC53: [0x0647, 0x0649],
  0xFC54: [0x0647, 0x064A],
  0xFC55: [0x064A, 0x062C],
  0xFC56: [0x064A, 0x062D],
  0xFC57: [0x064A, 0x062E],
  0xFC58: [0x064A, 0x0645],
  0xFC59: [0x064A, 0x0649],
  0xFC5A: [0x064A, 0x064A],
  0xFC5B: [0x0630, 0x0670],
  0xFC5C: [0x0631, 0x0670],
  0xFC5D: [0x0649, 0x0670],
  0xFC5E: [0x0020, 0x064C, 0x0651],
  0xFC5F: [0x0020, 0x064D, 0x0651],
  0xFC60: [0x0020, 0x064E, 0x0651],
  0xFC61: [0x0020, 0x064F, 0x0651],
  0xFC62: [0x0020, 0x0650, 0x0651],
  0xFC63: [0x0020, 0x0651, 0x0670],
  0xFC64: [0x0626, 0x0631],
  0xFC65: [0x0626, 0x0632],
  0xFC66: [0x0626, 0x0645],
  0xFC67: [0x0626, 0x0646],
  0xFC68: [0x0626, 0x0649],
  0xFC69: [0x0626, 0x064A],
  0xFC6A: [0x0628, 0x0631],
  0xFC6B: [0x0628, 0x0632],
  0xFC6C: [0x0628, 0x0645],
  0xFC6D: [0x0628, 0x0646],
  0xFC6E: [0x0628, 0x0649],
  0xFC6F: [0x0628, 0x064A],
  0xFC70: [0x062A, 0x0631],
  0xFC71: [0x062A, 0x0632],
  0xFC72: [0x062A, 0x0645],
  0xFC73: [0x062A, 0x0646],
  0xFC74: [0x062A, 0x0649],
  0xFC75: [0x062A, 0x064A],
  0xFC76: [0x062B, 0x0631],
  0xFC77: [0x062B, 0x0632],
  0xFC78: [0x062B, 0x0645],
  0xFC79: [0x062B, 0x0646],
  0xFC7A: [0x062B, 0x0649],
  0xFC7B: [0x062B, 0x064A],
  0xFC7C: [0x0641, 0x0649],
  0xFC7D: [0x0641, 0x064A],
  0xFC7E: [0x0642, 0x0649],
  0xFC7F: [0x0642, 0x064A],
  0xFC80: [0x0643, 0x0627],
  0xFC81: [0x0643, 0x0644],
  0xFC82: [0x0643, 0x0645],
  0xFC83: [0x0643, 0x0649],
  0xFC84: [0x0643, 0x064A],
  0xFC85: [0x0644, 0x0645],
  0xFC86: [0x0644, 0x0649],
  0xFC87: [0x0644, 0x064A],
  0xFC88: [0x0645, 0x0627],
  0xFC89: [0x0645, 0x0645],
  0xFC8A: [0x0646, 0x0631],
  0xFC8B: [0x0646, 0x0632],
  0xFC8C: [0x0646, 0x0645],
  0xFC8D: [0x0646, 0x0646],
  0xFC8E: [0x0646, 0x0649],
  0xFC8F: [0x0646, 0x064A],
  0xFC90: [0x0649, 0x0670],
  0xFC91: [0x064A, 0x0631],
  0xFC92: [0x064A, 0x0632],
  0xFC93: [0x064A, 0x0645],
  0xFC94: [0x064A, 0x0646],
  0xFC95: [0x064A, 0x0649],
  0xFC96: [0x064A, 0x064A],
  0xFC97: [0x0626, 0x062C],
  0xFC98: [0x0626, 0x062D],
  0xFC99: [0x0626, 0x062E],
  0xFC9A: [0x0626, 0x0645],
  0xFC9B: [0x0626, 0x0647],
  0xFC9C: [0x0628, 0x062C],
  0xFC9D: [0x0628, 0x062D],
  0xFC9E: [0x0628, 0x062E],
  0xFC9F: [0x0628, 0x0645],
  0xFCA0: [0x0628, 0x0647],
  0xFCA1: [0x062A, 0x062C],
  0xFCA2: [0x062A, 0x062D],
  0xFCA3: [0x062A, 0x062E],
  0xFCA4: [0x062A, 0x0645],
  0xFCA5: [0x062A, 0x0647],
  0xFCA6: [0x062B, 0x0645],
  0xFCA7: [0x062C, 0x062D],
  0xFCA8: [0x062C, 0x0645],
  0xFCA9: [0x062D, 0x062C],
  0xFCAA: [0x062D, 0x0645],
  0xFCAB: [0x062E, 0x062C],
  0xFCAC: [0x062E, 0x0645],
  0xFCAD: [0x0633, 0x062C],
  0xFCAE: [0x0633, 0x062D],
  0xFCAF: [0x0633, 0x062E],
  0xFCB0: [0x0633, 0x0645],
  0xFCB1: [0x0635, 0x062D],
  0xFCB2: [0x0635, 0x062E],
  0xFCB3: [0x0635, 0x0645],
  0xFCB4: [0x0636, 0x062C],
  0xFCB5: [0x0636, 0x062D],
  0xFCB6: [0x0636, 0x062E],
  0xFCB7: [0x0636, 0x0645],
  0xFCB8: [0x0637, 0x062D],
  0xFCB9: [0x0638, 0x0645],
  0xFCBA: [0x0639, 0x062C],
  0xFCBB: [0x0639, 0x0645],
  0xFCBC: [0x063A, 0x062C],
  0xFCBD: [0x063A, 0x0645],
  0xFCBE: [0x0641, 0x062C],
  0xFCBF: [0x0641, 0x062D],
  0xFCC0: [0x0641, 0x062E],
  0xFCC1: [0x0641, 0x0645],
  0xFCC2: [0x0642, 0x062D],
  0xFCC3: [0x0642, 0x0645],
  0xFCC4: [0x0643, 0x062C],
  0xFCC5: [0x0643, 0x062D],
  0xFCC6: [0x0643, 0x062E],
  0xFCC7: [0x0643, 0x0644],
  0xFCC8: [0x0643, 0x0645],
  0xFCC9: [0x0644, 0x062C],
  0xFCCA: [0x0644, 0x062D],
  0xFCCB: [0x0644, 0x062E],
  0xFCCC: [0x0644, 0x0645],
  0xFCCD: [0x0644, 0x0647],
  0xFCCE: [0x0645, 0x062C],
  0xFCCF: [0x0645, 0x062D],
  0xFCD0: [0x0645, 0x062E],
  0xFCD1: [0x0645, 0x0645],
  0xFCD2: [0x0646, 0x062C],
  0xFCD3: [0x0646, 0x062D],
  0xFCD4: [0x0646, 0x062E],
  0xFCD5: [0x0646, 0x0645],
  0xFCD6: [0x0646, 0x0647],
  0xFCD7: [0x0647, 0x062C],
  0xFCD8: [0x0647, 0x0645],
  0xFCD9: [0x0647, 0x0670],
  0xFCDA: [0x064A, 0x062C],
  0xFCDB: [0x064A, 0x062D],
  0xFCDC: [0x064A, 0x062E],
  0xFCDD: [0x064A, 0x0645],
  0xFCDE: [0x064A, 0x0647],
  0xFCDF: [0x0626, 0x0645],
  0xFCE0: [0x0626, 0x0647],
  0xFCE1: [0x0628, 0x0645],
  0xFCE2: [0x0628, 0x0647],
  0xFCE3: [0x062A, 0x0645],
  0xFCE4: [0x062A, 0x0647],
  0xFCE5: [0x062B, 0x0645],
  0xFCE6: [0x062B, 0x0647],
  0xFCE7: [0x0633, 0x0645],
  0xFCE8: [0x0633, 0x0647],
  0xFCE9: [0x0634, 0x0645],
  0xFCEA: [0x0634, 0x0647],
  0xFCEB: [0x0643, 0x0644],
  0xFCEC: [0x0643, 0x0645],
  0xFCED: [0x0644, 0x0645],
  0xFCEE: [0x0646, 0x0645],
  0xFCEF: [0x0646, 0x0647],
  0xFCF0: [0x064A, 0x0645],
  0xFCF1: [0x064A, 0x0647],
  0xFCF2: [0x0640, 0x064E, 0x0651],
  0xFCF3: [0x0640, 0x064F, 0x0651],
  0xFCF4: [0x0640, 0x0650, 0x0651],
  0xFCF5: [0x0637, 0x0649],
  0xFCF6: [0x0637, 0x064A],
  0xFCF7: [0x0639, 0x0649],
  0xFCF8: [0x0639, 0x064A],
  0xFCF9: [0x063A, 0x0649],
  0xFCFA: [0x063A, 0x064A],
  0xFCFB: [0x0633, 0x0649],
  0xFCFC: [0x0633, 0x064A],
  0xFCFD: [0x0634, 0x0649],
  0xFCFE: [0x0634, 0x064A],
  0xFCFF: [0x062D, 0x0649],
  0xFD00: [0x062D, 0x064A],
  0xFD01: [0x062C, 0x0649],
  0xFD02: [0x062C, 0x064A],
  0xFD03: [0x062E, 0x0649],
  0xFD04: [0x062E, 0x064A],
  0xFD05: [0x0635, 0x0649],
  0xFD06: [0x0635, 0x064A],
  0xFD07: [0x0636, 0x0649],
  0xFD08: [0x0636, 0x064A],
  0xFD09: [0x0634, 0x062C],
  0xFD0A: [0x0634, 0x062D],
  0xFD0B: [0x0634, 0x062E],
  0xFD0C: [0x0634, 0x0645],
  0xFD0D: [0x0634, 0x0631],
  0xFD0E: [0x0633, 0x0631],
  0xFD0F: [0x0635, 0x0631],
  0xFD10: [0x0636, 0x0631],
  0xFD11: [0x0637, 0x0649],
  0xFD12: [0x0637, 0x064A],
  0xFD13: [0x0639, 0x0649],
  0xFD14: [0x0639, 0x064A],
  0xFD15: [0x063A, 0x0649],
  0xFD16: [0x063A, 0x064A],
  0xFD17: [0x0633, 0x0649],
  0xFD18: [0x0633, 0x064A],
  0xFD19: [0x0634, 0x0649],
  0xFD1A: [0x0634, 0x064A],
  0xFD1B: [0x062D, 0x0649],
  0xFD1C: [0x062D, 0x064A],
  0xFD1D: [0x062C, 0x0649],
  0xFD1E: [0x062C, 0x064A],
  0xFD1F: [0x062E, 0x0649],
  0xFD20: [0x062E, 0x064A],
  0xFD21: [0x0635, 0x0649],
  0xFD22: [0x0635, 0x064A],
  0xFD23: [0x0636, 0x0649],
  0xFD24: [0x0636, 0x064A],
  0xFD25: [0x0634, 0x062C],
  0xFD26: [0x0634, 0x062D],
  0xFD27: [0x0634, 0x062E],
  0xFD28: [0x0634, 0x0645],
  0xFD29: [0x0634, 0x0631],
  0xFD2A: [0x0633, 0x0631],
  0xFD2B: [0x0635, 0x0631],
  0xFD2C: [0x0636, 0x0631],
  0xFD2D: [0x0634, 0x062C],
  0xFD2E: [0x0634, 0x062D],
  0xFD2F: [0x0634, 0x062E],
  0xFD30: [0x0634, 0x0645],
  0xFD31: [0x0633, 0x0647],
  0xFD32: [0x0634, 0x0647],
  0xFD33: [0x0637, 0x0645],
  0xFD34: [0x0633, 0x062C],
  0xFD35: [0x0633, 0x062D],
  0xFD36: [0x0633, 0x062E],
  0xFD37: [0x0634, 0x062C],
  0xFD38: [0x0634, 0x062D],
  0xFD39: [0x0634, 0x062E],
  0xFD3A: [0x0637, 0x0645],
  0xFD3B: [0x0638, 0x0645],
  0xFD3C: [0x0627, 0x064B],
  0xFD3D: [0x0627, 0x064B],
  0xFD50: [0x062A, 0x062C, 0x0645],
  0xFD51: [0x062A, 0x062D, 0x062C],
  0xFD52: [0x062A, 0x062D, 0x062C],
  0xFD53: [0x062A, 0x062D, 0x0645],
  0xFD54: [0x062A, 0x062E, 0x0645],
  0xFD55: [0x062A, 0x0645, 0x062C],
  0xFD56: [0x062A, 0x0645, 0x062D],
  0xFD57: [0x062A, 0x0645, 0x062E],
  0xFD58: [0x062C, 0x0645, 0x062D],
  0xFD59: [0x062C, 0x0645, 0x062D],
  0xFD5A: [0x062D, 0x0645, 0x064A],
  0xFD5B: [0x062D, 0x0645, 0x0649],
  0xFD5C: [0x0633, 0x062D, 0x062C],
  0xFD5D: [0x0633, 0x062C, 0x062D],
  0xFD5E: [0x0633, 0x062C, 0x0649],
  0xFD5F: [0x0633, 0x0645, 0x062D],
  0xFD60: [0x0633, 0x0645, 0x062D],
  0xFD61: [0x0633, 0x0645, 0x062C],
  0xFD62: [0x0633, 0x0645, 0x0645],
  0xFD63: [0x0633, 0x0645, 0x0645],
  0xFD64: [0x0635, 0x062D, 0x062D],
  0xFD65: [0x0635, 0x062D, 0x062D],
  0xFD66: [0x0635, 0x0645, 0x0645],
  0xFD67: [0x0634, 0x062D, 0x0645],
  0xFD68: [0x0634, 0x062D, 0x0645],
  0xFD69: [0x0634, 0x062C, 0x064A],
  0xFD6A: [0x0634, 0x0645, 0x062E],
  0xFD6B: [0x0634, 0x0645, 0x062E],
  0xFD6C: [0x0634, 0x0645, 0x0645],
  0xFD6D: [0x0634, 0x0645, 0x0645],
  0xFD6E: [0x0636, 0x062D, 0x0649],
  0xFD6F: [0x0636, 0x062E, 0x0645],
  0xFD70: [0x0636, 0x062E, 0x0645],
  0xFD71: [0x0637, 0x0645, 0x062D],
  0xFD72: [0x0637, 0x0645, 0x062D],
  0xFD73: [0x0637, 0x0645, 0x0645],
  0xFD74: [0x0637, 0x0645, 0x064A],
  0xFD75: [0x0639, 0x062C, 0x0645],
  0xFD76: [0x0639, 0x0645, 0x0645],
  0xFD77: [0x0639, 0x0645, 0x0645],
  0xFD78: [0x0639, 0x0645, 0x0649],
  0xFD79: [0x063A, 0x0645, 0x0645],
  0xFD7A: [0x063A, 0x0645, 0x064A],
  0xFD7B: [0x063A, 0x0645, 0x0649],
  0xFD7C: [0x0641, 0x062E, 0x0645],
  0xFD7D: [0x0641, 0x062E, 0x0645],
  0xFD7E: [0x0642, 0x0645, 0x062D],
  0xFD7F: [0x0642, 0x0645, 0x0645],
  0xFD80: [0x0644, 0x062D, 0x0645],
  0xFD81: [0x0644, 0x062D, 0x064A],
  0xFD82: [0x0644, 0x062D, 0x0649],
  0xFD83: [0x0644, 0x062C, 0x062C],
  0xFD84: [0x0644, 0x062C, 0x062C],
  0xFD85: [0x0644, 0x062E, 0x0645],
  0xFD86: [0x0644, 0x062E, 0x0645],
  0xFD87: [0x0644, 0x0645, 0x062D],
  0xFD88: [0x0644, 0x0645, 0x062D],
  0xFD89: [0x0645, 0x062D, 0x062C],
  0xFD8A: [0x0645, 0x062D, 0x0645],
  0xFD8B: [0x0645, 0x062D, 0x064A],
  0xFD8C: [0x0645, 0x062C, 0x062D],
  0xFD8D: [0x0645, 0x062C, 0x0645],
  0xFD8E: [0x0645, 0x062E, 0x062C],
  0xFD8F: [0x0645, 0x062E, 0x0645],
  0xFD92: [0x0645, 0x062C, 0x062E],
  0xFD93: [0x0647, 0x0645, 0x062C],
  0xFD94: [0x0647, 0x0645, 0x0645],
  0xFD95: [0x0646, 0x062D, 0x0645],
  0xFD96: [0x0646, 0x062D, 0x0649],
  0xFD97: [0x0646, 0x062C, 0x0645],
  0xFD98: [0x0646, 0x062C, 0x0645],
  0xFD99: [0x0646, 0x062C, 0x0649],
  0xFD9A: [0x0646, 0x0645, 0x064A],
  0xFD9B: [0x0646, 0x0645, 0x0649],
  0xFD9C: [0x064A, 0x0645, 0x0645],
  0xFD9D: [0x064A, 0x0645, 0x0645],
  0xFD9E: [0x0628, 0x062E, 0x064A],
  0xFD9F: [0x062A, 0x062C, 0x064A],
  0xFDA0: [0x062A, 0x062C, 0x0649],
  0xFDA1: [0x062A, 0x062E, 0x064A],
  0xFDA2: [0x062A, 0x062E, 0x0649],
  0xFDA3: [0x062A, 0x0645, 0x064A],
  0xFDA4: [0x062A, 0x0645, 0x0649],
  0xFDA5: [0x062C, 0x0645, 0x064A],
  0xFDA6: [0x062C, 0x062D, 0x0649],
  0xFDA7: [0x062C, 0x0645, 0x0649],
  0xFDA8: [0x0633, 0x062E, 0x0649],
  0xFDA9: [0x0635, 0x062D, 0x064A],
  0xFDAA: [0x0634, 0x062D, 0x064A],
  0xFDAB: [0x0636, 0x062D, 0x064A],
  0xFDAC: [0x0644, 0x062C, 0x064A],
  0xFDAD: [0x0644, 0x0645, 0x064A],
  0xFDAE: [0x064A, 0x062D, 0x064A],
  0xFDAF: [0x064A, 0x062C, 0x064A],
  0xFDB0: [0x064A, 0x0645, 0x064A],
  0xFDB1: [0x0645, 0x0645, 0x064A],
  0xFDB2: [0x0642, 0x0645, 0x064A],
  0xFDB3: [0x0646, 0x062D, 0x064A],
  0xFDB4: [0x0642, 0x0645, 0x062D],
  0xFDB5: [0x0644, 0x062D, 0x0645],
  0xFDB6: [0x0639, 0x0645, 0x064A],
  0xFDB7: [0x0643, 0x0645, 0x064A],
  0xFDB8: [0x0646, 0x062C, 0x062D],
  0xFDB9: [0x0645, 0x062E, 0x064A],
  0xFDBA: [0x0644, 0x062C, 0x0645],
  0xFDBB: [0x0643, 0x0645, 0x0645],
  0xFDBC: [0x0644, 0x062C, 0x0645],
  0xFDBD: [0x0646, 0x062C, 0x062D],
  0xFDBE: [0x062C, 0x062D, 0x064A],
  0xFDBF: [0x062D, 0x062C, 0x064A],
  0xFDC0: [0x0645, 0x062C, 0x064A],
  0xFDC1: [0x0641, 0x0645, 0x064A],
  0xFDC2: [0x0628, 0x062D, 0x064A],
  0xFDC3: [0x0643, 0x0645, 0x0645],
  0xFDC4: [0x0639, 0x062C, 0x0645],
  0xFDC5: [0x0635, 0x0645, 0x0645],
  0xFDC6: [0x0633, 0x062E, 0x064A],
  0xFDC7: [0x0646, 0x062C, 0x064A],
  0xFDF0: [0x0635, 0x0644, 0x06D2],
  0xFDF1: [0x0642, 0x0644, 0x06D2],
  0xFDF2: [0x0627, 0x0644, 0x0644, 0x0647],
  0xFDF3: [0x0627, 0x0643, 0x0628, 0x0631],
  0xFDF4: [0x0645, 0x062D, 0x0645, 0x062F],
  0xFDF5: [0x0635, 0x0644, 0x0639, 0x0645],
  0xFDF6: [0x0631, 0x0633, 0x0648, 0x0644],
  0xFDF7: [0x0639, 0x0644, 0x064A, 0x0647],
  0xFDF8: [0x0648, 0x0633, 0x0644, 0x0645],
  0xFDF9: [0x0635, 0x0644, 0x0649],
  0xFDFA: [0x0635, 0x0644, 0x0649, 0x0020, 0x0627, 0x0644, 0x0644, 0x0647, 0x0020, 0x0639, 0x0644, 0x064A, 0x0647, 0x0020, 0x0648, 0x0633, 0x0644, 0x0645],
  0xFDFB: [0x062C, 0x0644, 0x0020, 0x062C, 0x0644, 0x0627, 0x0644, 0x0647],
  0xFDFC: [0x0631, 0x06CC, 0x0627, 0x0644],
  0xFE10: [0x002C],
  0xFE11: [0x3001],
  0xFE12: [0x3002],
  0xFE13: [0x003A],
  0xFE14: [0x003B],
  0xFE15: [0x0021],
  0xFE16: [0x003F],
  0xFE17: [0x3016],
  0xFE18: [0x3017],
  0xFE19: [0x002E, 0x002E, 0x002E],
  0xFE30: [0x002E, 0x002E],
  0xFE31: [0x2014],
  0xFE32: [0x2013],
  0xFE33: [0x005F],
  0xFE34: [0x005F],
  0xFE35: [0x0028],
  0xFE36: [0x0029],
  0xFE37: [0x007B],
  0xFE38: [0x007D],
  0xFE39: [0x3014],
  0xFE3A: [0x3015],
  0xFE3B: [0x3010],
  0xFE3C: [0x3011],
  0xFE3D: [0x300A],
  0xFE3E: [0x300B],
  0xFE3F: [0x3008],
  0xFE40: [0x3009],
  0xFE41: [0x300C],
  0xFE42: [0x300D],
  0xFE43: [0x300E],
  0xFE44: [0x300F],
  0xFE47: [0x005B],
  0xFE48: [0x005D],
  0xFE49: [0x0020, 0x0305],
  0xFE4A: [0x0020, 0x0305],
  0xFE4B: [0x0020, 0x0305],
  0xFE4C: [0x0020, 0x0305],
  0xFE4D: [0x005F],
  0xFE4E: [0x005F],
  0xFE4F: [0x005F],
  0xFE50: [0x002C],
  0xFE51: [0x3001],
  0xFE52: [0x002E],
  0xFE54: [0x003B],
  0xFE55: [0x003A],
  0xFE56: [0x003F],
  0xFE57: [0x0021],
  0xFE58: [0x2014],
  0xFE59: [0x0028],
  0xFE5A: [0x0029],
  0xFE5B: [0x007B],
  0xFE5C: [0x007D],
  0xFE5D: [0x3014],
  0xFE5E: [0x3015],
  0xFE5F: [0x0023],
  0xFE60: [0x0026],
  0xFE61: [0x002A],
  0xFE62: [0x002B],
  0xFE63: [0x002D],
  0xFE64: [0x003C],
  0xFE65: [0x003E],
  0xFE66: [0x003D],
  0xFE68: [0x005C],
  0xFE69: [0x0024],
  0xFE6A: [0x0025],
  0xFE6B: [0x0040],
  0xFE70: [0x0020, 0x064B],
  0xFE71: [0x0640, 0x064B],
  0xFE72: [0x0020, 0x064C],
  0xFE74: [0x0020, 0x064D],
  0xFE76: [0x0020, 0x064E],
  0xFE77: [0x0640, 0x064E],
  0xFE78: [0x0020, 0x064F],
  0xFE79: [0x0640, 0x064F],
  0xFE7A: [0x0020, 0x0650],
  0xFE7B: [0x0640, 0x0650],
  0xFE7C: [0x0020, 0x0651],
  0xFE7D: [0x0640, 0x0651],
  0xFE7E: [0x0020, 0x0652],
  0xFE7F: [0x0640, 0x0652],
  0xFE80: [0x0621],
  0xFE81: [0x0622],
  0xFE82: [0x0622],
  0xFE83: [0x0623],
  0xFE84: [0x0623],
  0xFE85: [0x0624],
  0xFE86: [0x0624],
  0xFE87: [0x0625],
  0xFE88: [0x0625],
  0xFE89: [0x0626],
  0xFE8A: [0x0626],
  0xFE8B: [0x0626],
  0xFE8C: [0x0626],
  0xFE8D: [0x0627],
  0xFE8E: [0x0627],
  0xFE8F: [0x0628],
  0xFE90: [0x0628],
  0xFE91: [0x0628],
  0xFE92: [0x0628],
  0xFE93: [0x0629],
  0xFE94: [0x0629],
  0xFE95: [0x062A],
  0xFE96: [0x062A],
  0xFE97: [0x062A],
  0xFE98: [0x062A],
  0xFE99: [0x062B],
  0xFE9A: [0x062B],
  0xFE9B: [0x062B],
  0xFE9C: [0x062B],
  0xFE9D: [0x062C],
  0xFE9E: [0x062C],
  0xFE9F: [0x062C],
  0xFEA0: [0x062C],
  0xFEA1: [0x062D],
  0xFEA2: [0x062D],
  0xFEA3: [0x062D],
  0xFEA4: [0x062D],
  0xFEA5: [0x062E],
  0xFEA6: [0x062E],
  0xFEA7: [0x062E],
  0xFEA8: [0x062E],
  0xFEA9: [0x062F],
  0xFEAA: [0x062F],
  0xFEAB: [0x0630],
  0xFEAC: [0x0630],
  0xFEAD: [0x0631],
  0xFEAE: [0x0631],
  0xFEAF: [0x0632],
  0xFEB0: [0x0632],
  0xFEB1: [0x0633],
  0xFEB2: [0x0633],
  0xFEB3: [0x0633],
  0xFEB4: [0x0633],
  0xFEB5: [0x0634],
  0xFEB6: [0x0634],
  0xFEB7: [0x0634],
  0xFEB8: [0x0634],
  0xFEB9: [0x0635],
  0xFEBA: [0x0635],
  0xFEBB: [0x0635],
  0xFEBC: [0x0635],
  0xFEBD: [0x0636],
  0xFEBE: [0x0636],
  0xFEBF: [0x0636],
  0xFEC0: [0x0636],
  0xFEC1: [0x0637],
  0xFEC2: [0x0637],
  0xFEC3: [0x0637],
  0xFEC4: [0x0637],
  0xFEC5: [0x0638],
  0xFEC6: [0x0638],
  0xFEC7: [0x0638],
  0xFEC8: [0x0638],
  0xFEC9: [0x0639],
  0xFECA: [0x0639],
  0xFECB: [0x0639],
  0xFECC: [0x0639],
  0xFECD: [0x063A],
  0xFECE: [0x063A],
  0xFECF: [0x063A],
  0xFED0: [0x063A],
  0xFED1: [0x0641],
  0xFED2: [0x0641],
  0xFED3: [0x0641],
  0xFED4: [0x0641],
  0xFED5: [0x0642],
  0xFED6: [0x0642],
  0xFED7: [0x0642],
  0xFED8: [0x0642],
  0xFED9: [0x0643],
  0xFEDA: [0x0643],
  0xFEDB: [0x0643],
  0xFEDC: [0x0643],
  0xFEDD: [0x0644],
  0xFEDE: [0x0644],
  0xFEDF: [0x0644],
  0xFEE0: [0x0644],
  0xFEE1: [0x0645],
  0xFEE2: [0x0645],
  0xFEE3: [0x0645],
  0xFEE4: [0x0645],
  0xFEE5: [0x0646],
  0xFEE6: [0x0646],
  0xFEE7: [0x0646],
  0xFEE8: [0x0646],
  0xFEE9: [0x0647],
  0xFEEA: [0x0647],
  0xFEEB: [0x0647],
  0xFEEC: [0x0647],
  0xFEED: [0x0648],
  0xFEEE: [0x0648],
  0xFEEF: [0x0649],
  0xFEF0: [0x0649],
  0xFEF1: [0x064A],
  0xFEF2: [0x064A],
  0xFEF3: [0x064A],
  0xFEF4: [0x064A],
  0xFEF5: [0x0644, 0x0622],
  0xFEF6: [0x0644, 0x0622],
  0xFEF7: [0x0644, 0x0623],
  0xFEF8: [0x0644, 0x0623],
  0xFEF9: [0x0644, 0x0625],
  0xFEFA: [0x0644, 0x0625],
  0xFEFB: [0x0644, 0x0627],
  0xFEFC: [0x0644, 0x0627],
  };

  String _prep(String display, PdfFont font) {
    final out = StringBuffer();
    final bad = <int>{};
    for (final r in display.runes) {
      final ch = String.fromCharCode(r);
      if (font.isRuneSupported(r) || ch.trim().isEmpty || r < 0x20) {
        out.write(ch);
        continue;
      }
      final base = _nfkc[r];
      if (base != null && base.every((b) => font.isRuneSupported(b))) {
        out.write(String.fromCharCodes(base.reversed));
      } else {
        bad.add(r);
        out.write(ch);
      }
    }
    if (bad.isNotEmpty) {
      warnings.add("الخط مفيهوش الحروف: " +
          bad.map((r) => "U+${r.toRadixString(16).toUpperCase().padLeft(4, '0')}").join(" "));
    }
    return out.toString();
  }

  // عرض النص بالملّي: stringMetrics بيرجع الكسور النسبية للـ em
  // (× الحجم = نقاط، × kPt = ملّي) — مطابق fpdf2 get_string_width
  double _width(PdfFont font, double sizePt, String display) =>
      font.stringMetrics(_prep(display, font)).advanceWidth * sizePt * kPt;

  /// يقسّم النص (ترتيب منطقي) لأسطر تناسب maxWmm ويرجّع كل سطر جاهز للرسم.
  List<String> _wrap(String text, PdfFont font, double sizePt, double maxWMm) {
    final words = text.split(RegExp(r"\s+")).where((w) => w.isNotEmpty);
    final lines = <String>[];
    var cur = "";
    for (final w in words) {
      final trial = cur.isEmpty ? w : "$cur $w";
      if (cur.isNotEmpty && _width(font, sizePt, shapeText(trial)) > maxWMm) {
        lines.add(cur);
        cur = w;
      } else {
        cur = trial;
      }
    }
    if (cur.isNotEmpty) lines.add(cur);
    return lines.map(shapeText).toList();
  }

  double _contentWidthMm(bool land) {
    final w = (land ? kPageHeightMm : kPageWidthMm).toDouble();
    final pad = kCardOuterPaddingPx * kPx;
    final bw = kFrameBorderWidthPx * kPx;
    final p = _parsePaddingMm(kFramePadding);
    return w - 2 * pad - 2 * bw - p[3] - p[1];
  }

  // ---------- مربع الصكوك (نفس sook_count / sook_label / sook_metrics) ----------
  int? _sookCount(Map<String, dynamic> donor) {
    if (!kSookBoxEnabled) return null;
    const arabic = "٠١٢٣٤٥٦٧٨٩";
    final raw = str_(donor["sook"]).trim();
    final buf = StringBuffer();
    for (final r in raw.runes) {
      final ch = String.fromCharCode(r);
      final i = arabic.indexOf(ch);
      buf.write(i >= 0 ? "$i" : ch);
    }
    final n = int.tryParse(buf.toString());
    if (n == null || n <= 0) return null;
    if (n == 1 && !kSookShowWhenOne) return null;
    return n;
  }

  String _sookLabel(int n) {
    var text = kSookText.replaceAll("{n}", "$n");
    if (kSookArabicDigits) {
      const en = "0123456789";
      const ar = "٠١٢٣٤٥٦٧٨٩";
      final buf = StringBuffer();
      for (final r in text.runes) {
        final ch = String.fromCharCode(r);
        final i = en.indexOf(ch);
        buf.write(i >= 0 ? ar[i] : ch);
      }
      text = buf.toString();
    }
    return text;
  }

  _SookMetrics? _sookMetrics(Map<String, dynamic> donor, double nameSize) {
    final n = _sookCount(donor);
    if (n == null) return null;
    final font = fonts.cairoBlack;
    final disp = shapeText(_sookLabel(n));
    final fs = nameSize * kSookFontSizeRatio;
    final tw = _width(font, fs, disp);
    final bh = nameSize * kPt * kSookBoxHeightEm;
    final bw = math.max(bh * kSookBoxMinWidthRatio,
        tw + 2 * kSookBoxPaddingXEm * fs * kPt);
    final gap = nameSize * kPt * kSookBoxGapEm;
    return _SookMetrics(font, disp, fs, bw, bh, gap);
  }

  void _drawSookBox(PdfGraphics g, _SookMetrics m, double cxMm, double cyMm,
      PdfColor nameColor, double cardHMm) {
    final bw = m.bw;
    final bh = m.bh;
    final x = cxMm - bw / 2;
    final y = cyMm - bh / 2 + kSookBoxYAdjustMm;
    final border =
        kSookBoxBorderColor != null ? _color(kSookBoxBorderColor!) : nameColor;
    final lineW = kSookBoxBorderWidthPx * kPx;
    final fill = kSookBoxFillColor != null ? _color(kSookBoxFillColor!) : null;
    // الحد بيترسم نص جوه ونص بره، فبنقلّص المستطيل بنصف السُمك عشان الأبعاد تفضل زي ما هي
    final inset = lineW > 0 ? lineW / 2 : 0.0;
    final radius = math.min(math.min(bh * kSookBoxRadiusRatio, bh / 2), bw / 2) -
        inset;
    g.saveContext();
    if (fill != null) g.setFillColor(fill);
    if (lineW > 0) {
      g.setStrokeColor(border);
      g.setLineWidth(lineW * PdfPageFormat.mm);
    }
    final rMm = math.max(radius, 0.0) * PdfPageFormat.mm;
    final boxW = bw - 2 * inset;
    final boxH = bh - 2 * inset;
    g.drawRRect((x + inset) * PdfPageFormat.mm,
        (_flipH - (y + inset + boxH)) * PdfPageFormat.mm,
        boxW * PdfPageFormat.mm, boxH * PdfPageFormat.mm, rMm, rMm);
    if (fill != null && lineW > 0) {
      g.fillAndStrokePath();
    } else if (fill != null) {
      g.fillPath();
    } else if (lineW > 0) {
      g.strokePath();
    }
    g.restoreContext();
    final color = kSookFontColor != null ? _color(kSookFontColor!) : nameColor;
    final ty = cyMm - bh / 2 + kSookTextYAdjustMm;
    _drawText(g, m.disp, m.font, m.fs, color, cxMm, ty, bh, cardHMm,
        fakeBold: true);
  }

  /// خط الإيموجي لو موجود وفيه كل الرموز المطلوبة، وإلا null (زي emoji_font في السكربت).
  PdfFont? _emojiFontFor(String emojiTxt) {
    final f = fonts.notoEmoji;
    if (f == null || emojiTxt.isEmpty) return null;
    for (final r in emojiTxt.runes) {
      if (!f.isRuneSupported(r)) return null;
    }
    return f;
  }

  bool _isLandscape(Map<String, dynamic> record) {
    if (record["force_landscape"] == true) return true;
    if (record["force_portrait"] == true) return false;
    if (!kLandscapeEnabled) return false;
    final n = _landscapeLineCount(record);
    if (n > kLandscapeMaxLines + 1) return false;
    // سطر زيادة واحد بس ممكن يتعوّض بتصغير العنوان لو المحتوى دخل المساحة
    final tSize = n > kLandscapeMaxLines ? kTitleSizePtLandscapeShrink : null;
    return _bodyHeightMm(record, titleSize: tSize) <= kLandscapeBandHeightMm;
  }

  /// ارتفاع جسم الصفحة بالمليمتر لو اترسم فعليًا
  double _bodyHeightMm(Map<String, dynamic> record, {double? titleSize}) {
    final items = _bodyItems(record, true, _contentWidthMm(true),
        titleSize: titleSize);
    return items.fold<double>(0, (a, it) => a + it.mt + it.h + it.mb);
  }

  /// عدد السطور اللي بتتطبع فعليًا في جسم صفحة العرض.
  /// بيتحسب بنفس عرض الطباعة: العنوان بعرض المحتوى كامل، الأسماء بعد خصم مربع الصك،
  /// والدعاء بـ 92% من العرض. الدعاء بيتحسب سطر واحد لحد سطرين، ومن ٣ سطور بسطوره.
  int _landscapeLineCount(Map<String, dynamic> record) {
    final cwid = _contentWidthMm(true);
    var n = 0;
    if (str_(record["coop"]).trim().isNotEmpty) n += 1;

    final tSize = _fsize(kTitleSizePt, kTitleSizePtLandscape, true);
    n += _wrap(titleSentence(record), fonts.cairoBlack, tSize, cwid).length;

    final donors = (record["donors"] as List?) ?? [];
    final nSize = _fsize(kNameSizePt, kNameSizePtLandscape, true);
    for (var i = 0; i < donors.length; i++) {
      final d = donors[i] as Map<String, dynamic>;
      final line = donorLine(d, i == 0);
      if (line.isEmpty) continue;
      final sm = _sookMetrics(d, nSize);
      final avail = cwid - (sm != null ? sm.bw + sm.gap : 0);
      n += _wrap(line, fonts.notoKufi, nSize, avail).length;
    }

    final notes = notesLines(record);
    if (notes.isNotEmpty) {
      final pSize = _fsize(kNotesSizePt, kNotesSizePtLandscape, true);
      final maxW = cwid * kNotesMaxWidthPct / 100;
      final emojiTxt = kNotesEmoji.trim();
      final efont = _emojiFontFor(emojiTxt);
      final prefix = efont != null
          ? _width(efont, pSize, emojiTxt) + _width(fonts.changa, pSize, " ")
          : 0.0;
      var rendered = 0;
      for (var i = 0; i < notes.length; i++) {
        var w = _wrap(notes[i], fonts.changa, pSize, maxW);
        if (i == 0 &&
            efont != null &&
            w.isNotEmpty &&
            _width(fonts.changa, pSize, w[0]) + prefix > maxW) {
          w = _wrap(notes[i], fonts.changa, pSize, maxW - prefix);
        }
        rendered += w.length;
      }
      n += rendered <= 2 ? 1 : rendered;
    }
    return n;
  }

  // ---------- الرسم ----------
  // كل الإحداثيات هنا y-down بالملّي داخل الكارت (W×H)، والتحويل لإحداثيات PDF
  // (y-up بالنقاط) بيحصل لحظة الرسم. للصفحة المتلفلفة بنرسم في نفس إحداثيات
  // الكارت بعد تحويل المصفوفة، زي fpdf2 rotation(90, 0, pivot).

  void _drawText(PdfGraphics g, String display, PdfFont font, double sizePt,
      PdfColor color, double xCenterMm, double yTopMm, double lineHMm,
      double cardHMm,
      {bool fakeBold = false}) {
    final text = _prep(display, font);
    final wMm = font.stringMetrics(text).advanceWidth * sizePt * kPt;
    // الـ baseline جوه السطر — نفس حساب fpdf2 cell: y + h/2 + 0.3 × حجم الخط
    final baseDownMm = yTopMm + lineHMm / 2 + sizePt * kPt * 0.3;
    final x = (xCenterMm - wMm / 2) * PdfPageFormat.mm;
    final y = (cardHMm - baseDownMm) * PdfPageFormat.mm;
    g.setFillColor(color);
    if (fakeBold) {
      g.saveContext();
      g.setStrokeColor(color);
      g.setLineWidth(sizePt * kFakeBoldStroke);
      g.drawString(font, sizePt, text, x, y,
          mode: PdfTextRenderingMode.fillAndStroke);
      g.restoreContext();
    } else {
      g.drawString(font, sizePt, text, x, y);
    }
  }

  double _drawHeader(PdfGraphics g, Map<String, dynamic> record, bool land,
      double cl, double cr, double top, double cardHMm) {
    final black = _color(kTextColor);
    final headFont = fonts.segoeBold;
    final orgFont = fonts.tajawalBold;

    // التواصل (يسار)
    final cSize = _fsize(kContactSizePt, kContactSizePtLandscape, land);
    final cLh = cSize * kPt * kContactLineHeight;
    final phones = phonesFor(record);
    final label = shapeText(CONTACT_LABEL);
    final cLines = [label, ...phones];
    final cMarginTop = kContactTopAdjustEm * cSize * kPt;
    final gap = land ? kContactFrameGapMmLandscape : kContactFrameGapMm;
    final cW = cLines.map((t) => _width(headFont, cSize, t)).reduce(math.max);
    // الحافة الداخلية للإطار (يسار) + المسافة الفاضية + نص عرض التواصل
    final frameInnerLeft = cl - _parsePaddingMm(kFramePadding)[3];
    final cCx = frameInnerLeft + gap + cW / 2;
    for (var i = 0; i < cLines.length; i++) {
      _drawText(g, cLines[i], headFont, cSize, black, cCx,
          top + cMarginTop + i * cLh, cLh, cardHMm);
    }

    // الوسط: الكود + اسم المؤسسة
    final code = str_(record["code"]).trim();
    final codeSize = _fsize(kCodeSizePt, kCodeSizePtLandscape, land);
    final orgSize = _fsize(kOrgSizePt, kOrgSizePtLandscape, land);
    final codeH = codeSize * kPt * kNormalLineHeight;
    final orgH = orgSize * kPt * kNormalLineHeight;
    final codeMb =
        land ? kCodeMarginBottomMmLandscape : kCodeMarginBottomMm;
    final centerH = orgH + (code.isNotEmpty ? codeH + codeMb : 0);

    // اللوجو (يمين): علامة الموقع + نص "أمة واحدة" تحتها — زي logo.jpg في الديسكتوب
    var logoH = 0.0;
    final logo = _logoFor(record);
    if (logo != null) {
      const logoW = kLogoWidthMm;
      final imgH = logoW * (logo.height / logo.width);
      final txtSize = _fsize(11.0, 11.0, land);
      final txtH = txtSize * kPt * kNormalLineHeight;
      const gap = 1.0;
      g.drawImage(logo, (cr - logoW) * PdfPageFormat.mm,
          (cardHMm - top - imgH) * PdfPageFormat.mm,
          logoW * PdfPageFormat.mm, imgH * PdfPageFormat.mm);
      logoH = imgH;
    }
    final headerH = [logoH, cMarginTop + cLh * cLines.length, centerH]
        .reduce((a, b) => a > b ? a : b);
    final mid = (cl + cr) / 2;
    var y = top + (headerH - centerH) / 2;
    if (code.isNotEmpty) {
      _drawText(g, code, headFont, codeSize, black, mid, y, codeH, cardHMm);
      y += codeH + codeMb;
    }
    _drawText(g, shapeText(orgNameFor(record)), orgFont, orgSize, black, mid,
        y, orgH, cardHMm);
    return top + headerH;
  }

  void _drawCard(PdfGraphics g, Map<String, dynamic> record, bool land,
      double W, double H) {
    // الإطار
    final pad = kCardOuterPaddingPx * kPx;
    final bw = kFrameBorderWidthPx * kPx;
    final fx = pad, fy = pad, fw = W - 2 * pad, fh = H - 2 * pad;
    g.saveContext();
    g.setStrokeColor(_color(kFrameBorderColor));
    g.setLineWidth(bw * PdfPageFormat.mm);
    final r = (kFrameRadiusPx * kPx - bw / 2).clamp(0.0, double.infinity);
    g.drawRRect(
        (fx + bw / 2) * PdfPageFormat.mm,
        (_flipH - (fy + fh - bw / 2)) * PdfPageFormat.mm,
        (fw - bw) * PdfPageFormat.mm,
        (fh - bw) * PdfPageFormat.mm,
        r * PdfPageFormat.mm,
        r * PdfPageFormat.mm);
    g.strokePath();
    g.restoreContext();

    final p = _parsePaddingMm(kFramePadding);
    final cl = fx + bw + p[3];
    final cr = fx + fw - bw - p[1];
    final ct = fy + bw + p[0];
    final cb = fy + fh - bw - p[2];
    final cwid = cr - cl;

    final headerBottom = _drawHeader(g, record, land, cl, cr, ct, _flipH);

    // الجسم
    final topPad = land ? kBodyTopPaddingMmLandscape : kBodyTopPaddingMm;
    final bandTop = headerBottom + topPad;
    final bandBottom = (fy + fh - bw) - kLandscapeBottomReserveMm;
    var items = _bodyItems(record, land, cwid);
    var total = items.fold<double>(0, (a, it) => a + it.mt + it.h + it.mb);
    if (land && total > bandBottom - bandTop) {
      // المحتوى أطول من المساحة: نصغّر العنوان بس عشان الصفحة تفضل بالعرض ومتوسّطة
      final shrunk = _bodyItems(record, land, cwid,
          titleSize: kTitleSizePtLandscapeShrink);
      final st = shrunk.fold<double>(0, (a, it) => a + it.mt + it.h + it.mb);
      if (st < total) {
        items = shrunk;
        total = st;
      }
    }
    var y = bandTop;
    if (land) {
      final free = bandBottom - y - total;
      if (free > 0) y += free / 2 - kLandscapeCenterInkAdjustMm;
    }
    final cx = (cl + cr) / 2;
    for (final it in items) {
      y += it.mt;
      it.draw(cx, y);
      y += it.h + it.mb;
    }
  }

  List<_BodyItem> _bodyItems(
      Map<String, dynamic> record, bool land, double cwid,
      {double? titleSize}) {
    final items = <_BodyItem>[];
    final donors = (record["donors"] as List?) ?? [];
    final g0 = _currentGraphics!;

    // التعاون
    final coop = str_(record["coop"]).trim();
    if (coop.isNotEmpty) {
      final font = fonts.alexandria;
      final size = _fsize(kCoopSizePt, kCoopSizePtLandscape, land);
      final lh = size * kPt * kNormalLineHeight;
      final lab = shapeText(COOP_LABEL);
      final val = shapeText(coop);
      final wl = _width(font, size, lab);
      final wv = _width(font, size, val);
      final gap = _width(font, size, " ");
      items.add(_BodyItem(0, kCoopMarginBottomMm, lh, (cx, y) {
        final total = wl + gap + wv;
        final right = cx + total / 2;
        _drawText(g0, lab, font, size, _color(kCoopLabelColor),
            right - wl / 2, y, lh, _cardH);
        _drawText(g0, val, font, size, _color(kCoopColor),
            right - wl - gap - wv / 2, y, lh, _cardH);
      }));
    }

    // العنوان
    {
      final font = fonts.cairoBlack;
      final size = titleSize ?? _fsize(kTitleSizePt, kTitleSizePtLandscape, land);
      final lh = size * kPt * kTitleLineHeight;
      final lines = _wrap(titleSentence(record), font, size, cwid);
      final color = _color(kTitleColor);
      items.add(_BodyItem(0, kTitleMarginBottomMm, lh * lines.length, (cx, y) {
        for (var i = 0; i < lines.length; i++) {
          _drawText(g0, lines[i], font, size, color, cx, y + i * lh, lh, _cardH);
        }
      }));
    }

    // أسماء المتبرعين
    {
      final font = fonts.notoKufi;
      final size = _fsize(kNameSizePt, kNameSizePtLandscape, land);
      final lh = size * kPt * kNameLineHeight;
      for (var i = 0; i < donors.length; i++) {
        final d = donors[i] as Map<String, dynamic>;
        final line = donorLine(d, i == 0);
        if (line.isEmpty) continue;
        final female = str_(d["gender"]).trim() == "أنثى";
        final color = _color(female ? kFemaleColor : kMaleColor);
        final sm = _sookMetrics(d, size); // null لو مفيش صكوك
        final avail = cwid - (sm != null ? sm.bw + sm.gap : 0);
        final lines = _wrap(line, font, size, avail);
        items.add(_BodyItem(kNameMarginMm, kNameMarginMm, lh * lines.length,
            (cx, y) {
          final last = lines.length - 1;
          for (var j = 0; j < lines.length; j++) {
            final ly = y + j * lh;
            if (sm != null && j == last) {
              // آخر سطر من الاسم + المربع بيتوسّطوا مع بعض ككتلة واحدة
              final tw = _width(font, size, lines[j]);
              final total = tw + sm.gap + sm.bw;
              final right = cx + total / 2;
              double nameCx, boxCx;
              if (kSookBoxSide == "right") {
                boxCx = right - sm.bw / 2;
                nameCx = right - sm.bw - sm.gap - tw / 2;
              } else {
                nameCx = right - tw / 2;
                boxCx = right - tw - sm.gap - sm.bw / 2;
              }
              _drawText(g0, lines[j], font, size, color, nameCx, ly, lh,
                  _cardH,
                  fakeBold: true);
              _drawSookBox(g0, sm, boxCx, ly + lh / 2, color, _cardH);
            } else {
              _drawText(g0, lines[j], font, size, color, cx, ly, lh, _cardH,
                  fakeBold: true);
            }
          }
        }));
      }
    }

    // الملاحظات / الدعاء
    final notes = notesLines(record);
    if (notes.isNotEmpty) {
      final font = fonts.changa;
      final size = _fsize(kNotesSizePt, kNotesSizePtLandscape, land);
      final lh = size * kPt * kNotesLineHeight;
      final maxW = cwid * kNotesMaxWidthPct / 100;
      final emojiTxt = kNotesEmoji.trim();
      final efont = _emojiFontFor(emojiTxt);
      final ew = efont != null ? _width(efont, size, emojiTxt) : 0.0;
      final prefix = efont != null ? ew + _width(font, size, " ") : 0.0;
      final lines = <String>[];
      for (var idx = 0; idx < notes.length; idx++) {
        var wrapped = _wrap(notes[idx], font, size, maxW);
        if (idx == 0 &&
            efont != null &&
            wrapped.isNotEmpty &&
            _width(font, size, wrapped[0]) + prefix > maxW) {
          wrapped = _wrap(notes[idx], font, size, maxW - prefix); // سيب مكان للرمز
        }
        lines.addAll(wrapped);
      }
      final color = _color(kNotesColor);
      items.add(_BodyItem(kNotesMarginTopMm, 0, lh * lines.length, (cx, y) {
        for (var j = 0; j < lines.length; j++) {
          final yy = y + j * lh;
          if (j == 0 && efont != null) {
            // الرمز في أول السطر (أقصى اليمين) والنص بعده ناحية اليسار
            final tw = _width(font, size, lines[j]);
            final right = cx + (tw + prefix) / 2;
            _drawText(g0, emojiTxt, efont, size, color, right - ew / 2, yy, lh,
                _cardH);
            _drawText(g0, lines[j], font, size, color,
                right - prefix - tw / 2, yy, lh, _cardH,
                fakeBold: true);
          } else {
            _drawText(g0, lines[j], font, size, color, cx, yy, lh, _cardH,
                fakeBold: true);
          }
        }
      }));
    }
    return items;
  }

  PdfGraphics? _currentGraphics;
  double _cardH = 0;
  // قيمة قلب محور Y: 297 للواقف، 0 للمتلفلف (fpdf2 بيرسم تحت الصفحة واللفة بترجعه)
  double _flipH = 0;

  void addRecord(Map<String, dynamic> record) {
    final page = PdfPage(doc,
        pageFormat: PdfPageFormat(kPageWidthMm * PdfPageFormat.mm,
            kPageHeightMm * PdfPageFormat.mm,
            marginAll: 0));
    final g = page.getGraphics();
    _currentGraphics = g;
    final land = _isLandscape(record);
    final rotated = land && kLandscapeRotatedOnPortrait;
    final W = (land ? kPageHeightMm : kPageWidthMm).toDouble();
    final H = (land ? kPageWidthMm : kPageHeightMm).toDouble();
    _flipH = rotated ? 0.0 : H;
    _cardH = _flipH;
    if (rotated) {
      g.saveContext();
      // مطابق fpdf2 rotation(90, 0, PAGE_HEIGHT): الرسم بينزل عند y سالب
      // (تحت الصفحة) ومصفوفة cm [0 1 -1 0 0 0] بتلّفه مكانه على الورقة.
      g.setTransform(
          Matrix4(0, 1, 0, 0, -1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1));
    }
    _drawCard(g, record, land, W, H);
    if (rotated) g.restoreContext();
    _currentGraphics = null;
  }

  Future<Uint8List> save() => doc.save();
}

class _SookMetrics {
  _SookMetrics(this.font, this.disp, this.fs, this.bw, this.bh, this.gap);
  final PdfFont font;
  final String disp;
  final double fs;
  final double bw;
  final double bh;
  final double gap;
}

class _BodyItem {
  _BodyItem(this.mt, this.mb, this.h, this.draw);
  final double mt;
  final double mb;
  final double h;
  final void Function(double cx, double y) draw;
}
