import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:flutter/gestures.dart';

import 'package:file_selector/file_selector.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:image_picker/image_picker.dart';
import 'package:path_provider/path_provider.dart';
import 'package:share_plus/share_plus.dart';

import 'add_tab.dart';
import 'creds.dart';
import 'crop_screen.dart';
import 'engine/engine.dart';
import 'login_screen.dart';
import 'undo.dart';
import 'upload_client.dart';
import 'upload_tab.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await loadGeneratedMemory();
  final loaded = initEngine();
  runApp(loaded ? const DonorApp() : const CoreLoadErrorApp());
}

/// شاشة عربية واضحة بدل ما التطبيق يقع لو مكتبة محرك الراست ما اتحمّلتش.
class CoreLoadErrorApp extends StatelessWidget {
  const CoreLoadErrorApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'أمة واحدة',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        useMaterial3: true,
        fontFamily: 'sans',
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF1B5E20)),
      ),
      builder: (context, child) =>
          Directionality(textDirection: TextDirection.rtl, child: child!),
      home: Scaffold(
        body: SafeArea(
          child: Center(
            child: Padding(
              padding: const EdgeInsets.all(24),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Icon(Icons.error_outline,
                      size: 64, color: Colors.red.shade400),
                  const SizedBox(height: 16),
                  const Text(
                    'محرك التحليل ما اتحمّلش',
                    style:
                        TextStyle(fontSize: 22, fontWeight: FontWeight.bold),
                    textAlign: TextAlign.center,
                  ),
                  const SizedBox(height: 12),
                  const Text(
                    'محرك التحليل (Rust) اللي بيقرأ رسائل الواتساب مش موجود على الجهاز ده، '
                    'فالتطبيق مش هيقدر يحلل أي رسالة.',
                    style: TextStyle(fontSize: 16, height: 1.6),
                    textAlign: TextAlign.center,
                  ),
                  const SizedBox(height: 12),
                  const Text(
                    'اقفل التطبيق وافتحه تاني. لو الرسالة دي ظهرت تاني، نزّل نسخة التطبيق من جديد.',
                    style: TextStyle(fontSize: 15, height: 1.6),
                    textAlign: TextAlign.center,
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class DonorApp extends StatelessWidget {
  const DonorApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'أمة واحدة',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        useMaterial3: true,
        fontFamily: 'sans',
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF1B5E20)),
      ),
      builder: (context, child) =>
          Directionality(textDirection: TextDirection.rtl, child: child!),
      home: const MainScreen(),
    );
  }
}

class MainScreen extends StatefulWidget {
  const MainScreen({super.key});

  @override
  State<MainScreen> createState() => _MainScreenState();
}

class _MainScreenState extends State<MainScreen> {
  int _tab = 0;
  bool _ready = false;
  bool _hasCreds = false;
  bool _skippedLogin = false;
  final GlobalKey<_HomeTabState> _homeKey = GlobalKey();
  final GlobalKey<RecordsTabState> _recordsKey = GlobalKey();
  final GlobalKey<AddTabState> _addKey = GlobalKey();
  final GlobalKey<UploadTabState> _uploadKey = GlobalKey();

  void _reloadRecords() => _recordsKey.currentState?.reload();

  void _editRecord(int originalIndex, Map<String, dynamic> record) {
    _addKey.currentState?.startEdit(originalIndex, record);
    setState(() => _tab = 0);
  }

  void _uploadSelected(List<int> numbers) {
    _uploadKey.currentState?.prefillScatter(numbers);
    setState(() => _tab = 3);
  }

  @override
  void initState() {
    super.initState();
    _init();
  }

  Future<void> _init() async {
    final dir = await getApplicationDocumentsDirectory();
    setAppDir(dir.path);
    loadCoreLists();
    loadRules();
    loadMemory();
    ensureOptionsFile();
    // «بالتعاون مع» اللي المستخدم غيّره بنفسه بيفضل للجلسة بس
    clearBatchCoopOnStart();
    final creds = await CredsStore.load();
    setState(() {
      _hasCreds = creds != null;
      _ready = true;
    });
  }

  @override
  Widget build(BuildContext context) {
    if (!_ready) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }
    if (!_hasCreds && !_skippedLogin) {
      return LoginScreen(
        allowSkip: true,
        onDone: (loggedIn) async {
          final creds = await CredsStore.load();
          setState(() {
            _hasCreds = creds != null;
            _skippedLogin = true;
          });
        },
      );
    }
    return Scaffold(
      body: IndexedStack(
        index: _tab,
        children: [
          AddTab(key: _addKey, onSaved: _reloadRecords),
          HomeTab(key: _homeKey, onSaved: _reloadRecords),
          RecordsTab(
              key: _recordsKey,
              onEdit: _editRecord,
              onUploadSelected: _uploadSelected),
          UploadTab(key: _uploadKey, onChanged: _reloadRecords),
          const ListsTab(),
        ],
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _tab,
        onDestinationSelected: (i) {
          setState(() => _tab = i);
          if (i == 2) _recordsKey.currentState?.reload();
          if (i == 3) _uploadKey.currentState?.reload();
        },
        destinations: const [
          NavigationDestination(icon: Icon(Icons.add_circle_outline), label: 'إضافة'),
          NavigationDestination(icon: Icon(Icons.auto_fix_high), label: 'تهيئة'),
          NavigationDestination(icon: Icon(Icons.list_alt), label: 'السجل'),
          NavigationDestination(icon: Icon(Icons.cloud_upload_outlined), label: 'رفع'),
          NavigationDestination(icon: Icon(Icons.tune), label: 'قوائم'),
        ],
      ),
    );
  }
}

// =====================================================================
// الرئيسية: لصق -> تحليل -> بطاقات -> اعتماد
// =====================================================================

class HomeTab extends StatefulWidget {
  const HomeTab({super.key, required this.onSaved});
  final VoidCallback onSaved;

  @override
  State<HomeTab> createState() => _HomeTabState();
}

class _HomeTabState extends State<HomeTab> {
  final _ctrl = TextEditingController();
  List<Map<String, dynamic>> _records = [];
  int _ignored = 0;
  bool _analyzed = false;
  bool _busy = false;
  final Set<int> _approved = {};
  // الموبايل مالوش وكيل/متعاون للباتش: الحقول اتشالت من الشاشة.
  // لو فيه قيمة متخزنة قديمة في options.batch_agent، الكور لسه بيستخدمها
  // زي ما هي (مفيش أي كسر للتحليل أو الطباعة أو الرفع).

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  Future<void> _analyze() async {
    if (_busy) return;
    final text = _ctrl.text;
    if (text.trim().isEmpty) return;
    // بنقفل الزر ونعرض مؤشر انتظار قبل ما التحليل يبدأ،
    // والتحليل نفسه شغال بره الـ UI thread (isolate) فالشاشة ما بتتجمدش.
    setState(() => _busy = true);
    try {
      final res = await parseAllAsync(text, startNo: 1);
      if (!mounted) return;
      writeExcluded();
      setState(() {
        _records = res.$1;
        _ignored = res.$2;
        _analyzed = true;
        _approved.clear();
      });
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _paste() async {
    final data = await Clipboard.getData(Clipboard.kTextPlain);
    if (data?.text != null) {
      _ctrl.text = data!.text!;
    }
  }

  Future<void> _approve(int idx) async {
    final rec = _records[idx];
    final donors = (rec['donors'] as List).cast<Map<String, dynamic>>();
    // نافذة اختيار النوع لكل متبرع
    final genders = await showDialog<List<String>>(
      context: context,
      builder: (ctx) => GenderDialog(donors: donors),
    );
    if (genders == null) return;
    for (var i = 0; i < donors.length; i++) {
      // النوع المختار بيظبط كل كلام المتبرع: الترحم بعد الاسم + اللقب + التمييز
      applyDonorGenderTexts(donors[i], genders[i], rec);
      final name = str_(donors[i]['name']);
      if (firstNameRaw(name).isNotEmpty && (genders[i] == 'ذكر' || genders[i] == 'أنثى')) {
        rememberGender(name, genders[i]);
      }
      donors[i].remove('hint');
    }
    // الكارت يتعاد رسمه فورًا بالنوع الجديد قبل الحفظ، عشان النص يتغيّر
    // قدام المستخدم لحظة ما نافذة النوع تتقفل (مش مستني الحفظ).
    if (mounted) setState(() {});
    // الحالة: مفيش تنبيهات = معتمد، غير كده = مراجعة
    final flags = (rec['flags'] as List).cast<String>();
    rec['status'] = flags.isEmpty ? 'معتمد' : 'مراجعة';
    // الملاحظات بتتخزن body_text
    rec['body_text'] = ((rec['notes'] as List?) ?? []).cast<String>().join('\n');
    rec.remove('notes');
    rec['timestamp'] = DateTime.now().toIso8601String().split('.').first;
    final undoSnap = AppUndo.snapshotFiles();
    final result = appendRecord(rec);
    if (result.$1) AppUndo.pushSnapshot('اعتماد سجل', undoSnap);
    if (!mounted) return;
    if (result.$1) {
      setState(() => _approved.add(idx));
      widget.onSaved();
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
            content: Text(result.$2 == 'txt_error'
                ? 'اتحفظ في JSON بس - في مشكلة في ملف TXT'
                : 'السجل اتحفظ (${rec['status']})')),
      );
    } else if (result.$2 == 'duplicate') {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('السجل ده موجود قبل كده في السجل')),
      );
    } else {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('مشكلة في الحفظ: ${result.$3}')),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    return SafeArea(
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(8),
            child: Row(
              children: [
                Expanded(
                  child: ElevatedButton.icon(
                    onPressed: _paste,
                    icon: const Icon(Icons.paste),
                    label: const Text('لصق'),
                  ),
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: FilledButton.icon(
                    onPressed: _busy ? null : _analyze,
                    icon: _busy
                        ? const SizedBox(
                            width: 18,
                            height: 18,
                            child: CircularProgressIndicator(strokeWidth: 2),
                          )
                        : const Icon(Icons.play_arrow),
                    label: const Text('تحليل'),
                  ),
                ),
              ],
            ),
          ),
          if (!_analyzed)
            Expanded(
              child: Padding(
                padding: const EdgeInsets.all(8),
                child: TextField(
                  controller: _ctrl,
                  maxLines: null,
                  expands: true,
                  textAlignVertical: TextAlignVertical.top,
                  decoration: const InputDecoration(
                    border: OutlineInputBorder(),
                    hintText: 'الصق نص الواتساب هنا ثم اضغط تحليل',
                  ),
                ),
              ),
            )
          else ...[
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 8),
              child: Row(
                children: [
                  Text('${_records.length} سجل' +
                      (_ignored > 0 ? ' - اتجاهل $_ignored رسالة' : '')),
                  const SizedBox(width: 8),
                  const Spacer(),
                  TextButton(
                    onPressed: () => setState(() => _analyzed = false),
                    child: const Text('رجوع للنص'),
                  ),
                ],
              ),
            ),
            Expanded(
              child: ListView.builder(
                itemCount: _records.length,
                itemBuilder: (ctx, i) {
                  final rec = _records[i];
                  final flags = (rec['flags'] as List).cast<String>();
                  final done = _approved.contains(i);
                  return Card(
                    margin: const EdgeInsets.all(8),
                    color: flags.isNotEmpty ? Colors.orange[50] : null,
                    child: Padding(
                      padding: const EdgeInsets.all(12),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          ...() {
                            final lines = approvalCardLines(rec);
                            final tail = <Widget>[
                              // أسباب المراجعة: علامة «مراجعة» + سطر صغير لكل سبب
                              // (مش بتمنع الاعتماد)
                              if (flags.isNotEmpty) ...[
                                const Divider(),
                                Container(
                                  padding: const EdgeInsets.symmetric(
                                      horizontal: 9, vertical: 1),
                                  decoration: BoxDecoration(
                                    color: const Color(0xFFFFF4D6),
                                    border:
                                        Border.all(color: const Color(0xFFF0DCAE)),
                                    borderRadius: BorderRadius.circular(999),
                                  ),
                                  child: const Text(
                                    "مراجعة",
                                    style: TextStyle(
                                        fontSize: 11,
                                        fontWeight: FontWeight.w800,
                                        color: Color(0xFF8A5A00)),
                                  ),
                                ),
                                const SizedBox(height: 4),
                                ...flags.map((f) => Padding(
                                      padding: const EdgeInsets.only(top: 2),
                                      child: Text(f,
                                          style: const TextStyle(
                                              fontSize: 11.5,
                                              height: 1.7,
                                              color: Color(0xFF8A6A2F))),
                                    )),
                              ],
                            ];
                            final all = [...lines, ...tail];
                            final action = done
                                ? const Text('✓ اتحفظ',
                                    style: TextStyle(color: Colors.green))
                                : FilledButton(
                                    onPressed: () => _approve(i),
                                    child: const Text('اعتماد'),
                                  );
                            if (all.isEmpty) return <Widget>[action];
                            // الزرار عائم أسفل الشمال ومبياخدش مساحة
                            return <Widget>[
                              Stack(
                                children: [
                                  ConstrainedBox(
                                    constraints: const BoxConstraints(
                                        minHeight: 40,
                                        minWidth: double.infinity),
                                    child: Column(
                                      crossAxisAlignment:
                                          CrossAxisAlignment.start,
                                      children: [
                                        for (var k = 0; k < all.length; k++)
                                          // آخر سطرين بيسيبوا مكان الزرار
                                          // (أقصى الشمال) والنص بيلف تحته
                                          k >= all.length - 2
                                              ? Padding(
                                                  padding:
                                                      const EdgeInsets.only(
                                                          left: 100),
                                                  child: all[k])
                                              : all[k],
                                      ],
                                    ),
                                  ),
                                  PositionedDirectional(
                                    end: 0,
                                    bottom: 0,
                                    child: action,
                                  ),
                                ],
                              ),
                            ];
                          }(),
                        ],
                      ),
                    ),
                  );
                },
              ),
            ),
          ],
        ],
      ),
    );
  }
}

// =====================================================================
// بطاقة الاعتماد: الوكيل | المتعاون / العدد والغرض والنية واللقب الأول / المتبرعون
// =====================================================================

/// فاصل "|" بين الوكيل والمتعاون (الشكل النهائي من إسلام: حرف الـ pipe)
Widget _vBar() {
  return const Text('|',
      style: TextStyle(
          color: Color(0xFF1B5E20),
          fontWeight: FontWeight.bold,
          fontSize: 16));
}

/// رقم بالخط العربي الهندي (٢ بدل 2) لعرض الصك على الكارت
String arabicNumeral(int n) => "$n".replaceAllMapped(
    RegExp(r"[0-9]"), (m) => "٠١٢٣٤٥٦٧٨٩"[int.parse(m.group(0)!)]);

List<Widget> approvalCardLines(Map<String, dynamic> rec) {
  final widgets = <Widget>[];
  final donors = (rec['donors'] as List?) ?? [];

  // السطر الأول: الوكيل، فاصل، المتعاون — بمسافات 10 بكسل
  final category = str_(rec['category']).trim();
  final coop = str_(rec['coop']).trim();
  // شيب «ترويسة يدوية»: جنب اسم الوكيل في نفس السطر، على شماله بـ15 بكسل
  Widget? chip;
  if (rec["agent_from_batch"] == true) {
    chip = Container(
      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 1),
      decoration: BoxDecoration(
        color: const Color(0xFFFFF4D6),
        border: Border.all(color: const Color(0xFFF0DCAE)),
        borderRadius: BorderRadius.circular(999),
      ),
      child: const Text(
        "ترويسة يدوية",
        style: TextStyle(
            fontSize: 11,
            fontWeight: FontWeight.bold,
            color: Color(0xFF6B4F00)),
      ),
    );
  }
  if (category.isNotEmpty || coop.isNotEmpty || chip != null) {
    widgets.add(Wrap(
      spacing: 10,
      runSpacing: 4,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (category.isNotEmpty)
              Text(category,
                  style: const TextStyle(fontWeight: FontWeight.bold)),
            if (chip != null) ...[const SizedBox(width: 15), chip],
          ],
        ),
        if (category.isNotEmpty && coop.isNotEmpty) _vBar(),
        if (coop.isNotEmpty) Text(coop),
      ],
    ));
  }

  // السطر الثاني: العدد (زي ما هو مكتوب في خانة الإضافة) والنوع — مسطّرين،
  // الغرض (بدون بالإطعام)، بنية (عادية) + النية (مسطّرة)،
  // عن (عادية) + اللقب الأول (مسطّر) — 10 بكسل بين العناصر
  const under = TextStyle(decoration: TextDecoration.underline);
  final qty = str_(rec['quantity']).trim();
  final animal = str_(rec['animal']).trim();
  final count = [qty, animal].where((x) => x.isNotEmpty).join(' ');
  var purpose = str_(rec['purpose']).trim();
  if (purpose.isEmpty) purpose = 'أضحية';
  // بالإطعام بتظهر مع عقيقة/نذر/صدقة من غير تسطير (زي الديسكتوب)
  final withEat = const {'عقيقة', 'نذر', 'صدقة'}.contains(purpose);
  final intention = str_(rec['intention']).trim();
  var t1 = str_(rec['title']).trim();
  if (t1.isNotEmpty &&
      norm(t1).contains(norm('المغفور')) &&
      !norm(t1).contains(norm('بإذن'))) {
    t1 += MARTYR_SUFFIX;
  }
  widgets.add(Padding(
    padding: const EdgeInsets.only(top: 4),
    child: Wrap(
      spacing: 10,
      runSpacing: 4,
      children: [
        if (count.isNotEmpty) Text(count, style: under),
        if (purpose.isNotEmpty)
          Text.rich(TextSpan(children: [
            TextSpan(text: purpose, style: under),
            if (withEat) const TextSpan(text: ' بالإطعام'),
          ])),
        if (intention.isNotEmpty)
          Text.rich(TextSpan(children: [
            const TextSpan(text: 'بنية '),
            TextSpan(text: intention, style: under),
          ])),
        // "عن" تظهر دايما حتى لو مفيش لقب أول ولا نية
        Text.rich(TextSpan(children: [
          TextSpan(
              text:
                  donors.length > 1 ? 'عن كلا من' : 'عن'),
          if (t1.isNotEmpty) TextSpan(text: ' $t1', style: under),
        ])),
      ],
    ),
  ));

  // سطور المتبرعين: اللقب الثاني ملزوق بالسلاش "/" وبعده مسافة واحدة ثم الاسم
  for (final d in donors) {
    final donor = d as Map<String, dynamic>;
    final name = str_(donor['name']).trim();
    final t2 = str_(donor['profession']).trim();
    final line = ((t2.isNotEmpty ? '$t2$TITLE2_SEPARATOR' : '') + name).trim();
    if (line.isEmpty) continue;
    // الصك: «٢ صك» رمادي صغير قبل الاسم في نفس السطر، ومن غير صك مفيش أي إضافة
    final sook = str_(donor['sook']).trim();
    final n = int.tryParse(sook);
    if (n != null && n > 0) {
      widgets.add(Text.rich(TextSpan(children: [
        TextSpan(
          text: "${arabicNumeral(n)} صك  ",
          style: const TextStyle(fontSize: 11.5, color: Color(0xFF8A9490)),
        ),
        TextSpan(text: line),
      ])));
    } else {
      widgets.add(Text(line));
    }
  }

  return widgets;
}

// =====================================================================
// نافذة اختيار نوع المتبرعين
// =====================================================================

class GenderDialog extends StatefulWidget {
  const GenderDialog({super.key, required this.donors});
  final List<Map<String, dynamic>> donors;

  @override
  State<GenderDialog> createState() => _GenderDialogState();
}

class _GenderDialogState extends State<GenderDialog> {
  late final List<String> _choices;

  @override
  void initState() {
    super.initState();
    _choices = [
      for (final d in widget.donors)
        str_(d['hint']) == 'ذكر' || str_(d['hint']) == 'أنثى'
            ? str_(d['hint'])
            : 'ذكر'
    ];
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('نوع المتبرعين'),
      content: SizedBox(
        width: double.maxFinite,
        child: ListView.builder(
          shrinkWrap: true,
          itemCount: widget.donors.length,
          itemBuilder: (ctx, i) {
            final d = widget.donors[i];
            return Padding(
              padding: const EdgeInsets.symmetric(vertical: 4),
              child: Row(
                children: [
                  Expanded(child: Text(str_(d['name']))),
                  ToggleButtons(
                    isSelected: [_choices[i] == 'ذكر', _choices[i] == 'أنثى'],
                    onPressed: (j) =>
                        setState(() => _choices[i] = j == 0 ? 'ذكر' : 'أنثى'),
                    borderRadius: BorderRadius.circular(8),
                    children: const [
                      Padding(
                          padding: EdgeInsets.symmetric(horizontal: 12),
                          child: Text('ذكر')),
                      Padding(
                          padding: EdgeInsets.symmetric(horizontal: 12),
                          child: Text('أنثى')),
                    ],
                  ),
                ],
              ),
            );
          },
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: const Text('إلغاء'),
        ),
        FilledButton(
          onPressed: () => Navigator.pop(context, _choices),
          child: const Text('تأكيد'),
        ),
      ],
    );
  }
}

// =====================================================================
// السجل
// =====================================================================

class RecordsTab extends StatefulWidget {
  const RecordsTab(
      {super.key, required this.onEdit, required this.onUploadSelected});

  final void Function(int originalIndex, Map<String, dynamic> record) onEdit;
  final void Function(List<int> numbers) onUploadSelected;

  @override
  State<RecordsTab> createState() => RecordsTabState();
}

class RecordsTabState extends State<RecordsTab> {
  List<Map<String, dynamic>> _records = [];
  String? _error;
  String _filter = 'الكل';
  // فلتر النوع: 0 الكل، 1 ذبائح بس، 2 أضاحي بس
  int _typeFilter = 0;
  // كروت الحيوانات المحددة في شريط الإجماليات (خروف/ماعز/بقرة)
  final Set<String> _animalSel = {};

  void _toggleAnimal(String key) {
    setState(() {
      if (!_animalSel.remove(key)) _animalSel.add(key);
    });
  }
  // السجلات المحددة بالكود — الضغط على أي سجل يحدده/يلغي تحديده
  final Set<String> _selected = {};

  @override
  void initState() {
    super.initState();
    reload();
  }

  void reload() {
    final lr = loadRecords();
    setState(() {
      _error = lr.$2;
      _records = (lr.$1 ?? []).reversed.toList();
      final codes = _records.map((r) => str_(r['code'])).toSet();
      _selected.removeWhere((c) => !codes.contains(c));
    });
  }

  String _code(Map<String, dynamic> r) => str_(r['code']);

  // ضغط مطوّل نص ثانية: Timer على Listener (مش بيدخل في تنافس الإيماءات
  // فمبيتأثرش بالسكرول أو الـInkWell). الاهتزاز في _toggleSelect عند التحديد بس.
  Timer? _lpTimer;
  Offset? _lpStart;
  bool _lpFired = false;
  static const _haptic = MethodChannel('donor_app/haptic');

  void _lpDown(PointerDownEvent e, Map<String, dynamic> rec) {
    _lpTimer?.cancel();
    _lpFired = false;
    _lpStart = e.position;
    _lpTimer = Timer(const Duration(milliseconds: 500), () {
      _lpFired = true;
      if (mounted) _toggleSelect(rec);
    });
  }

  void _lpMove(PointerMoveEvent e) {
    final st = _lpStart;
    if (st != null && (e.position - st).distance > 30) _lpCancel(fired: false);
  }

  void _lpCancel({bool fired = true}) {
    _lpTimer?.cancel();
    _lpTimer = null;
  }

  Future<void> _buzz() async {
    try {
      await _haptic.invokeMethod('vibrate', {'ms': 60});
    } catch (_) {
      try {
        await HapticFeedback.vibrate();
      } catch (_) {}
    }
  }

  @override
  void dispose() {
    _lpTimer?.cancel();
    super.dispose();
  }

  void _toggleSelect(Map<String, dynamic> rec) {
    final c = _code(rec);
    // اهتزاز عند التحديد بس، من غير اهتزاز عند إلغاء التحديد
    final adding = !_selected.contains(c);
    if (adding) _buzz();
    setState(() {
      if (adding) {
        _selected.add(c);
      } else {
        _selected.remove(c);
      }
    });
  }

  /// أرقام السجلات المحددة بترتيبها في الملف (١-based) لخانة المتفرقة
  List<int> _selectedNumbers() {
    final nums = <int>[];
    for (var i = 0; i < _records.length; i++) {
      if (_selected.contains(_code(_records[i]))) {
        nums.add(_records.length - i);
      }
    }
    nums.sort();
    return nums;
  }

  /// السجلات الظاهرة دلوقتي: فلتر الحالة + الوضع + كروت الحيوانات.
  /// (الكارت المختار بيعزل نوعه، وأكتر من كارت = الأنواع دي مع بعض، ومفيش كارت = الكل)
  List<Map<String, dynamic>> _visible() => filterRecords(_records,
      status: _filter, typeFilter: _typeFilter, animals: _animalSel);

  /// الحصر: بيتحسب على الظاهر دلوقتي (فالكروت بتتبع الفلتر)، ولما يكون في
  /// تحديد بيتحسب المحدد بس.
  Map<String, int> _totals() {
    final totals = {'خروف': 0, 'ماعز': 0, 'بقرة': 0};
    for (final r in _visible()) {
      if (_selected.isNotEmpty && !_selected.contains(_code(r))) continue;
      final animal = str_(r['animal']);
      if (!totals.containsKey(animal)) continue;
      totals[animal] = totals[animal]! + pyInt(r['quantity'] ?? 0);
    }
    return totals;
  }

  String _status(Map<String, dynamic> r) => recordStatus(r);

  static Color statusColor(String st) {
    switch (st) {
      case 'مرفوع':
        return const Color(0xFF1565C0);
      case 'محذوف':
        return const Color(0xFFC62828);
      case 'مراجعة':
        return const Color(0xFFE0A800);
      default:
        return const Color(0xFF2E7D32); // معتمد
    }
  }

  static const _dayNames = [
    'الاثنين', 'الثلاثاء', 'الأربعاء', 'الخميس', 'الجمعة', 'السبت', 'الأحد'
  ];

  static String _indic(int n) {
    const d = '٠١٢٣٤٥٦٧٨٩';
    return n.toString().split('').map((c) => d[int.parse(c)]).join();
  }

  /// "الخميس:٢٦/١٢/٣" — الأرقام بتتعرض سنة شمال ويوم يمين.
  static String dateLabel(String ts) {
    final t = DateTime.tryParse(ts);
    if (t == null) return '';
    return '${_dayNames[t.weekday - 1]}:${_indic(t.year % 100)}/${_indic(t.month)}/${_indic(t.day)}';
  }

  /// عمود أقصى الشمال: التاريخ فوق والحالة تحت.
  /// عرض عمود أقصى الشمال (التاريخ والحالة فوق، وأيقونات التعديل/الحذف في النص)
  static const double _edgeWidth = 96;

  Widget _leftEdge(Map<String, dynamic> rec, String status) {
    final date = dateLabel(str_(rec['timestamp']));
    return SizedBox(
      width: _edgeWidth,
      child: Text(date,
          textAlign: TextAlign.left,
          style: const TextStyle(fontSize: 11, color: Colors.black45)),
    );
  }

  Widget _statusEdge(String status) => SizedBox(
        width: _edgeWidth,
        child: Text('الحالة: $status',
            textAlign: TextAlign.left,
            style: TextStyle(
                color: statusColor(status),
                fontWeight: FontWeight.bold,
                fontSize: 13)),
      );

  Widget _card(Map<String, dynamic> rec, int n, String status) {
    final donors = ((rec['donors'] as List?) ?? []).cast<Map<String, dynamic>>();
    final qty = pyInt(rec['quantity'] ?? 1);
    final animal = str_(rec['animal']);
    final purpose = str_(rec['purpose']).isEmpty ? 'أضحية' : str_(rec['purpose']);
    final coop = str_(rec['coop']).trim();
    final lines = <String>[];
    for (var i = 0; i < donors.length; i++) {
      final l = donorLine(donors[i], i == 0);
      if (l.isNotEmpty) lines.add(l);
    }
    final notes = notesLines(rec);
    if (notes.isNotEmpty) {
      lines.add((NOTES_EMOJI + notes[0]).trim());
      lines.addAll(notes.sublist(1));
    }
    final slaughter = ((rec['slaughter'] as List?) ?? []).cast<String>();
    Widget row(String text, {Widget? endWidget}) => Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Expanded(child: Text(text)),
            if (endWidget != null) endWidget,
          ],
        );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Expanded(
              child: FittedBox(
                fit: BoxFit.scaleDown,
                alignment: AlignmentDirectional.centerStart,
                child: Text(
                  '$n: ${str_(rec['code'])}   ($qty $animal - $purpose)',
                  maxLines: 1,
                  softWrap: false,
                  style: const TextStyle(
                      fontWeight: FontWeight.bold, fontSize: 14),
                ),
              ),
            ),
          ],
        ),
        const SizedBox(height: 2),
        Row(
          children: [
            Text('${donors.length} متبرع'),
            if (coop.isNotEmpty) ...[
              const SizedBox(width: 10),
              _vBar(),
              const SizedBox(width: 10),
              Flexible(child: Text(coop)),
            ],
          ],
        ),
        for (var i = 0; i < lines.length; i++)
          row(lines[i]),
        const SizedBox(height: 6),
        Row(
          crossAxisAlignment: CrossAxisAlignment.center,
          children: [
            Flexible(
              fit: FlexFit.loose,
              child: Container(
                padding:
                    const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                decoration: BoxDecoration(
                  border: Border.all(color: Colors.black26),
                  borderRadius: BorderRadius.circular(8),
                ),
                child: slaughter.isEmpty
                    ? const Text('لا توجد توصيات ذبح',
                        style: TextStyle(color: Colors.black54, fontSize: 13))
                    : Text('توصيات الذبح: ${slaughter.join(" - ")}',
                        style: const TextStyle(fontSize: 13)),
              ),
            ),
          ],
        ),
      ],
    );
  }

  static final ButtonStyle _toolBtnStyle = OutlinedButton.styleFrom(
    padding: const EdgeInsets.symmetric(horizontal: 4),
    visualDensity: VisualDensity.compact,
  );

  Future<void> _export() async {
    final lr = loadRecords();
    final records = lr.$1 ?? [];
    if (records.isEmpty) return;
    final dir = await getTemporaryDirectory();
    final res = exportRecords(records, dir.path);
    if (!mounted) return;
    if (res.$1) {
      // ملف JSON حقيقي يتشارك زي أي ملف
      await Share.shareXFiles(
          [XFile(res.$2!.$2, mimeType: 'application/json')],
          subject: 'تصدير السجل',
          text: 'تصدير السجل');
    } else {
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text('فشل التصدير: ${res.$3}')));
    }
  }

  /// تصدير كل السجلات (كل الأيام + الأرشيف) في ملف واحد يمكن استرجاعه.
  Future<void> _exportFull() async {
    final dir = await getTemporaryDirectory();
    final res = exportFullBackup(dir.path);
    if (!mounted) return;
    if (res.$1) {
      await Share.shareXFiles([XFile(res.$2!, mimeType: 'application/json')],
          subject: 'نسخة كاملة من السجلات', text: 'نسخة كاملة من السجلات');
    } else {
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text('فشل التصدير: ${res.$3}')));
    }
  }

  /// استرجاع ملف نسخة كاملة: يضيف الناقص ولا يحذف شيئًا.
  Future<void> _restoreFull() async {
    try {
      const group = XTypeGroup(label: 'JSON', extensions: ['json']);
      final picked = await openFile(acceptedTypeGroups: const [group]);
      if (picked == null) return;
      final raw = await picked.readAsString();
      final decoded = jsonDecode(raw);
      if (decoded is! Map || str_(decoded['format']) != FULL_BACKUP_FORMAT) {
        if (!mounted) return;
        ScaffoldMessenger.of(context).showSnackBar(const SnackBar(
            content:
                Text('هذا الملف ليس نسخة كاملة. استخدم زر استيراد للسجلات.')));
        return;
      }
      final backup = Map<String, dynamic>.from(decoded);
      final count = (backup['records'] as List?)?.length ?? 0;
      final days = (backup['days'] as List?)?.length ?? 0;
      if (!mounted) return;
      final ok = await showDialog<bool>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: const Text('استرجاع نسخة كاملة'),
          content: Text(
              'سيتم استرجاع $count سجل من $days يوم. السجلات الموجودة لن تُحذف، وسيُضاف الناقص فقط. متأكد؟'),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(ctx, false),
                child: const Text('إلغاء')),
            FilledButton(
                onPressed: () => Navigator.pop(ctx, true),
                child: const Text('استرجاع')),
          ],
        ),
      );
      if (ok != true) return;
      final res = restoreFullBackup(backup);
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(
          content: Text(res.$1 ? res.$2 : 'فشل الاسترجاع: ${res.$2}')));
      if (res.$1) reload();
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text('فشل الاسترجاع: $e')));
    }
  }

  Future<void> _import() async {
    try {
      const group = XTypeGroup(label: 'JSON', extensions: ['json']);
      final picked = await openFile(acceptedTypeGroups: const [group]);
      if (picked == null) return;
      final raw = await picked.readAsString();
      final decoded = jsonDecode(raw);
      final List incomingRaw;
      if (decoded is List) {
        incomingRaw = decoded;
      } else if (decoded is Map && decoded['records'] is List) {
        incomingRaw = decoded['records'] as List;
      } else {
        throw const FormatException('الملف مش قائمة سجلات JSON');
      }
      final incoming = incomingRaw
          .whereType<Map>()
          .map((e) => Map<String, dynamic>.from(e))
          .toList();
      final existing = loadRecords().$1 ?? <Map<String, dynamic>>[];
      final res = filterNewRecords(existing, incoming);
      final fresh = res.$1;
      final dup = res.$2;
      if (fresh.isNotEmpty) {
        assignImportCodes(existing, fresh);
        final undoSnap = AppUndo.snapshotFiles();
        final saved = saveJson([...existing, ...fresh]);
        if (saved.$1) AppUndo.pushSnapshot('استيراد سجلات', undoSnap);
        if (!saved.$1) {
          if (!mounted) return;
          ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(content: Text('فشل حفظ الاستيراد: ${saved.$2}')));
          return;
        }
        regenerateTxt();
      }
      if (!mounted) return;
      setState(() {
        _records = loadRecords().$1 ?? _records;
        _selected.clear();
      });
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(
          content: Text('تمت إضافة ${fresh.length} وعدد $dup مكرر')));
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text('فشل الاستيراد: $e')));
    }
  }

  Future<void> _archive() async {
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('أرشفة السجل'),
        content: const Text(
            'هيتنقل كل السجلات لمجلد Archive ويتفضّى السجل لليوم الجديد. متأكد؟'),
        actions: [
          TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text('إلغاء')),
          FilledButton(
              onPressed: () => Navigator.pop(ctx, true),
              child: const Text('أرشفة')),
        ],
      ),
    );
    if (ok != true) return;
    final res = archiveRecords();
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(
        content:
            Text(res.$1 ? 'اتأرشف باسم ${res.$2}' : res.$2)));
    reload();
  }

  Future<void> _delete(Map<String, dynamic> rec) async {
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('حذف السجل'),
        content: Text('حذف سجل "${titleSentence(rec)}"؟'),
        actions: [
          TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text('إلغاء')),
          FilledButton(
              style: FilledButton.styleFrom(backgroundColor: Colors.red),
              onPressed: () => Navigator.pop(ctx, true),
              child: const Text('حذف')),
        ],
      ),
    );
    if (ok != true) return;
    final lr = loadRecords();
    final records = lr.$1 ?? [];
    final undoSnap = AppUndo.snapshotFiles();
    records.removeWhere((r) => str_(r['code']) == str_(rec['code']));
    final saved = saveJson(records);
    if (saved.$1) AppUndo.pushSnapshot('حذف سجل', undoSnap);
    if (saved.$1) regenerateTxt();
    reload();
  }

  @override
  Widget build(BuildContext context) {
    final totals = _totals();
    final filtered = _visible();
    return SafeArea(
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(8),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
              // الباهتة الكبيرة بتخرج بره الكارت، والقص هنا على حدوده المستديرة
              clipBehavior: Clip.antiAlias,
              decoration: BoxDecoration(
                color: const Color(0xFFE8F0E9),
                borderRadius: BorderRadius.circular(12),
              ),
              child: Row(
                children: [
                  Expanded(
                      child: _AnimalTotalCard(
                    emoji: '🐑',
                    label: 'الخراف',
                    value: totals['خروف']!,
                    selected: _animalSel.contains('خروف'),
                    onTap: () => _toggleAnimal('خروف'),
                  )),
                  Expanded(
                      child: _AnimalTotalCard(
                    emoji: '🐐',
                    label: 'الماعز',
                    value: totals['ماعز']!,
                    selected: _animalSel.contains('ماعز'),
                    onTap: () => _toggleAnimal('ماعز'),
                  )),
                  Expanded(
                      child: _AnimalTotalCard(
                    emoji: '🐄',
                    label: 'البقر',
                    value: totals['بقرة']!,
                    selected: _animalSel.contains('بقرة'),
                    onTap: () => _toggleAnimal('بقرة'),
                  )),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 8),
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Row(
                children: [
                  // زر واحد للحالة بيلف على: الكل ← معتمد ← مراجعة ← مرفوع ← محذوف ← الكل
                  Padding(
                    padding: const EdgeInsetsDirectional.only(end: 4),
                    child: ActionChip(
                      avatar: const Icon(Icons.filter_list, size: 16),
                      label: Text('الحالة: $_filter'),
                      onPressed: () {
                        const cycle = ['معتمد', 'مراجعة', 'مرفوع', 'محذوف', 'الكل'];
                        final i = cycle.indexOf(_filter);
                        setState(
                            () => _filter = cycle[(i + 1) % cycle.length]);
                      },
                    ),
                  ),
                  ActionChip(
                    avatar: const Icon(Icons.filter_list, size: 16),
                    label: Text('الوضع: ${const ['الكل', 'ذبائح', 'أضاحي'][_typeFilter]}'),
                    onPressed: () =>
                        setState(() => _typeFilter = (_typeFilter + 1) % 3),
                  ),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(8),
            child: Row(
              children: [
                Expanded(
                  child: OutlinedButton.icon(
                    style: _toolBtnStyle,
                    onPressed: _records.isEmpty ? null : _export,
                    icon: const Icon(Icons.upload_file, size: 18),
                    label: const Text('تصدير'),
                  ),
                ),
                const SizedBox(width: 6),
                Expanded(
                  child: OutlinedButton.icon(
                    style: _toolBtnStyle,
                    onPressed: _import,
                    icon: const Icon(Icons.file_download_outlined, size: 18),
                    label: const Text('استيراد'),
                  ),
                ),
                const SizedBox(width: 6),
                Expanded(
                  child: OutlinedButton.icon(
                    style: _toolBtnStyle,
                    onPressed: _records.isEmpty ? null : _archive,
                    icon: const Icon(Icons.archive, size: 18),
                    label: const Text('أرشفة'),
                  ),
                ),
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 8),
            child: Row(
              children: [
                Expanded(
                  child: OutlinedButton.icon(
                    style: _toolBtnStyle,
                    onPressed: _exportFull,
                    icon: const Icon(Icons.save_alt, size: 18),
                    label: const Text('تصدير كامل'),
                  ),
                ),
                const SizedBox(width: 6),
                Expanded(
                  child: OutlinedButton.icon(
                    style: _toolBtnStyle,
                    onPressed: _restoreFull,
                    icon: const Icon(Icons.settings_backup_restore, size: 18),
                    label: const Text('استرجاع كامل'),
                  ),
                ),
              ],
            ),
          ),
          if (_error != null)
            Padding(
              padding: const EdgeInsets.all(8),
              child: Text(_error!, style: const TextStyle(color: Colors.red)),
            ),
          if (_selected.isNotEmpty)
            Padding(
              padding: const EdgeInsets.fromLTRB(8, 0, 8, 4),
              child: SizedBox(
                width: double.infinity,
                child: FilledButton.icon(
                  style: FilledButton.styleFrom(
                      backgroundColor: const Color(0xFF176B43)),
                  icon: const Icon(Icons.drive_file_move_outline),
                  label: Text('انتقال بالمحدد إلى تبويب رفع (${_selected.length})'),
                  onPressed: () =>
                      widget.onUploadSelected(_selectedNumbers()),
                ),
              ),
            ),
          Expanded(
            child: filtered.isEmpty
                ? const Center(child: Text('مفيش سجلات'))
                : ListView.builder(
                    itemCount: filtered.length,
                    itemBuilder: (ctx, i) {
                      final rec = filtered[i];
                      final status = _status(rec);
                      final flags =
                          ((rec['flags'] as List?) ?? []).cast<String>();
                      final review = status == 'مراجعة' || flags.isNotEmpty;
                      final isSel = _selected.contains(_code(rec));
                      return Stack(children: [
                       Card(
                        margin: const EdgeInsets.symmetric(
                            horizontal: 8, vertical: 4),
                        clipBehavior: Clip.antiAlias,
                        color: review ? Colors.orange[50] : null,
                        child: Listener(
                         onPointerDown: (e) => _lpDown(e, rec),
                         onPointerMove: _lpMove,
                         onPointerUp: (_) => _lpCancel(),
                         onPointerCancel: (_) => _lpCancel(),
                         child: Stack(children: [
                         InkWell(
                          onTap: _selected.isNotEmpty
                              ? () {
                                  if (_lpFired) {
                                    _lpFired = false;
                                    return;
                                  }
                                  _toggleSelect(rec);
                                }
                              : null,
                          child: Padding(
                            padding: const EdgeInsets.all(8),
                            child: IntrinsicHeight(
                             child: Stack(
                              children: [
                               Row(
                                crossAxisAlignment: CrossAxisAlignment.stretch,
                                children: [
                                 Expanded(child: _card(rec, i + 1, status)),
                                 const SizedBox(width: _edgeWidth),
                                ],
                               ),
                               PositionedDirectional(
                                end: 0,
                                top: 0,
                                bottom: 0,
                                width: _edgeWidth,
                                child: Stack(
                                 children: [
                                  Align(
                                   alignment: Alignment.centerLeft,
                                   child: Row(
                                    mainAxisSize: MainAxisSize.min,
                                    children: [
                                      IconButton(
                                        visualDensity: VisualDensity.compact,
                                        padding:
                                            const EdgeInsets.all(4),
                                        constraints:
                                            const BoxConstraints(
                                                minWidth: 40,
                                                minHeight: 40),
                                        icon: const Icon(Icons.edit_outlined),
                                        onPressed: () {
                                          final displayIdx = _records.indexOf(rec);
                                          final originalIndex =
                                              _records.length - 1 - displayIdx;
                                          widget.onEdit(originalIndex, rec);
                                        },
                                      ),
                                      IconButton(
                                        visualDensity: VisualDensity.compact,
                                        padding:
                                            const EdgeInsets.all(4),
                                        constraints:
                                            const BoxConstraints(
                                                minWidth: 40,
                                                minHeight: 40),
                                        icon: const Icon(Icons.delete_outline),
                                        onPressed: () => _delete(rec),
                                      ),
                                    ],
                                   ),
                                  ),
                                  PositionedDirectional(
                                   top: 0,
                                   end: 0,
                                   child: _leftEdge(rec, status),
                                  ),
                                  PositionedDirectional(
                                   bottom: 0,
                                   end: 0,
                                   child: _statusEdge(status),
                                  ),
                                 ],
                                ),
                               ),
                              ],
                             ),
                            ),
                          ),
                        ),
                        ]),
                        ),
                       ),
                       if (isSel)
                         Positioned(
                           left: 0,
                           right: 0,
                           top: 0,
                           bottom: 0,
                           child: IgnorePointer(
                             child: Container(color: const Color(0x1F000000)),
                           ),
                         ),
                      ]);
                    },
                  ),
          ),
        ],
      ),
    );
  }
}

// =====================================================================
// قوائم
// =====================================================================

class ListsTab extends StatefulWidget {
  const ListsTab({super.key});

  @override
  State<ListsTab> createState() => _ListsTabState();
}

class _ListsTabState extends State<ListsTab> {
  // الأنواع والأغراض اتشالوا من التبويب لأنهم مفيهمش تعديل
  static const _lists = {
    'agents': 'الوكيل',
    'coop_options': 'جهات التعاون',
    'intentions': 'النوايا',
  };
  String _key = 'agents';
  Set<String> _adahiOnly = {};
  List<String> _items = [];

  String? _readSnapshot() {
    try {
      ensureOptionsFile();
      return File(getPaths()["options_json"]!).readAsStringSync();
    } catch (_) {
      return null;
    }
  }

  void _snap() {
    final t = _readSnapshot();
    if (t != null) AppUndo.pushSnapshot('تعديل في القوائم', AppUndo.snapshotFiles());
  }

  @override
  void initState() {
    super.initState();
    _loadItems();
  }

  void _loadItems() {
    setState(() {
      if (_key == 'agents') {
        final dh = readOptions('categories').where((e) => e.isNotEmpty).toList();
        final ad = readOptions('adahi_categories')
            .where((e) => e.isNotEmpty && !dh.contains(e))
            .toList();
        _adahiOnly = ad.toSet();
        _items = [...dh, ...ad];
      } else {
        _items = readOptions(_key).where((e) => e.isNotEmpty).toList();
      }
    });
  }

  /// مطابقة مع الموقع: قراءة أسماء الأنواع والأغراض وأرقامها (قراءة بس).
  void _snackMsg(String msg) {
    if (!mounted) return;
    ScaffoldMessenger.of(context)
        .showSnackBar(SnackBar(content: Text(msg)));
  }

  Future<void> _add() async {
    final ctrl = TextEditingController();
    var kind = 'dhabaih';
    final v = await showDialog<String>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDlg) => AlertDialog(
          title: Text('إضافة لـ "${_lists[_key]}"'),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(controller: ctrl, autofocus: true),
              if (_key == 'agents') ...[
                const SizedBox(height: 8),
                Row(
                  children: [
                    const Text("نوع الوكيل:"),
                    const SizedBox(width: 18),
                    Expanded(
                      child: RadioGroupRow(
                        value: kind,
                        onChanged: (x) => setDlg(() => kind = x),
                      ),
                    ),
                  ],
                ),
              ],
            ],
          ),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(ctx),
                child: const Text('إلغاء')),
            FilledButton(
                onPressed: () => Navigator.pop(ctx, ctrl.text.trim()),
                child: const Text('إضافة')),
          ],
        ),
      ),
    );
    if (v != null && v.isNotEmpty) {
      _snap();
      addOption(_key == 'agents'
          ? (kind == 'adahi' ? 'adahi_categories' : 'categories')
          : _key, v);
      _loadItems();
    }
  }

  /// إعدادات الوكيل للـ PDF: متعاون افتراضي + اسم مؤسسة/أرقام/لوجو خاصين.
  Future<void> _editAgentSettings(String agent) async {
    final st = readAgentSettings(agent);
    var useCustom = st["use_custom"] == true;
    var kind = _adahiOnly.contains(agent) ? 'adahi' : 'dhabaih';
    final kind0 = kind;
    final phones = st["phones"];
    final phonesCtrl = TextEditingController(
        text: phones is List ? phones.join("، ") : "");
    var defaultCoop = (st["default_coop"] ?? "").toString();
    var logoPath = (st["logo_path"] ?? "").toString();
    final codeCtrl = TextEditingController(
        text: agentCodeFor({"category": agent}));
    final coopOptions = readOptions("coop_options");
    if (defaultCoop.isNotEmpty && !coopOptions.contains(defaultCoop)) {
      coopOptions.add(defaultCoop);
    }

    final saved = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDlg) => AlertDialog(
          title: Text("إعدادات الوكيل: $agent"),
          content: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Row(
                  children: [
                    const Text("نوع الوكيل:"),
                    const SizedBox(width: 18),
                    Expanded(
                      child: RadioGroupRow(
                        value: kind,
                        onChanged: (x) => setDlg(() => kind = x),
                      ),
                    ),
                  ],
                ),
                const Divider(height: 20),
                DropdownButtonFormField<String>(
                  isExpanded: true,
                  initialValue: defaultCoop.isEmpty ? null : defaultCoop,
                  decoration: const InputDecoration(
                      labelText: "المتعاون الافتراضي"),
                  items: [
                    const DropdownMenuItem(value: "", child: Text("بدون")),
                    for (final c in coopOptions.where((c) => c.isNotEmpty))
                      DropdownMenuItem(value: c, child: Text(c)),
                  ],
                  onChanged: (v) => setDlg(() => defaultCoop = v ?? ""),
                ),
                const Divider(height: 20),
                CheckboxListTile(
                  contentPadding: EdgeInsets.zero,
                  dense: true,
                  title: const Text("استخدم اسم الوكيل"),
                  value: useCustom,
                  onChanged: (v) => setDlg(() => useCustom = v == true),
                ),
                TextField(
                  controller: phonesCtrl,
                  decoration: const InputDecoration(
                      labelText: "أرقام التواصل (افصل بينها بفاصلة)"),
                ),
                TextField(
                  controller: codeCtrl,
                  maxLength: 4,
                  textCapitalization: TextCapitalization.characters,
                  decoration: const InputDecoration(
                      labelText: "كود الوكيل (حرفين، مثال: UW)"),
                ),
                const SizedBox(height: 10),
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        logoPath.isEmpty
                            ? "لوجو الوكيل: الافتراضي"
                            : "اللوجو: ${logoPath.split("/").last}",
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    TextButton(
                      onPressed: () async {
                        final picked = await ImagePicker()
                            .pickImage(source: ImageSource.gallery);
                        if (picked == null) return;
                        final raw = await File(picked.path).readAsBytes();
                        if (!ctx.mounted) return;
                        final cropped = await CropScreen.open(ctx, raw,
                            title: "قص لوجو الوكيل");
                        if (cropped == null) return;
                        final dir =
                            await getApplicationDocumentsDirectory();
                        final logosDir =
                            Directory("${dir.path}/agent_logos");
                        await logosDir.create(recursive: true);
                        final safe = agent
                            .replaceAll(RegExp(r"[^\w\u0600-\u06FF]+"), "_");
                        final dest =
                            "${logosDir.path}/${safe}_${DateTime.now().millisecondsSinceEpoch}.png";
                        await writeCropped(dest, cropped);
                        setDlg(() => logoPath = dest);
                      },
                      child: const Text("اختيار صورة"),
                    ),
                    if (logoPath.isNotEmpty)
                      TextButton(
                        onPressed: () => setDlg(() => logoPath = ""),
                        child: const Text("إزالة"),
                      ),
                  ],
                ),
              ],
            ),
          ),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(ctx, false),
                child: const Text("إلغاء")),
            FilledButton(
                onPressed: () => Navigator.pop(ctx, true),
                child: const Text("حفظ")),
          ],
        ),
      ),
    );

    if (saved == true) {
      _snap();
      writeAgentSettings(agent, {
        "use_custom": useCustom,
        "org_name": useCustom ? agent : "",
        "phones": [
          for (final p in phonesCtrl.text.split(RegExp("[،,]")))
            if (p.trim().isNotEmpty) p.trim()
        ],
        "default_coop": defaultCoop,
        "logo_path": logoPath,
        "code_letter": codeCtrl.text.trim().toUpperCase(),
      });
      if (kind != kind0) {
        // نقل الوكيل بين قايمة الذبائح وقايمة الأضاحي
        removeOption(kind0 == 'adahi' ? 'adahi_categories' : 'categories', agent);
        addOption(kind == 'adahi' ? 'adahi_categories' : 'categories', agent);
        _loadItems();
      }
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(content: Text("تم حفظ إعدادات الوكيل")));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(8),
            child: Row(
              children: [
                Expanded(
                  child: Wrap(
                    spacing: 4,
                    children: [
                      for (final e in _lists.entries)
                        ChoiceChip(
                          label: Text(e.value),
                          selected: _key == e.key,
                          onSelected: (_) {
                            _key = e.key;
                            _loadItems();
                          },
                        ),
                    ],
                  ),
                ),
              ],
            ),
          ),
          Expanded(
            child: Builder(builder: (context) {
              // الوكلاء: عنوان مجموعة واحد لكل نوع بدل تسمية جنب كل وكيل
              final rows = <(bool, String)>[];
              if (_key == 'agents') {
                final dh = _items.where((e) => !_adahiOnly.contains(e));
                final ad = _items.where((e) => _adahiOnly.contains(e));
                if (dh.isNotEmpty) rows.add((true, 'وكلاء الذبائح'));
                rows.addAll(dh.map((e) => (false, e)));
                if (ad.isNotEmpty) rows.add((true, 'وكلاء الأضاحي'));
                rows.addAll(ad.map((e) => (false, e)));
              } else {
                rows.addAll(_items.map((e) => (false, e)));
              }
              return ListView.builder(
                itemCount: rows.length,
                itemBuilder: (ctx, i) {
                  final (isHeader, text) = rows[i];
                  if (isHeader) {
                    return Container(
                      width: double.infinity,
                      color: const Color(0xFFE8EFEA),
                      padding: const EdgeInsets.symmetric(
                          horizontal: 16, vertical: 8),
                      child: Text(text,
                          style: const TextStyle(
                              fontWeight: FontWeight.bold, fontSize: 15)),
                    );
                  }
                  return ListTile(
                    title: Text(text),
                    subtitle: _key == 'agents'
                        ? Text(() {
                            final st = readAgentSettings(text);
                            final ph = st["phones"];
                            final phs = ph is List ? ph.join("، ") : "";
                            final cp = (st["default_coop"] ?? "").toString();
                            return "الكود: ${agentCodeFor({"category": text})}" +
                                (phs.isEmpty ? "" : "  |  $phs") +
                                (cp.isEmpty ? "" : "  |  $cp");
                          }())
                        : null,
                    onTap: _key == 'agents'
                        ? () => _editAgentSettings(text)
                        : null,
                    leading: _key == 'agents'
                        ? const Icon(Icons.settings_outlined)
                        : null,
                    trailing: IconButton(
                      icon: const Icon(Icons.remove_circle_outline),
                      onPressed: () {
                        _snap();
                        if (_key == 'agents') {
                          removeOption('categories', text);
                          removeOption('adahi_categories', text);
                        } else {
                          removeOption(_key, text);
                        }
                        _loadItems();
                      },
                    ),
                  );
                },
              );
            }),
          ),
        ],
        ),
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: _add,
        child: const Icon(Icons.add),
      ),
    );
  }
}


class RadioGroupRow extends StatelessWidget {
  const RadioGroupRow({super.key, required this.value, required this.onChanged});
  final String value;
  final ValueChanged<String> onChanged;

  Widget _opt(String label, String v) {
    final sel = value == v;
    return InkWell(
        onTap: () => onChanged(v),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(sel ? Icons.radio_button_checked : Icons.radio_button_off,
                size: 20),
            const SizedBox(width: 4),
            Text(label),
          ],
        ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return FittedBox(
      fit: BoxFit.scaleDown,
      alignment: AlignmentDirectional.centerStart,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          _opt("ذبائح", 'dhabaih'),
          const SizedBox(width: 6),
          _opt("أضاحي", 'adahi'),
        ],
      ),
    );
  }
}

const MethodChannel _hapticChannel = MethodChannel('donor_app/haptic');

/// نقرة اهتزاز قصيرة (٢٠ مللي بشدة منخفضة) للتحديد. HapticFeedback.selectionClick
/// بيروح tick خفيف أجهزة أندرويد كتير بتتجاهله، فبنستخدم الڤايبريتور الحقيقي.
Future<void> _selectionTick() async {
  try {
    await _hapticChannel.invokeMethod('tick', {'ms': 20, 'amplitude': 60});
  } catch (_) {
    try {
      await HapticFeedback.lightImpact();
    } catch (_) {}
  }
}

/// كارت حيوان في شريط الإجماليات: أيقونة صغيرة + الاسم والرقم، وأيقونة باهتة
/// كبيرة ورا الاتنين بتظهر بأنيميشن عند التحديد وتختفي بأنيميشن عند الإلغاء.
/// الباهتة ١٤٪ ومقصوصة على حدود الكارت المستديرة (من غير إطار ولا ظل).
class _AnimalTotalCard extends StatefulWidget {
  const _AnimalTotalCard({
    required this.emoji,
    required this.label,
    required this.value,
    required this.selected,
    required this.onTap,
  });

  final String emoji;
  final String label;
  final int value;
  final bool selected;
  final VoidCallback onTap;

  @override
  State<_AnimalTotalCard> createState() => _AnimalTotalCardState();
}

class _AnimalTotalCardState extends State<_AnimalTotalCard>
    with SingleTickerProviderStateMixin {
  // المقفول: ظهور ٢٠٠ مللي (ease-out) واختفاء ١٦٠ مللي (ease-in)
  late final AnimationController _c;
  late final Animation<double> _t;

  static const double _kGhostOpacity = 0.14; // ١٤٪ زي الموك أب
  // الباهتة = ١٫٣× صندوق الكارت، فبتخرج بره الكارت وبتتقص على حدوده.
  // المقفول في الموك أب: الشكل الظاهر ٢٢١ بكسل = ٧٣٫٧ dp على شاشة ٣×.
  static const double _kGhostFactor = 1.3;
  // ارتفاع الكارت المقيس على الجهاز: ١٩٢ بكسل ÷ ٣ = ٦٤ dp
  static const double _kCardHeight = 64;

  @override
  void initState() {
    super.initState();
    _c = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 200),
      reverseDuration: const Duration(milliseconds: 160),
      value: widget.selected ? 1 : 0,
    );
    _t = CurvedAnimation(
        parent: _c, curve: Curves.easeOut, reverseCurve: Curves.easeIn);
  }

  @override
  void didUpdateWidget(covariant _AnimalTotalCard old) {
    super.didUpdateWidget(old);
    if (widget.selected == old.selected) return;
    if (widget.selected) {
      // اهتزاز خفيف عند التحديد بس — مفيش أي اهتزاز عند إلغاء التحديد.
      _selectionTick();
      _c.forward();
    } else {
      _c.reverse();
    }
  }

  @override
  void dispose() {
    _c.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    // القص على حدود الكارت المستدير بيحصل في الحاوية اللي حوالين الشريط،
    // وهنا بنسيب الباهتة تخرج بره الخلية (Clip.none) عشان تتقص هناك.
    final double side = _kCardHeight * _kGhostFactor;
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: widget.onTap,
      child: Stack(
        clipBehavior: Clip.none,
        alignment: Alignment.center,
        children: [
          // الأيقونة الباهتة: ورا الأيقونة الصغيرة والكلام
          Positioned.fill(
            child: IgnorePointer(
              child: OverflowBox(
                maxWidth: double.infinity,
                maxHeight: double.infinity,
                alignment: Alignment.center,
                child: FadeTransition(
                  opacity:
                      _t.drive(Tween<double>(begin: 0, end: _kGhostOpacity)),
                  child: ScaleTransition(
                    scale: _t.drive(Tween<double>(begin: 0.9, end: 1)),
                    child: Text(
                      widget.emoji,
                      style: TextStyle(fontSize: side, height: 1),
                    ),
                  ),
                ),
              ),
            ),
          ),
          Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(widget.emoji, style: const TextStyle(fontSize: 20)),
              Text('${widget.label} ${widget.value}',
                  style: const TextStyle(
                      fontSize: 12, fontWeight: FontWeight.bold)),
            ],
          ),
        ],
      ),
    );
  }
}
