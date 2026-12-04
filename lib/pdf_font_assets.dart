// تحميل خطوط الـ PDF من أصول التطبيق (Flutter assets).
import 'package:flutter/services.dart' show rootBundle;

import 'pdf_builder.dart';

Future<DonorPdfBuilder> loadPdfBuilder() => DonorPdfBuilder.create(
    (name) => rootBundle.load("assets/fonts/$name"));
