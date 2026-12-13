// ============================================================
// حالة التطبيق ومساعداته: التخزين، الأكواد، العرض، الثوابت.
// التحليل نفسه بقى في كور الراست بس (rust/engine_rust.dart).
// ============================================================
library state;

import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:flutter/services.dart';

import 'rust/codes_bridge.dart';
import 'rust/engine_rust.dart';

part 'helpers.dart';
part 'data.dart';
part 'codes.dart';
part 'store.dart';
part 'display.dart';
