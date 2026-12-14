// مكدس تراجع واحد لكل خطوات البرنامج على الموبايل:
// إضافة سجل، اعتماد، حذف/استرجاع، تعديل، وأي تغيير في القوائم أو أرقام API.
// الرفع على الموقع مش داخل (مش رجوع سهل).
//
// الطريقة: بناخد لقطة من ملف السجلات وملف القوائم قبل التعديل، والتراجع بيرجّع
// الملفين زي ما كانوا. نفس ملفات الحالة اللي الكور بيقراها، فمفيش نسخة تانية.
import 'dart:io';

import 'package:flutter/foundation.dart';

import 'engine/engine.dart';

typedef UndoRun = Future<void> Function();

/// لقطة من ملفات الحالة قبل التعديل.
class UndoSnapshot {
  const UndoSnapshot(this.records, this.lists);
  final String? records;
  final String? lists;
}

class AppUndo {
  AppUndo._();

  /// أقصى عمق للمكدس (أقدم خطوة بتتشال لما نعديه).
  static const int maxDepth = 50;

  static final List<({String label, UndoSnapshot? snap, UndoRun? run})> _stack =
      [];

  /// عمق المكدس — الواجهة بتسمع عليه عشان الزرار يبقى باهت لما يفضى.
  static final ValueNotifier<int> depth = ValueNotifier<int>(0);

  /// اسم آخر خطوة (بيظهر في التلميح).
  static final ValueNotifier<String> label = ValueNotifier<String>('');

  static String? _read(String? path) {
    if (path == null || path.isEmpty) return null;
    try {
      final f = File(path);
      if (!f.existsSync()) return null;
      return f.readAsStringSync();
    } catch (_) {
      return null;
    }
  }

  /// لقطة من السجلات والقوائم (بتتنادى قبل أي تعديل).
  static UndoSnapshot snapshotFiles() {
    String? json;
    String? options;
    try {
      json = getPaths()["json"];
      options = getPaths()["options_json"];
    } catch (_) {}
    return UndoSnapshot(_read(json), _read(options));
  }

  /// تسجيل خطوة تراجع بلقطة ملفات.
  static void pushSnapshot(String what, UndoSnapshot snap) {
    push(what, () async {
      final json = getPaths()["json"] ?? "";
      if (snap.records != null && json.isNotEmpty) {
        File(json).writeAsStringSync(snap.records!, flush: true);
      }
      final options = getPaths()["options_json"] ?? "";
      if (snap.lists != null && options.isNotEmpty) {
        File(options).writeAsStringSync(snap.lists!, flush: true);
      }
    });
  }

  /// تسجيل خطوة تراجع بدالة بترجّع الحالة بنفسها.
  static void push(String what, UndoRun run) {
    _stack.add((label: what, snap: null, run: run));
    if (_stack.length > maxDepth) _stack.removeAt(0);
    _sync();
  }

  static void _sync() {
    depth.value = _stack.length;
    label.value = _stack.isEmpty ? '' : _stack.last.label;
  }

  static bool get canUndo => _stack.isNotEmpty;

  /// تراجع عن آخر خطوة. بيرجّع اسم الخطوة اللي اترجعت (أو null لو مفيش).
  static Future<String?> undoLast() async {
    if (_stack.isEmpty) return null;
    final step = _stack.removeLast();
    try {
      await step.run?.call();
    } catch (_) {}
    _sync();
    return step.label;
  }

  static void clear() {
    _stack.clear();
    _sync();
  }
}
