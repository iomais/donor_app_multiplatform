# -*- coding: utf-8 -*-
"""حالات اختبار لطبقة النص: نفس المدخلات ومخرجات البرنامج الأصلي."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from donor_ref import load
SRC = sys.argv[1] if len(sys.argv) > 1 else "/downloads/donor_original-ff859cb3.py"
m = load(SRC)

SAMPLES = [
    "أحمد محمود", "  أحمد   محمود  ", "اَحْمَد محمود", "إبراهيم عبد الرحمن",
    "آمنة على", "مصطفى كامل", "فاطمة عبد الله", "كمال كريم", "علي محسن",
    "الحاج / أحمد محمود", "مُحَمَّد سعد", "عبدالله", "عبد الله",
    "بنت حسن", "أبو بكر الصديق", "المرحوم / إبراهيم خليل رحمه الله",
    "3 خروف صدقة", "0️⃣1️⃣ خروف", "خروفين", "بقرة أضحية", "عقيقة بنية الشكر",
    "مؤسسة أمة واحدة", "فريق \"ومما رزقناهم ينفقون\"", "جمعية \"صنائع المعروف\"",
    "محمد  سعد\tالجديد", "اسمـه", "‏أحمد‎", "نور البخاري", "ذبائح نور البخاري",
    "احمد-محمود", "م. أحمد سلطان", "د/محمد خشبة", "ش/ايهاب", "ام/ اسلام",
    "على octobre", "Ahmed Mahmoud", "أحمد 123", "ﷲ رحمه الله", "ﷺ",
]

out = []
for s in SAMPLES:
    out.append({
        "input": s,
        "norm": m.norm(s),
        "norm_ar": m._norm_ar(s),
        "cmp": m._cmp(s),
    })
path = "/downloads/work/desktop_rs/donors_app_desktop/core/tests/fixtures/text.json"
os.makedirs(os.path.dirname(path), exist_ok=True)
json.dump({"cases": out}, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("wrote", path, len(out), "cases")
