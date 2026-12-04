// بيانات دخول الموقع: تتخزن مشفرة على الجهاز (Keystore) وتتستخدم في الرفع وتحميل الـ PDF.
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

class CredsStore {
  static const _storage = FlutterSecureStorage(
    aOptions: AndroidOptions(encryptedSharedPreferences: true),
  );
  static const _kUser = "site_username";
  static const _kPass = "site_password";

  static Future<(String, String)?> load() async {
    try {
      final u = await _storage.read(key: _kUser);
      final p = await _storage.read(key: _kPass);
      if (u != null && u.isNotEmpty && p != null && p.isNotEmpty) return (u, p);
    } catch (_) {}
    return null;
  }

  static Future<void> save(String user, String pass) async {
    await _storage.write(key: _kUser, value: user);
    await _storage.write(key: _kPass, value: pass);
  }

  static Future<void> clear() async {
    await _storage.delete(key: _kUser);
    await _storage.delete(key: _kPass);
  }
}
