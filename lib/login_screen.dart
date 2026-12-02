// شاشة تسجيل الدخول: تظهر أول ما البرنامج يتفتح لو مفيش بيانات محفوظة،
// وبتحقق من البيانات على الموقع نفسه قبل الحفظ.
import 'package:flutter/material.dart';

import 'creds.dart';
import 'upload_client.dart';

class LoginScreen extends StatefulWidget {
  const LoginScreen({super.key, required this.onDone, this.allowSkip = false});

  final void Function(bool loggedIn) onDone;
  final bool allowSkip;

  @override
  State<LoginScreen> createState() => _LoginScreenState();
}

class _LoginScreenState extends State<LoginScreen> {
  final _userCtrl = TextEditingController();
  final _passCtrl = TextEditingController();
  bool _busy = false;
  bool _obscure = true;
  String? _error;

  @override
  void initState() {
    super.initState();
    CredsStore.load().then((c) {
      if (c != null && mounted) {
        _userCtrl.text = c.$1;
        _passCtrl.text = c.$2;
      }
    });
  }

  Future<void> _submit() async {
    final user = _userCtrl.text.trim();
    final pass = _passCtrl.text;
    if (user.isEmpty || pass.isEmpty) {
      setState(() => _error = "اكتب اسم المستخدم وكلمة المرور.");
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    final client = OmmahApiClient(username: user, password: pass);
    final result = await client.login();
    client.close();
    if (!mounted) return;
    if (result == LoginResult.success) {
      await CredsStore.save(user, pass);
      widget.onDone(true);
      return;
    }
    setState(() {
      _busy = false;
      _error = switch (result) {
        LoginResult.wrongCredentials =>
          "اسم المستخدم أو كلمة المرور غير صحيحة. تأكد من البيانات وحاول تاني.",
        LoginResult.networkError =>
          "مفيش اتصال بالموقع. تأكد من الإنترنت وحاول تاني.",
        LoginResult.serverError =>
          "الموقع نفسه فيه مشكلة دلوقتي. حاول تاني بعد شوية.",
        _ => "تعذر تسجيل الدخول. حاول تاني.",
      };
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: const Color(0xFFF2F4F7),
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(20),
            child: Card(
              color: Colors.white,
              elevation: 2,
              child: Padding(
                padding: const EdgeInsets.all(20),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    const Text("مؤسسة أمة واحدة",
                        textAlign: TextAlign.center,
                        style: TextStyle(
                            fontSize: 22,
                            fontWeight: FontWeight.bold,
                            color: Color(0xFF173B59))),
                    const SizedBox(height: 4),
                    const Text("تسجيل الدخول",
                        textAlign: TextAlign.center,
                        style: TextStyle(fontSize: 15, color: Colors.grey)),
                    const SizedBox(height: 18),
                    TextField(
                      controller: _userCtrl,
                      textAlign: TextAlign.right,
                      decoration: const InputDecoration(
                        labelText: "اسم المستخدم",
                        prefixIcon: Icon(Icons.person_outline),
                        border: OutlineInputBorder(),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: _passCtrl,
                      obscureText: _obscure,
                      textAlign: TextAlign.right,
                      decoration: InputDecoration(
                        labelText: "كلمة المرور",
                        prefixIcon: IconButton(
                          icon: Icon(_obscure
                              ? Icons.visibility_off
                              : Icons.visibility),
                          onPressed: () =>
                              setState(() => _obscure = !_obscure),
                        ),
                        border: const OutlineInputBorder(),
                      ),
                      onSubmitted: (_) => _busy ? null : _submit(),
                    ),
                    if (_error != null) ...[
                      const SizedBox(height: 10),
                      Text(_error!,
                          textAlign: TextAlign.center,
                          style: TextStyle(color: Colors.red.shade700)),
                    ],
                    const SizedBox(height: 16),
                    FilledButton(
                      style: FilledButton.styleFrom(
                          backgroundColor: const Color(0xFF176B43),
                          padding: const EdgeInsets.symmetric(vertical: 12)),
                      onPressed: _busy ? null : _submit,
                      child: _busy
                          ? const SizedBox(
                              height: 20,
                              width: 20,
                              child: CircularProgressIndicator(
                                  color: Colors.white, strokeWidth: 2))
                          : const Text("دخول", style: TextStyle(fontSize: 16)),
                    ),
                    if (widget.allowSkip)
                      TextButton(
                        onPressed: _busy ? null : () => widget.onDone(false),
                        child: const Text("تخطي الآن"),
                      ),
                    const SizedBox(height: 4),
                    const Text(
                      "البيانات دي بتتستخدم في رفع السجلات وتحميل ملف الطباعة من الموقع، وبتتخزن مشفرة على الموبايل بس.",
                      textAlign: TextAlign.center,
                      style: TextStyle(fontSize: 11, color: Colors.grey),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
