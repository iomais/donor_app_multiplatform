# حالات المقارنة مع البرنامج الأصلي

`core/tests/fixtures/parse_all.json` فيه مدخلات (نص واتس اب كما يُلصق) ومخرجات
البرنامج الأصلي (بايثون) لكل حالة: السجلات، الأسماء، الأعلام، والمستبعد.

الهدف: نسخة Rust تطلع نفس المخرجات بالحرف. الاختبار في
`core/tests/parity.rs` بيقرا الملف ويقارن.

إعادة توليد الحالات (على جهاز فيه سكربت البرنامج الأصلي):

```
python3 tools/parity/gen_fixtures.py /path/to/donor_original.py
```

السكربت بيحمّل البرنامج بدون واجهة (stubs لـ tkinter) وبيستدعي `parse_all`.
مش بيتشغّل جوه CI، ومش بيلف على بيانات المستخدم: المدخلات مكتوبة جوه السكربت نفسه.

## ملفات الحالات

- `core/tests/fixtures/parse_all.json` — 21 نص واتس اب كامل، ومخرجاته من `parse_all` (السجلات، الأعلام، المستبعد).
- `core/tests/fixtures/donor_text.json` — 49 سطر متبرع، ومخرجاته من `parse_donor_text` (اللقب الأول/الثاني، الاسم، الترحم، الضمير، نوع المرحوم).
- `core/tests/fixtures/text.json` — 39 نص، ومخرجاته من `norm` و`_norm_ar` و`_cmp`.

مولّداتها: `gen_fixtures.py` و`gen_donor_fixtures.py` و`gen_text_fixtures.py`.
