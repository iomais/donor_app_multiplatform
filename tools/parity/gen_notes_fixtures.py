"""توليد حالات اختبار لدوال الملاحظات من برنامج البايثون."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from donor_ref import load

m = load()

DETAIL = [
    "تاريخ 12/4", "بتاريخ 2024/05/01", "مواليد 1990", "ميلاد 15 مارس",
    "موعد العصر", "لافطار يوم الجمعة", "افطار الجمعة", "و تاريخ 12/4",
    "الجيزة", "المنصورة", "في الجيزة", "من الجيزة", "المنصورة و طنطا",
    "احمد محمد", "محمد", "شارع الجيش", "العنوان: المنصورة", "الاسم احمد",
    "12/4", "الجيزة القاهرة الاسكندرية", "طنطا",
]
PAREN = [
    "(ملاحظة)", "(متبرع جديد", "احمد (صديق", "ملاحظة)", "احمد محمد",
    "(1)", "()", "", "  ( كلام )  ", "(أ) (ب)",
]
SENT = [
    "من فضلك ادعي له", "في سبيل الله", "على خير", "الى روح والده",
    "مع تحياتي", "للمتبرع الجديد", "احمد محمد", "محمد",
    "جزاكم الله خيرا", "ربنا يبارك فيكم", "اللهم ارحمه", "الله يرحمه",
    "شكرا لكل من ساهم", "تم", "لا اله الا الله",
]
LEFT = [
    "في سبيل الله", "جزاكم الله خير", "ربنا يتقبل", "كفارة", "شكر لله",
    "الحمد لله", "من غير كلام", "و احمد", "احمد و محمد", "الله",
    "و في سبيل الله", "اخر كلام", "صدقة على روح والده", "",
]

out = {"detail": [], "paren": [], "sentence": [], "leftover": []}
for s in DETAIL:
    for hd in (False, True):
        out["detail"].append({"s": s, "have": hd, "v": bool(m.is_detail_line(s, hd))})
for s in PAREN:
    out["paren"].append({"s": s, "v": bool(m.is_paren_note(s))})
for s in SENT:
    out["sentence"].append({"s": s, "v": bool(m.looks_like_sentence(s))})
for s in LEFT:
    note, intent = m.process_start_leftover(s)
    out["leftover"].append({"s": s, "note": note, "intent": intent})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "notes.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("detail", len(out["detail"]), "paren", len(out["paren"]), "sent", len(out["sentence"]), "left", len(out["leftover"]))
