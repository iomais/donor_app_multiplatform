# -*- coding: utf-8 -*-
"""حالات اختبار لسطر البداية: مدخلات ومخرجات parse_start من البرنامج الأصلي."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from donor_ref import load
SRC = sys.argv[1] if len(sys.argv) > 1 else "/downloads/donor_original-ff859cb3.py"
m = load(SRC)

LINES = [
    "خروف صدقة", "3 خروف صدقة", "خروفين صدقة", "بقرة أضحية", "عقيقة بنية الشكر",
    "0️⃣1️⃣ خروف صدقة", "ذبيحة", "خروف بالإطعام", "عجل بقر 3", "1️⃣ عقيقة بالاطعام عن",
    "خروف فدية", "خروف فدية صيام", "خروف عقيفة", "2 خروف نذر", "خروف صدقة في ذكرى وفاته",
    "خروف أضحية عن فلان", "ماعز عقيقة عن والدته", "خروف صدقة عن", "5 خرفان صدقة",
    "خروف بالاطعام مع فلان", "بقرة نذر بنية الشفاء", "خروف صدقة وعقيقة",
]
out = []
for line in LINES:
    st = m.parse_start(line)
    out.append({"input": line, "out": {k: st[k] for k in
        ("count", "animal", "purposes", "intention", "open", "rest", "leftover",
         "fida", "eat_default", "animal_defaulted")}})
path = "/downloads/work/desktop_rs/donors_app_desktop/core/tests/fixtures/start_line.json"
json.dump({"cases": out}, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("wrote", len(out))
for c in out[:6]:
    print(json.dumps(c, ensure_ascii=False)[:180])
