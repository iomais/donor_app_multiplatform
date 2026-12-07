# -*- coding: utf-8 -*-
"""حالات اختبار لمحلّل اسم المتبرع: مدخلات ومخرجات البرنامج الأصلي."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from donor_ref import load
SRC = sys.argv[1] if len(sys.argv) > 1 else "/downloads/donor_original-ff859cb3.py"
m = load(SRC)

NAMES = [
    "أحمد محمود", "الحاج / أحمد محمود", "الاستاذ محمد على", "الحاجة / فاطمة عبد الله",
    "المرحوم / إبراهيم خليل رحمه الله", "إبراهيم خليل رحمه الله", "محمد سعد رحمه الله",
    "أسرة / منى سالم", "الدكتور / محمد خشبة", "الأستاذ/ إبراهيم عبد الرحمن",
    "الحاجة / فاطمة عبد المجيد بنت حسن", "بنت حسن", "ابن / فاعل خير",
    "عائلة / أسرة أحمد", "السيد / محمود عبد الحليم", "السيدة / هدى مصطفى",
    "الشيخ محمد خضير", "د/محمد خشبة", "م. أحمد سلطان", "ش/ايهاب", "ام/ اسلام",
    "الطفل / يوسف أحمد", "المولود / كريم", "الوالد / حسن علي", "الوالدة الغالية",
    "زوجة المهندس / سارة", "أبناء الدكتور / أحمد", "المغفور له / سعيد إبراهيم",
    "عن روح والده رحمه الله", "من فاعل خير", "احمد عبد الحليم خلف من",
    "ادم محمد على عقيقة", "لسهير محمد", "محمد وأسرته رحمه الله",
    "و عن الدكتور / نبيل", "الفقيد / الأمة", "عبدالله محمد", "بن علي",
    "إبن سينا", "أبن رشد", "محمد - بنية الشكر", "كريم فتحي",
    "هدى مصطفى", "عبد الرحمن بن عوف", "الاستاذة / نورا عبد المعبود",
    "محمود ماهر", "سعاد الحداد", "طارق الغتيت", "محمد الموافى",
]

out = []
for n in NAMES:
    try:
        d = m.parse_donor_text(n)
        out.append({"input": n, "out": d})
    except Exception as e:
        out.append({"input": n, "error": repr(e)})

path = "/downloads/work/desktop_rs/donors_app_desktop/core/tests/fixtures/donor_text.json"
os.makedirs(os.path.dirname(path), exist_ok=True)
json.dump({"cases": out}, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("wrote", path, len(out))
for c in out[:8]:
    print(json.dumps(c, ensure_ascii=False)[:150])
