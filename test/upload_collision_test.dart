import 'dart:convert';
import 'dart:io';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:donor_app/engine/engine.dart';
import 'package:donor_app/upload_client.dart';

String page(Map<String, dynamic> props) {
  final json = const HtmlEscape(HtmlEscapeMode.attribute).convert(jsonEncode({'props': props}));
  return '<html><body><div id="app" data-page="$json"></div><form action="https://app.ommah-waheda.org/sacrifices"></form></body></html>';
}

class Site {
  final List<Map<String, String>> rows; // id, code, donors_names
  int posts = 0;
  final List<String> postedCodes = [];
  bool lookupDown = false;
  // behavior for POST: 'ok' | 'saved_then_drop' | '422'
  String Function(int n, String code) onPost;
  Site(this.rows, this.onPost);

  http.Client client() => MockClient((req) async {
        final u = req.url;
        if (req.method == 'GET' && u.path == '/sacrifices/create') {
          return http.Response(page({'csrf_token': 'tok', 'categories': [{'id': 11, 'name': 'ذبائح امه واحده'}]}), 200,
              headers: {'content-type': 'text/html; charset=utf-8'});
        }
        if (req.method == 'GET' && u.path == '/sacrifices') {
          if (lookupDown) throw http.ClientException('Connection closed');
          final q = (u.queryParameters['search'] ?? '').toUpperCase();
          final hit = rows.where((r) => r['code']!.toUpperCase().contains(q)).toList();
          return http.Response(page({'csrf_token': 'tok', 'sacrifices': {'data': hit}}), 200,
              headers: {'content-type': 'text/html; charset=utf-8'});
        }
        if (req.method == 'POST' && u.path == '/sacrifices') {
          posts++;
          final code = req.bodyFields['code'] ?? '';
          postedCodes.add(code);
          final act = onPost(posts, code);
          if (act == 'ok') {
            rows.add({'id': '${100 + posts}', 'code': code, 'donors_names': req.bodyFields['donors[0][name]'] ?? ''});
            return http.Response('{}', 200);
          }
          if (act == 'saved_then_drop') {
            rows.add({'id': '${100 + posts}', 'code': code, 'donors_names': req.bodyFields['donors[0][name]'] ?? ''});
            throw http.ClientException('Connection closed before full header was received');
          }
          if (act == 'drop') throw http.ClientException('Connection closed');
          return http.Response(jsonEncode({'message': 'الكود موجود مسبقاً', 'errors': {'code': ['الكود موجود مسبقاً']}}), 422,
              headers: {'content-type': 'application/json'});
        }
        return http.Response('', 404);
      });
}

Map<String, dynamic> rec(String code, String name) => {
      'category': 'ذبائح امه واحده', 'animal': 'خروف', 'purpose': 'صدقة', 'quantity': '1',
      'code': code, 'coop': '', 'intention': '', 'body_text': '',
      'donors': [{'name': name, 'title1': '', 'title2': '', 'gender': 'ذكر', 'sook': ''}],
    };

OmmahApiClient mk(Site s) {
  final c = OmmahApiClient(username: 'u', password: 'p', httpClient: s.client());
  c.loggedIn = true;
  return c;
}

String _two(int n) => n.toString().padLeft(2, '0');
final String _P = 'UW-${_two(DateTime.now().day)}${_two(DateTime.now().month)}';

void main() {
  setUp(() {
    final d = Directory('/tmp/up_${DateTime.now().microsecondsSinceEpoch}')..createSync(recursive: true);
    setAppDir(d.path);
  });

  test('saved then disconnected: no duplicate post, marked uploaded, counter committed', () async {
    final site = Site([], (n, c) => 'saved_then_drop');
    final r = rec('${_P}-04', 'محمد أحمد علي');
    final res = await mk(site).uploadRecord(r, 1);
    expect(res.$1, true);
    expect(res.$2, 'already_uploaded');
    expect(site.posts, 1);
    expect(r['code'], '${_P}-04');
    expect(reservedCodes().contains('${_P}-04'), true);
  });

  test('true collision: bump serial, retry once with new code, update record + counters', () async {
    final site = Site([
      {'id': '1', 'code': '${_P}-04', 'donors_names': 'شخص تاني خالص'}
    ], (n, c) => c == '${_P}-04' ? '422' : 'ok');
    final r = rec('${_P}-04', 'محمد أحمد علي');
    // stored record so updateRecordCode has something to update
    File(getPaths()['json']!).writeAsStringSync(jsonEncode([r]));
    final res = await mk(site).uploadRecord(r, 1);
    expect(res.$1, true);
    expect(site.postedCodes, ['${_P}-04', '${_P}-05']);
    expect(r['code'], '${_P}-05');
    final stored = jsonDecode(File(getPaths()['json']!).readAsStringSync()) as List;
    expect(stored.first['code'], '${_P}-05');
    expect(reservedCodes().contains('${_P}-04'), true);
    expect(File(getPaths()['counters']!).existsSync(), true);
  });

  test('422 exists and same record on site: treated as uploaded, no bump', () async {
    final site = Site([
      {'id': '1', 'code': '${_P}-04', 'donors_names': 'محمد أحمد علي'}
    ], (n, c) => '422');
    final r = rec('${_P}-04', 'محمد أحمد علي');
    final res = await mk(site).uploadRecord(r, 1);
    expect(res.$1, true);
    expect(site.posts, 1);
    expect(r['code'], '${_P}-04');
  });

  test('lookup unavailable: left for review, no bump, no retry', () async {
    final site = Site([], (n, c) => '422')..lookupDown = true;
    final r = rec('${_P}-04', 'محمد أحمد علي');
    final res = await mk(site).uploadRecord(r, 1);
    expect(res.$1, false);
    expect(res.$2, 'code_review');
    expect(site.posts, 1);
    expect(r['code'], '${_P}-04');
    expect(peekCounter('M|${DateTime.now().year}|Dec-UW/k2'), 0);
  });

  test('ambiguous (partial name match): review, no bump', () async {
    final site = Site([
      {'id': '1', 'code': '${_P}-04', 'donors_names': 'محمد أحمد'}
    ], (n, c) => '422');
    final r = rec('${_P}-04', 'محمد أحمد علي');
    r['donors'] = [
      {'name': 'محمد أحمد', 'gender': 'ذكر'},
      {'name': 'فاطمة حسن', 'gender': 'أنثى'}
    ];
    final res = await mk(site).uploadRecord(r, 1);
    expect(res.$2, 'code_review');
    expect(site.posts, 1);
  });

  test('disconnect before save: retries twice then gives up, no counter bump', () async {
    final site = Site([], (n, c) => 'drop');
    final r = rec('${_P}-04', 'محمد أحمد علي');
    final res = await mk(site).uploadRecord(r, 1);
    expect(res.$1, false);
    expect(site.posts, 3);
    expect(r['code'], '${_P}-04');
  });
}
