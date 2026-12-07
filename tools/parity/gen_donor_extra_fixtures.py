"""حالات مساعدات أوصاف المتبرعين."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = __import__("donor_ref").load()

NAMES = ["خالد وسارة", "محمد وأسرته", "فلان وزوجته", "أحمد محمد علي", "وائل محمد",
         "محمد وائل", "الحاج أحمد", "فاطمة السيد", "خالد و سارة", "محمود عبد الله",
         "أحمد وأولاده", "سارة", "محمد وإخوته", "وفاء محمد", "عمر وابنه"]
T1 = ["المغفور لهم", "الطيبين", "عائلة أحمد", "الطيب بن الطيبين", "الحاج",
      "المغفور له", "الشيخ", "السيدة", "الطيب", "المغفور لهم الطيبين"]
G = [("الحاج", ""), ("السيدة", ""), ("", "فاطمة"), ("الحاجة", "فاطمة"),
     ("الشيخ", "أحمد"), ("", "أحمد"), ("الطفلة", "سارة")]
RAHIM = [("m", "أحمد محمد"), ("f", "فاطمة السيد"), ("pl", "أحمد"), ("m", "خالد وسارة")]

out = {"multi": [], "multi_no_rel": [], "plural": [], "gender": [], "rahim": []}
for n in NAMES:
    out["multi"].append({"s": n, "v": bool(m.is_multi_person(n))})
    out["multi_no_rel"].append({"s": n, "v": bool(m.is_multi_person(n, relations=False))})
for t in T1:
    out["plural"].append({"s": t, "v": bool(m.is_plural_title(t))})
for a, b in G:
    out["gender"].append({"a": a, "b": b, "v": m.gender_hint(a, b)})
for k, n in RAHIM:
    out["rahim"].append({"kind": k, "s": n, "v": m.rahim_suffix(k, n)})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "donor_extra.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print({k: len(v) for k, v in out.items()})
