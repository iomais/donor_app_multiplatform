// شاشة قص وضبط الصورة (زي فيسبوك/تويتر): اسحب وكبّر الصورة جوه الإطار،
// واختار نسبة الإطار، وبعدين "تم" بيرجّع الجزء المقصوص كملف PNG.
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';

class CropScreen extends StatefulWidget {
  const CropScreen({super.key, required this.imageBytes, this.title = "قص الصورة"});

  final Uint8List imageBytes;
  final String title;

  /// بيفتح الشاشة ويرجّع بايتات PNG المقصوصة (أو null لو اتلغى).
  static Future<Uint8List?> open(BuildContext context, Uint8List bytes,
      {String title = "قص الصورة"}) {
    return Navigator.of(context).push<Uint8List>(MaterialPageRoute(
      builder: (_) => CropScreen(imageBytes: bytes, title: title),
    ));
  }

  @override
  State<CropScreen> createState() => _CropScreenState();
}

class _CropScreenState extends State<CropScreen> {
  static const _aspects = <(String, double)>[
    ("1:1", 1.0),
    ("4:3", 4 / 3),
    ("3:2", 3 / 2),
    ("2:1", 2.0),
    ("3:4", 3 / 4),
  ];

  final _boundaryKey = GlobalKey();
  final _tc = TransformationController();
  ui.Image? _img;
  int _aspectIdx = 0;
  bool _saving = false;
  Size _lastFrame = Size.zero;

  @override
  void initState() {
    super.initState();
    ui.decodeImageFromList(widget.imageBytes, (img) {
      if (mounted) setState(() => _img = img);
    });
  }

  @override
  void dispose() {
    _tc.dispose();
    super.dispose();
  }

  /// أكبر إطار بالنسبة المختارة جوه المساحة المتاحة.
  Size _frameFor(Size avail) {
    final a = _aspects[_aspectIdx].$2;
    var w = avail.width;
    var h = w / a;
    if (h > avail.height) {
      h = avail.height;
      w = h * a;
    }
    return Size(w, h);
  }

  /// بيظبط التحويل: الصورة تغطي الإطار بالكامل وفي النص.
  void _resetTransform(Size frame) {
    final img = _img;
    if (img == null) return;
    final s = _coverScale(frame);
    final dx = (frame.width - img.width * s) / 2;
    final dy = (frame.height - img.height * s) / 2;
    _tc.value = Matrix4.identity()
      ..translate(dx, dy)
      ..scale(s);
  }

  double _coverScale(Size frame) {
    final img = _img!;
    final sx = frame.width / img.width;
    final sy = frame.height / img.height;
    return sx > sy ? sx : sy;
  }

  Future<void> _done() async {
    if (_saving) return;
    setState(() => _saving = true);
    try {
      final boundary = _boundaryKey.currentContext!.findRenderObject()
          as RenderRepaintBoundary;
      final ratio = 3.0;
      final image = await boundary.toImage(pixelRatio: ratio);
      final data = await image.toByteData(format: ui.ImageByteFormat.png);
      if (!mounted) return;
      Navigator.of(context).pop(data!.buffer.asUint8List());
    } catch (e) {
      if (mounted) {
        setState(() => _saving = false);
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text("تعذر قص الصورة: $e")));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final img = _img;
    return Directionality(
      textDirection: TextDirection.rtl,
      child: Scaffold(
        backgroundColor: Colors.black,
        appBar: AppBar(
          title: Text(widget.title),
          backgroundColor: Colors.black,
          foregroundColor: Colors.white,
        ),
        body: img == null
            ? const Center(child: CircularProgressIndicator())
            : Column(
                children: [
                  Expanded(
                    child: LayoutBuilder(builder: (ctx, c) {
                      final frame = _frameFor(
                          Size(c.maxWidth - 24, c.maxHeight - 24));
                      if (frame != _lastFrame) {
                        _lastFrame = frame;
                        WidgetsBinding.instance.addPostFrameCallback(
                            (_) => _resetTransform(frame));
                        _resetTransform(frame);
                      }
                      final cover = _coverScale(frame);
                      return Center(
                        child: Container(
                          width: frame.width + 4,
                          height: frame.height + 4,
                          padding: const EdgeInsets.all(2),
                          color: Colors.white,
                          child: RepaintBoundary(
                            key: _boundaryKey,
                            child: SizedBox(
                              width: frame.width,
                              height: frame.height,
                              child: ColoredBox(
                                color: Colors.white,
                                child: InteractiveViewer(
                                  transformationController: _tc,
                                  constrained: false,
                                  minScale: cover,
                                  maxScale: cover * 8,
                                  boundaryMargin: EdgeInsets.zero,
                                  child: RawImage(
                                    image: img,
                                    width: img.width.toDouble(),
                                    height: img.height.toDouble(),
                                    fit: BoxFit.fill,
                                  ),
                                ),
                              ),
                            ),
                          ),
                        ),
                      );
                    }),
                  ),
                  Container(
                    color: Colors.black,
                    padding: const EdgeInsets.fromLTRB(8, 4, 8, 12),
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        const Text("اسحب الصورة وكبّرها بإصبعين، واختار شكل الإطار",
                            style: TextStyle(color: Colors.white70, fontSize: 12)),
                        const SizedBox(height: 8),
                        Wrap(
                          spacing: 8,
                          children: [
                            for (var i = 0; i < _aspects.length; i++)
                              ChoiceChip(
                                label: Text(_aspects[i].$1),
                                selected: _aspectIdx == i,
                                onSelected: (_) =>
                                    setState(() => _aspectIdx = i),
                              ),
                          ],
                        ),
                        const SizedBox(height: 12),
                        Row(children: [
                          Expanded(
                            child: SizedBox(
                              height: 52,
                              child: FilledButton.icon(
                                style: FilledButton.styleFrom(
                                    backgroundColor: Colors.green.shade600,
                                    foregroundColor: Colors.white,
                                    textStyle: const TextStyle(
                                        fontSize: 20,
                                        fontWeight: FontWeight.bold)),
                                onPressed:
                                    img == null || _saving ? null : _done,
                                icon: const Icon(Icons.check, size: 26),
                                label: const Text("تم"),
                              ),
                            ),
                          ),
                          const SizedBox(width: 12),
                          SizedBox(
                            height: 52,
                            child: OutlinedButton(
                              style: OutlinedButton.styleFrom(
                                  foregroundColor: Colors.white,
                                  side: const BorderSide(color: Colors.white70),
                                  textStyle: const TextStyle(fontSize: 18)),
                              onPressed: _saving
                                  ? null
                                  : () => Navigator.of(context).pop(),
                              child: const Text("إلغاء"),
                            ),
                          ),
                        ]),
                      ],
                    ),
                  ),
                ],
              ),
      ),
    );
  }
}

/// بيحفظ بايتات PNG في ملف.
Future<void> writeCropped(String path, Uint8List bytes) =>
    File(path).writeAsBytes(bytes, flush: true);
