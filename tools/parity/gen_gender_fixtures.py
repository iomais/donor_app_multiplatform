"""حالات name_gender / first_name_key / apply_title_agreement."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = __import__("donor_ref").load()

m.MEMORY["females"] = {"نورا", "سلمى"}
m.MEMORY["males"] = {"عبد الله", "مصطفى"}
# نفس الملف المولّد اللي الكور بيقراه (الاختبار في Rust بيحمّله)
_gen_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets",
                         "generated_gender_by_name.json")
with open(_gen_path, encoding="utf-8") as _f:
    _gen = json.load(_f)
m.GENERATED["females"] = list(_gen.get("females", []))
m.GENERATED["males"] = list(_gen.get("males", []))

NAMES = ["أحمد محمد", "فاطمة السيد", "نورا علي", "سلمى", "عبد الله محمد", "عبد الرحمن",
         "مصطفى كامل", "وائل محمد", "سارة", "خالد", "منى", "أم كلثوم", "أبو بكر",
         "محمد", "هدى", "اسم غريب", "عمر", "زينب"]
DONORS = [
    [{"name": "أحمد", "title1": "", "title2": "الطفلة"}],
    [{"name": "سارة", "title1": "", "title2": "الطفلة"}],
    [{"name": "أحمد", "title1": "المغفور لها", "title2": "الحاج"}],
    [{"name": "أحمد", "title1": "المغفور له", "title2": "الحاجة"}],
    [{"name": "أحمد", "title1": "المغفور له", "title2": "الحاج"}],
    [{"name": "سارة", "title1": "المغفور له", "title2": "الأستاذة"}],
    [{"name": "أحمد", "title1": "المغفور لها", "title2": ""}],
]

out = {"first": [], "gender": [], "agree": []}
for n in NAMES:
    out["first"].append({"s": n, "v": m.first_name_key(n)})
    out["gender"].append({"s": n, "v": m.name_gender(n)})
for case in DONORS:
    ds = [dict(x) for x in case]
    flags = []
    m.apply_title_agreement(ds, flags)
    out["agree"].append({"in": case, "out": ds, "flags": flags})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "gender.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print({k: len(v) for k, v in out.items()})
