// ============================================================
// main_max (donor_patched8) — faithful Dart port of the data layer
// Ported function-by-function from the Python source. No tkinter,
// no neonize (listening removed at Islam's request).
// ============================================================
library engine;

import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'rust/rust_core.dart';

part 'engine_helpers.dart';
part 'engine_data.dart';
part 'engine_core.dart';
part 'engine_donor.dart';
part 'engine_start.dart';
part 'engine_record.dart';
part 'engine_pipeline.dart';
part 'engine_rust.dart';
part 'engine_store.dart';
part 'engine_display.dart';
