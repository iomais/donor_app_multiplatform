# -*- coding: utf-8 -*-
"""يولّد حالات اختبار من البرنامج الأصلي (بايثون) لمقارنة نسخة Rust بيها.
كل حالة = نص واتس اب كما يلصقه المستخدم (رسالة متعددة السطور أو أكثر).
بيشتغل بدون واجهة، ويكتب في مجلد العمل بس.
"""
import json, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from donor_ref import load

SRC = sys.argv[1] if len(sys.argv) > 1 else "/downloads/donor_original-ff859cb3.py"
m = load(SRC)

def msg(stamp, sender, body):
    return f"[{stamp}] {sender}: " + body.replace("\n", "\n")

CASES = [
    ("simple_one", msg("12/4, 2:10 PM", "+20 100 123 4567", "خروف صدقة\nالحاج / أحمد محمود")),
    ("two_donors", msg("12/4, 2:11 PM", "+20 100 999 0000", "خروف صدقة\nالاستاذ محمد على\nالحاجة / فاطمة عبد الله")),
    ("qty_digits", msg("12/4, 2:12 PM", "+20 100 111 2222", "3 خروف صدقة\nمحمد عبد الله")),
    ("dual_animal", msg("12/4, 2:13 PM", "+20 100 111 2222", "خروفين صدقة\nسعيد إبراهيم")),
    ("cow_with_coop", msg("12/4, 2:14 PM", "+20 100 333 4444", "بقرة أضحية\nبالتعاون مع فريق ومما رزقناهم ينفقون\nأسرة / منى سالم")),
    ("marhoum", msg("12/4, 2:15 PM", "+20 100 555 6666", "خروف صدقة\nالمرحوم / إبراهيم خليل رحمه الله")),
    ("bint", msg("12/4, 2:16 PM", "+20 100 777 8888", "خروف صدقة\nالحاجة / فاطمة عبد المجيد بنت حسن")),
    ("intention", msg("12/4, 2:17 PM", "+20 100 777 8888", "عقيقة بنية الشكر\nأسرة / كريم فتحي")),
    ("dua_note", msg("12/4, 2:18 PM", "+20 100 121 2121", "خروف صدقة\nمحمد سعد\nربنا يرحمه ويسكنه فسيح جناته")),
    ("keycap", msg("12/4, 2:19 PM", "+20 100 121 2121", "0️⃣1️⃣ خروف صدقة\nأحمد نبيل")),
    ("doctor_slash", msg("12/4, 2:20 PM", "+20 100 121 2121", "خروف صدقة\nالدكتور / محمد خشبة")),
    ("no_header", "خروف صدقة\nالحاج / أحمد محمود"),
    ("two_messages", msg("12/4, 2:22 PM", "+20 100 000 0001", "خروف صدقة\nأحمد محمود")
                     + "\n" + msg("12/4, 2:23 PM", "+20 100 000 0002", "بقرة أضحية\nمنى سالم")),
    ("header_slash_date", msg("12/4/2026, 2:24 PM", "+20 100 000 0003", "خروف صدقة\nسعيد إبراهيم")),
    ("header_24h", msg("12/04/2026, 14:24:11", "+20 100 000 0004", "خروف صدقة\nأسرة / هدى مصطفى")),
    ("hamza", msg("12/4, 2:25 PM", "+20 100 000 0005", "خروف صدقة\nالأستاذ/ إبراهيم عبد الرحمن")),
    ("two_donors_titles", msg("12/4, 2:26 PM", "+20 100 000 0006", "ذبيحة\nالحاج / أحمد محمود\nالحاجة / فاطمة علي")),
    ("chatter", msg("12/4, 2:27 PM", "+20 100 000 0007", "تمام يا جماعة")),
    ("phone_line", msg("12/4, 2:28 PM", "+20 100 000 0008", "خروف صدقة\nمحمد عبد الله\n0100 123 4567")),
    ("org_line", msg("12/4, 2:29 PM", "+20 100 000 0009", "مؤسسة أمة واحدة\nضروري\nخروف صدقة\nأحمد محمود")),
    ("two_animals_same_msg", msg("12/4, 2:30 PM", "+20 100 000 0010", "2 خروف صدقة\n1 بقرة أضحية\nأحمد محمود\nمنى سالم")),
]

out = {"generated_from": "donor_original.py", "cases": []}
for name, text in CASES:
    try:
        recs, ignored = m.parse_all(text)
        dumped = []
        for r in recs:
            item = {}
            for k in ("no", "animal", "purpose", "quantity", "category", "coop",
                      "intention", "title1", "notes", "flags", "donors"):
                if k in r:
                    item[k] = r[k]
            dumped.append(item)
        excluded = []
        for r in m.EXCLUDED:
            excluded.append({k: r.get(k) for k in ("animal", "purpose", "flags")})
        out["cases"].append({"name": name, "input": text, "ignored": ignored,
                             "records": dumped, "excluded": excluded})
    except Exception as e:
        out["cases"].append({"name": name, "input": text, "error": repr(e)})

path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "parse_all.json")
os.makedirs(os.path.dirname(path), exist_ok=True)
with open(path, "w", encoding="utf-8") as f:
    json.dump(out, f, ensure_ascii=False, indent=1)
print("wrote", path, "cases:", len(out["cases"]))
for c in out["cases"]:
    if "error" in c:
        print("ERR", c["name"], c["error"][:120])
    else:
        print(c["name"], "recs:", len(c["records"]), "excluded:", len(c["excluded"]),
              "|", json.dumps(c["records"][0], ensure_ascii=False)[:150] if c["records"] else "")
