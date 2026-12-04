# تطبيق أمة واحدة لتسجيل الذبائح والأضاحي (donor_app)

<<<<<<< HEAD
تطبيق Flutter للأندرويد: تسجيل بيانات المتبرعين من رسائل واتساب (محرك تحليل عربي)، سجل محلي، إنشاء ملفات PDF، والرفع إلى موقع ommah-waheda.org. الإصدار: 1.0.35+36 (v9.16).
=======
تطبيق Flutter للأندرويد: تسجيل بيانات المتبرعين، إنشاء ملفات PDF، والرفع إلى موقع ommah-waheda.org.
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f

## بناء الـAPK

المتطلبات: Flutter 3.35.7 (أو قريب منه) وJDK 17 وAndroid SDK (build-tools 35 وplatform 36).

```bash
flutter pub get
flutter build apk --release --no-shrink --target-platform android-arm64
```

الناتج: `build/app/outputs/flutter-apk/app-release.apk`

<<<<<<< HEAD
## الاختبارات

```bash
flutter test $(ls test/*_test.dart | grep -v widget_test)
```
`test/widget_test.dart` قالب قديم مش بيكومپايل، تجاهله.

## ملاحظات
- `android/local.properties` مش موجود، Flutter بيعمله تلقائيًا.
- مفيش keystore ولا `key.properties` ولا أي بيانات دخول في الكود. الـAPK بيتوقّع بمفتاح debug لحد ما تضيف إعدادات توقيع خاصة بيك.
- اسم المستخدم وكلمة السر للموقع بتتدخل من داخل التطبيق وبتتخزن على الجهاز بس.
- إعدادات `android/gradle.properties` على ذاكرة قليلة (`-Xmx700m`)، ارفعها لو عندك ذاكرة أكتر.
=======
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
>>>>>>> 294b6650fd988347f7e6ac6edb22b830ca331a6f
