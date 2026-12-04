# تطبيق أمة واحدة لتسجيل الذبائح والأضاحي (donor_app)

تطبيق Flutter للأندرويد: تسجيل بيانات المتبرعين من رسائل واتساب (محرك تحليل عربي)، سجل محلي، إنشاء ملفات PDF، والرفع إلى موقع ommah-waheda.org. الإصدار: 1.0.35+36 (v9.16).

## بناء الـAPK

المتطلبات: Flutter 3.35.7 (أو قريب منه) وJDK 17 وAndroid SDK (build-tools 35 وplatform 36).

```bash
flutter pub get
flutter build apk --release --no-shrink --target-platform android-arm64
```

الناتج: `build/app/outputs/flutter-apk/app-release.apk`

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
