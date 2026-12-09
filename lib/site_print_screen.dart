// شاشة "تحميل PDF" من الموقع: بتحمّل صفحة معاينة الطباعة الحقيقية للموقع
// (/sacrifices/preview) في WebView بنفس كوكيز جلسة الدخول، فبيتعرض نفس
// تنسيق الموقع بلوجوه وخطوطه (Noto Kufi Arabic)، وزرار الطباعة بيفتح
// معاينة طباعة أندرويد اللي منها "حفظ كـ PDF" — زي نافذة طباعة المتصفح بالظبط.
import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter_inappwebview/flutter_inappwebview.dart';

class SitePrintScreen extends StatefulWidget {
  const SitePrintScreen({super.key, required this.cookies, this.codes = const []});

  /// كوكيز جلسة الموقع بعد تسجيل الدخول (app_session / XSRF-TOKEN / ...).
  final Map<String, String> cookies;

  /// أكواد المدى المختار (متفرقة أو من/إلى). فاضية = ذبائح اليوم.
  final List<String> codes;

  @override
  State<SitePrintScreen> createState() => _SitePrintScreenState();
}

class _SitePrintScreenState extends State<SitePrintScreen> {
  // خطوة 1: صفحة الذبائح (الموقع بيعرض ذبائح اليوم افتراضيًا: date_from=date_to=اليوم)
  // وبنجمع أكواد ذبائح اليوم منها. خطوة 2: معاينة الطباعة بالأكواد دي بس
  // (/sacrifices/preview?codes[]=...)، لأن المعاينة نفسها بتتجاهل فلتر التاريخ.
  static const String _indexUrl = "https://app.ommah-waheda.org/sacrifices";
  static const String _previewBase =
      "https://app.ommah-waheda.org/sacrifices/preview";
  int _stage = 0;
  bool _empty = false;

  InAppWebViewController? _controller;
  bool _cookiesReady = false;
  bool _loading = true;
  String? _error;

  @override
  void initState() {
    super.initState();
    _injectCookies();
  }

  Future<void> _injectCookies() async {
    try {
      final cm = CookieManager.instance();
      final site = WebUri("https://app.ommah-waheda.org");
      for (final e in widget.cookies.entries) {
        await cm.setCookie(
            url: site, name: e.key, value: e.value, isSecure: true);
      }
    } catch (_) {
      // لو الحقن فشل الصفحة هتحوّل لتسجيل الدخول وهيبان للمستخدم.
    }
    if (mounted) setState(() => _cookiesReady = true);
  }

  /// بيجمع أكواد الصفحة (وكل صفحاتها) وبيعلّم الصفوف المطلوبة لو فيه مدى.
  /// بيرجّع الأكواد اللي هتفتح بيها المعاينة.
  Future<void> _openPreview(InAppWebViewController c) async {
    // «متفرقة» أو «من/إلى»: بنعلّم صفوف الأكواد دي بس على صفحة الذبائح.
    // مفيش مدى: بنعلّم «تحديد الكل» (ذبائح اليوم) زي برنامج البايثون.
    final wantedJson = jsonEncode(widget.codes);
    final body = "const wanted = " +
        wantedJson +
        ";\n" +
        r"""
const norm = (v) => String(v == null ? '' : v).replace(/[\u200e\u200f\u2066-\u2069\u202a-\u202e]/g, '').replace(/\s+/g, '').toUpperCase();
const pg = JSON.parse(document.getElementById('app').dataset.page);
const s = pg.props.sacrifices;
let site = s.data.map(x => String(x.code || ''));
const last = (s.meta && s.meta.last_page) || 1;
for (let p = 2; p <= last; p++) {
  const u = new URL(location.href);
  u.searchParams.set('page', p);
  const r = await fetch(u, {headers: {'X-Inertia': 'true', 'X-Requested-With': 'XMLHttpRequest', 'X-Inertia-Version': pg.version}});
  const j = await r.json();
  site = site.concat((((j.props || {}).sacrifices || {}).data || []).map(x => String(x.code || '')));
}
let out = [];
if (wanted.length) {
  const want = wanted.map(norm);
  document.querySelectorAll('tbody tr, table tr').forEach(tr => {
    const box = tr.querySelector('input[type="checkbox"]');
    if (!box) return;
    const txt = norm(tr.innerText);
    const hit = want.some(w => w && txt.indexOf(w) >= 0);
    if (box.checked !== hit) box.click();
  });
  const byNorm = {};
  site.forEach(c => { byNorm[norm(c)] = c; });
  out = wanted.map(c => byNorm[norm(c)] || c);
} else {
  const all = document.querySelector('thead input[type="checkbox"]') || document.querySelector('input[type="checkbox"]');
  if (all && !all.checked) all.click();
  out = site;
}
return JSON.stringify(out);
""";
    try {
      final res = await c.callAsyncJavaScript(functionBody: body);
      final raw = res?.value;
      final codes = raw is String
          ? (jsonDecode(raw) as List).map((e) => e.toString()).toList()
          : <String>[];
      if (codes.isEmpty) {
        if (mounted) setState(() { _empty = true; _loading = false; });
        return;
      }
      final q = codes.map((e) => "codes[]=${Uri.encodeQueryComponent(e)}").join("&");
      await c.loadUrl(urlRequest: URLRequest(url: WebUri("$_previewBase?$q")));
    } catch (e) {
      if (mounted) {
        setState(() {
          _error = "تعذر تجهيز أكواد المعاينة: $e";
          _loading = false;
        });
      }
    }
  }

  Future<void> _print() async {
    final c = _controller;
    if (c == null) return;
    try {
      await c.printCurrentPage();
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text("تعذر فتح معاينة الطباعة: $e")),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Directionality(
      textDirection: TextDirection.rtl,
      child: Scaffold(
        appBar: AppBar(
          title: const Text("معاينة الموقع"),
          actions: [
            Padding(
              padding: const EdgeInsets.only(left: 6),
              child: FilledButton.icon(
                onPressed: _loading ? null : _print,
                icon: const Icon(Icons.print, size: 18),
                label: const Text("طباعة / حفظ PDF"),
              ),
            ),
          ],
        ),
        body: !_cookiesReady
            ? const Center(child: CircularProgressIndicator())
            : Stack(
                children: [
                  InAppWebView(
                    initialUrlRequest:
                        URLRequest(url: WebUri(_indexUrl)),
                    initialSettings: InAppWebViewSettings(
                      javaScriptEnabled: true,
                      domStorageEnabled: true,
                      useWideViewPort: true,
                      loadWithOverviewMode: true,
                    ),
                    onWebViewCreated: (c) => _controller = c,
                    onLoadStop: (c, url) async {
                      if (_stage == 0) {
                        _stage = 1;
                        await _openPreview(c);
                        return;
                      }
                      if (mounted) setState(() => _loading = false);
                    },
                    onReceivedError: (c, request, error) {
                      if (request.isForMainFrame == true && mounted) {
                        setState(() {
                          _loading = false;
                          _error = error.description;
                        });
                      }
                    },
                  ),
                  if (_loading)
                    const Center(child: CircularProgressIndicator()),
                  if (_empty)
                    Center(
                      child: Text(widget.codes.isEmpty
                          ? "مفيش ذبائح مسجلة النهارده على الموقع."
                          : "مفيش ذبائح مطابقة للمدى المختار على الموقع."),
                    ),
                  if (_error != null)
                    Center(
                      child: Padding(
                        padding: const EdgeInsets.all(16),
                        child: Text(
                          "تعذر تحميل صفحة المعاينة من الموقع.\n$_error",
                          textAlign: TextAlign.center,
                        ),
                      ),
                    ),
                ],
              ),
      ),
    );
  }
}
