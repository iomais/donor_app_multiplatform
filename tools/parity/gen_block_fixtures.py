# -*- coding: utf-8 -*-
"""حالات اختبار لدوال تجهيز الأسطر: join_split_start و join_late_purpose و find_cut."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from donor_ref import load
SRC = sys.argv[1] if len(sys.argv) > 1 else "/downloads/donor_original-ff859cb3.py"
m = load(SRC)

CASES = [
    ["1\u20e3 بقرة", "عقيقة بالاطعام عن كل من", "أحمد محمود"],
    ["خروفين بالحبوب عن", "أحمد محمود", "صدقة بالشفاء"],
    ["خروف صدقة", "أحمد محمود", "مؤسسة أمة واحدة", "ضروري", "بقرة أضحية", "منى سالم"],
    ["2 خروف", "صدقة", "الحاج / أحمد محمود"],
    ["بقرة", "أضحية", "أسرة / هدى"],
    ["خروف صدقة", "أحمد", "", "", "مؤسسة أمة واحدة"],
]
out = []
for lines in CASES:
    out.append({
        "lines": lines,
        "join_split_start": m.join_split_start(lines),
        "join_late_purpose": m.join_late_purpose(lines),
    })
SEGS = [
    ["أحمد محمود", "منى سالم", "مؤسسة أمة واحدة", "بقرة أضحية"],
    ["أحمد", "بالتعاون مع فريق الخير", "مؤسسة أمة واحدة"],
    ["أحمد", "ضروري", "خروف صدقة"],
]
cut = []
for seg in SEGS:
    cut.append({"seg": seg, "cut": m.find_cut(seg)})
path = "/downloads/work/desktop_rs/donors_app_desktop/core/tests/fixtures/block.json"
json.dump({"cases": out, "cut": cut}, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("wrote", len(out), "cases and", len(cut), "cut cases")
for c in out[:2]:
    print(json.dumps(c, ensure_ascii=False)[:200])
for c in cut:
    print(json.dumps(c, ensure_ascii=False)[:120])
