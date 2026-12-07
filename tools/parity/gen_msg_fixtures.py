# -*- coding: utf-8 -*-
"""حالات اختبار لطبقة الرسائل: clean_text و split_messages وفلترة التعليقات."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from donor_ref import load
SRC = sys.argv[1] if len(sys.argv) > 1 else "/downloads/donor_original-ff859cb3.py"
m = load(SRC)

def msg(stamp, sender, body):
    return f"[{stamp}] {sender}: " + body

CASES = [
    msg("12/4, 2:10 PM", "+20 100 123 4567", "خروف صدقة\nالحاج / أحمد محمود"),
    msg("12/4, 2:14 PM", "+20 100 333 4444", "بقرة أضحية\nبالتعاون مع فريق ومما رزقناهم ينفقون\nأسرة / منى سالم"),
    msg("12/4, 2:15 PM", "+20 100 555 6666", "خروف صدقة\nالمرحوم / إبراهيم خليل رحمه الله"),
    msg("12/4, 2:17 PM", "+20 100 777 8888", "عقيقة بنية الشكر\nأسرة / كريم فتحي"),
    msg("12/4, 2:19 PM", "+20 100 121 2121", "0️⃣1️⃣ خروف صدقة\nأحمد نبيل"),
    msg("12/4, 2:20 PM", "+20 100 121 2121", "خروف صدقة\nالدكتور / محمد خشبة"),
    msg("12/4, 2:27 PM", "+20 100 000 0007", "تمام يا جماعة"),
    msg("12/4, 2:28 PM", "+20 100 000 0008", "خروف صدقة\nمحمد عبد الله\n0100 123 4567"),
    msg("12/4, 2:29 PM", "+20 100 000 0009", "مؤسسة أمة واحدة\nضروري\nخروف صدقة\nأحمد محمود"),
    "خروف صدقة\nالحاج / أحمد محمود",
    msg("12/4, 2:22 PM", "+20 100 000 0001", "خروف صدقة\nأحمد محمود") + "\n" + msg("12/4, 2:23 PM", "+20 100 000 0002", "بقرة أضحية\nمنى سالم"),
    msg("12/04/2026, 14:24:11", "+20 100 000 0004", "خروف صدقة\nأسرة / هدى مصطفى"),
    msg("12/4, 2:26 PM", "+20 100 000 0006", "ذبيحة\nالحاج / أحمد محمود\nالحاجة / فاطمة علي"),
    msg("12/4, 2:31 PM", "+20 100 000 0011", "خروف مع الإطعام عن المرحوم أحمد\nربنا يرحمه"),
]

out = []
for text in CASES:
    clean = m.clean_text(text)
    parts = m.split_messages(clean)
    blocks = []
    for p in parts:
        kept, dropped = m.drop_chatter(p.split("\n"))
        blocks.append({"kept": kept, "dropped": dropped})
    out.append({"input": text, "clean": clean, "parts": parts, "blocks": blocks})

path = "/downloads/work/desktop_rs/donors_app_desktop/core/tests/fixtures/message.json"
os.makedirs(os.path.dirname(path), exist_ok=True)
json.dump({"cases": out}, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("wrote", path, len(out))
