import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:image_picker/image_picker.dart';
import 'package:path_provider/path_provider.dart';
import 'package:share_plus/share_plus.dart';

import 'add_tab.dart';
import 'creds.dart';
import 'engine/engine.dart';
import 'login_screen.dart';
import 'upload_tab.dart';

void main() {
  runApp(const DonorApp());
}

class DonorApp extends StatelessWidget {
  const DonorApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'سجل الذبائح',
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
  final GlobalKey<_RecordsTabState> _recordsKey = GlobalKey();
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
    loadRules();
    loadMemory();
    ensureOptionsFile();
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
  final Set<int> _approved = {};

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  void _analyze() {
    final text = _ctrl.text;
    if (text.trim().isEmpty) return;
    final res = parseAll(text, startNo: 1);
    writeExcluded();
    setState(() {
      _records = res.$1;
      _ignored = res.$2;
      _analyzed = true;
      _approved.clear();
    });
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
      donors[i]['gender'] = genders[i];
      final key = firstNameKey(str_(donors[i]['name']));
      if (key.isNotEmpty && (genders[i] == 'ذكر' || genders[i] == 'أنثى')) {
        rememberGender(key, genders[i]);
      }
      donors[i].remove('hint');
    }
    // الحالة: مفيش تنبيهات = معتمد، غير كده = مراجعة
    final flags = (rec['flags'] as List).cast<String>();
    rec['status'] = flags.isEmpty ? 'معتمد' : 'مراجعة';
    // الملاحظات بتتخزن body_text
    rec['body_text'] = ((rec['notes'] as List?) ?? []).cast<String>().join('\n');
    rec.remove('notes');
    rec['timestamp'] = DateTime.now().toIso8601String().split('.').first;
    final result = appendRecord(rec);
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
                    onPressed: _analyze,
                    icon: const Icon(Icons.play_arrow),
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
                          ...approvalCardLines(rec),
                          if (flags.isNotEmpty) ...[
                            const Divider(),
                            ...flags.map((f) => Text('⚠ $f',
                                style: const TextStyle(color: Colors.orange))),
                          ],
                          const SizedBox(height: 8),
                          Align(
                            alignment: AlignmentDirectional.centerEnd,
                            child: done
                                ? const Text('✓ اتحفظ',
                                    style: TextStyle(color: Colors.green))
                                : FilledButton(
                                    onPressed: () => _approve(i),
                                    child: const Text('اعتماد'),
                                  ),
                          ),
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

List<Widget> approvalCardLines(Map<String, dynamic> rec) {
  final widgets = <Widget>[];
  final donors = (rec['donors'] as List?) ?? [];

  // السطر الأول: الوكيل، فاصل، المتعاون — بمسافات 10 بكسل
  final category = str_(rec['category']).trim();
  final coop = str_(rec['coop']).trim();
  if (category.isNotEmpty || coop.isNotEmpty) {
    widgets.add(Wrap(
      spacing: 10,
      runSpacing: 4,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        if (category.isNotEmpty)
          Text(category, style: const TextStyle(fontWeight: FontWeight.bold)),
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
  var t1 = str_(rec['title1']).trim();
  if (t1.isEmpty && donors.isNotEmpty) {
    t1 = str_((donors[0] as Map)['title1']).trim();
  }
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
            if (withEat) const TextSpan(text: ' بالاطعام'),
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
    final t2 = str_(donor['title2']).trim();
    final line = ((t2.isNotEmpty ? '$t2$TITLE2_SEPARATOR' : '') + name).trim();
    if (line.isNotEmpty) widgets.add(Text(line));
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
  State<RecordsTab> createState() => _RecordsTabState();
}

class _RecordsTabState extends State<RecordsTab> {
  List<Map<String, dynamic>> _records = [];
  String? _error;
  String _filter = 'الكل';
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

  void _toggleSelect(Map<String, dynamic> rec) {
    final c = _code(rec);
    setState(() {
      if (_selected.contains(c)) {
        _selected.remove(c);
      } else {
        _selected.add(c);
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

  /// الحصر: لما يكون في تحديد يحسب المحدد بس، غير كده يحسب الكل
  Map<String, int> _totals() {
    final totals = {'خروف': 0, 'ماعز': 0, 'بقرة': 0};
    for (final r in _records) {
      if (_selected.isNotEmpty && !_selected.contains(_code(r))) continue;
      final animal = str_(r['animal']);
      if (!totals.containsKey(animal)) continue;
      totals[animal] = totals[animal]! + pyInt(r['quantity'] ?? 0);
    }
    return totals;
  }

  String _status(Map<String, dynamic> r) {
    if (r['uploaded'] == true) return 'مرفوع';
    return str_(r['status']).isNotEmpty ? str_(r['status']) : 'معتمد';
  }

  Future<void> _export() async {
    final lr = loadRecords();
    final records = lr.$1 ?? [];
    if (records.isEmpty) return;
    final dir = await getTemporaryDirectory();
    final res = exportRecords(records, dir.path);
    if (!mounted) return;
    if (res.$1) {
      await Share.shareXFiles(
          [XFile(res.$2!.$1), XFile(res.$2!.$2)],
          text: 'تصدير السجل');
    } else {
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text('فشل التصدير: ${res.$3}')));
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
    records.removeWhere((r) => str_(r['code']) == str_(rec['code']));
    final saved = saveJson(records);
    if (saved.$1) regenerateTxt();
    reload();
  }

  Widget _totalItem(String emoji, String label, int value) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(emoji, style: const TextStyle(fontSize: 20)),
        Text('$label ${value}',
            style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final totals = _totals();
    final filtered = _filter == 'الكل'
        ? _records
        : _records.where((r) => _status(r) == _filter).toList();
    return SafeArea(
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(8),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
              decoration: BoxDecoration(
                color: const Color(0xFFE8F0E9),
                borderRadius: BorderRadius.circular(12),
              ),
              child: Row(
                children: [
                  Expanded(child: _totalItem('🐑', 'الخراف', totals['خروف']!)),
                  Expanded(child: _totalItem('🐐', 'الماعز', totals['ماعز']!)),
                  Expanded(child: _totalItem('🐄', 'البقر', totals['بقرة']!)),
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
                  for (final f in ['الكل', 'مراجعة', 'مرفوع']) ...[
                    Padding(
                      padding: const EdgeInsetsDirectional.only(end: 4),
                      child: ChoiceChip(
                        label: Text(f),
                        selected: _filter == f,
                        onSelected: (_) => setState(() => _filter = f),
                      ),
                    ),
                  ],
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
                    onPressed: _records.isEmpty ? null : _export,
                    icon: const Icon(Icons.share),
                    label: const Text('تصدير'),
                  ),
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: OutlinedButton.icon(
                    onPressed: _records.isEmpty ? null : _archive,
                    icon: const Icon(Icons.archive),
                    label: const Text('أرشفة'),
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
                  icon: const Icon(Icons.cloud_upload_outlined),
                  label: Text('رفع المحدد (${_selected.length})'),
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
                      return Card(
                        margin: const EdgeInsets.symmetric(
                            horizontal: 8, vertical: 4),
                        color: isSel
                            ? const Color(0xFFD8E8DC)
                            : review
                                ? Colors.orange[50]
                                : null,
                        child: ListTile(
                          onTap: () => _toggleSelect(rec),
                          // مربع التحديد مخفي — يظهر بس في وضع التحديد
                          leading: _selected.isEmpty
                              ? null
                              : Checkbox(
                                  value: isSel,
                                  onChanged: (_) => _toggleSelect(rec),
                                ),
                          title: Text(titleSentence(rec)),
                          subtitle: Text([
                            ...homeCardLines(rec).skip(1),
                            'الحالة: $status',
                          ].join('\n')),
                          trailing: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              IconButton(
                                icon: const Icon(Icons.edit_outlined),
                                onPressed: () {
                                  final displayIdx = _records.indexOf(rec);
                                  final originalIndex =
                                      _records.length - 1 - displayIdx;
                                  widget.onEdit(originalIndex, rec);
                                },
                              ),
                              IconButton(
                                icon: const Icon(Icons.delete_outline),
                                onPressed: () => _delete(rec),
                              ),
                            ],
                          ),
                        ),
                      );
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
        text: (st["code_letter"] ?? "").toString().isNotEmpty
            ? (st["code_letter"] ?? "").toString()
            : codeCategoryLetter({"category": agent}));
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
                  maxLength: 1,
                  textCapitalization: TextCapitalization.characters,
                  decoration: const InputDecoration(
                      labelText: "حرف الكود في الـ PDF (مثال: O)"),
                ),
                const SizedBox(height: 10),
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        logoPath.isEmpty
                            ? "لوجو الوكيل: غير محدد"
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
                        final dir =
                            await getApplicationDocumentsDirectory();
                        final logosDir =
                            Directory("${dir.path}/agent_logos");
                        await logosDir.create(recursive: true);
                        final safe = agent
                            .replaceAll(RegExp(r"[^\w\u0600-\u06FF]+"), "_");
                        final ext = picked.name.contains(".")
                            ? picked.name.split(".").last
                            : "png";
                        final dest =
                            "${logosDir.path}/$safe.$ext";
                        await File(picked.path).copy(dest);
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
          Expanded(
            child: ListView.builder(
              itemCount: _items.length,
              itemBuilder: (ctx, i) => ListTile(
                title: Text(_items[i]),
                onTap: _key == 'agents'
                    ? () => _editAgentSettings(_items[i])
                    : null,
                leading: _key == 'agents'
                    ? const Icon(Icons.settings_outlined)
                    : null,
                trailing: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    IconButton(
                      icon: const Icon(Icons.remove_circle_outline),
                      onPressed: () {
                        if (_key == 'agents') {
                          removeOption('categories', _items[i]);
                          removeOption('adahi_categories', _items[i]);
                        } else {
                          removeOption(_key, _items[i]);
                        }
                        _loadItems();
                      },
                    ),
                    if (_key == 'agents')
                      Text(_adahiOnly.contains(_items[i]) ? 'أضاحي' : 'ذبائح',
                          style: const TextStyle(fontSize: 14)),
                  ],
                ),
              ),
            ),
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

/// اختيار نوع الوكيل: "ذبائح" / "أضاحي" جنب بعض في صف واحد وبحجم يتظبط على عرض الحوار.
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
