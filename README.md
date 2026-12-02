# تطبيق أمة واحدة لتسجيل الذبائح والأضاحي (donor_app)

تطبيق Flutter للأندرويد: تسجيل بيانات المتبرعين، إنشاء ملفات PDF، والرفع إلى موقع ommah-waheda.org.

## بناء الـAPK

المتطلبات: Flutter 3.35.7 (أو قريب منه) وJDK 17 وAndroid SDK (build-tools 35 وplatform 36).

```bash
flutter pub get
flutter build apk --release --no-shrink --target-platform android-arm64
```

الناتج: `build/app/outputs/flutter-apk/app-release.apk`

ملاحظات:
- ملف `android/local.properties` مش موجود في الأرشيف، Flutter بيعمله تلقائيًا (أو اكتب فيه `sdk.dir` و`flutter.sdk`).
- إعدادات `android/gradle.properties` مضبوطة على ذاكرة قليلة (`-Xmx700m`) عشان البناء على أجهزة ضعيفة. لو عندك ذاكرة أكتر ممكن ترفعها.
- حجم الـAPK حوالي 13.8MB لأن `useLegacyPackaging=true` وبناء arm64 بس. لو عايز كل المعماريات شيل `--target-platform`.

## مفتاح التوقيع

الـAPK موقّع بمفتاح **debug** الافتراضي بتاع Flutter/Android، مش مفتاح إصدار. كويس للتجربة والتثبيت المباشر، لكن لو هتنشره على Google Play لازم تعمل keystore خاص بيك وتضبطه في `android/app/build.gradle.kts`. (مفيش أي مفاتيح أو كلمات سر في المشروع.)

## ملاحظات

- بيانات الدخول للموقع بتتدخل من شاشة الدخول وبتتخزن على الجهاز فقط، مش في الكود.
- `lib/engine/engine_data.dart` فيه قوائم ثابتة من السكريبت الأصلي (أسماء وكلاء وأرقام تواصل المؤسسات وقاموس أسماء للنوع).
- اختبارات الواجهة: `flutter test` (اللقطات الذهبية في مجلد `test`).
