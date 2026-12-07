# محرك Rust المشترك (نفس كور سطح المكتب)

`donor_core/` هي نسخة من `core/` في مستودع سطح المكتب (`donors_app_desktop`)، من غير أي تعديل.
`donor_ffi/` طبقة رقيقة فوقها بواجهة C عشان تطبيق فلاتر يناديها بـ dart:ffi.

## البناء للأندرويد

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk
export ANDROID_HOME=$HOME/android-sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/27.0.12077973
cd rust
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o ../android/app/src/main/jniLibs build --release -p donor_ffi
```

## الاختبار

```bash
cd rust && cargo test -p donor_core     # اختبارات المطابقة مع مرجع بايثون
cargo build --release -p donor_ffi      # نسخة سطح المكتب للاختبار المحلي
```

## إزاي التطبيق بيختار المحرك

`lib/engine/engine_rust.dart`: `initEngine()` بتحمّل `libdonor_ffi.so` مرة واحدة عند بداية
التطبيق. لو اتحمّلت، `parseAll` بتروح على Rust؛ لو فشل التحميل أو حصل خطأ، بترجع لمحرك
Dart تلقائيًا. تبويب تهيئة بيعرض أي محرك حلّل النص فعلاً (شيب صغير: «المحرك: Rust»).
