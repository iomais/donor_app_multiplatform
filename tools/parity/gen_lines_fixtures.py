"""حالات تقسيم سطر المتبرع."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = __import__("donor_ref").load()

DUA = ["عاطف رمضان واسرهم ربنا يحفظهم", "أحمد محمد علي", "مالك إن ربنا يحفظه",
       "أحمد محمد والدعاء له", "أحمد محمد اللهم ارحمه", "فاطمة السيد بارك الله فيها",
       "و ربنا يشفيه", "أحمد محمد علي السيد"]
COMMA = ["حسن ذهب ،و الحاجة راندا", "أحمد محمد", "ابتسام وعن اخواتها ووالديها المتوفين",
         "محمد ،و أحمد", "سارة ،و أحمد محمد", "خالد و سارة"]
MARH = ["سليم العوضى والمرحوم فؤاد العوضى", "أحمد محمد", "والمرحوم فؤاد",
        "سليم والمرحوم فؤاد العوضى", "أحمد محمد علي السيد"]
PAREN = ["طفله (تيا عوض)", "طفل (محمد علي)", "أحمد محمد", "الطفلة (سارة)"]
T1 = ["المغفور له", "المغفور لها", "المرحوم", "الحاج", "", "المغفور لهم"]
HINT = ["", "الطفل", "الطفلة", "البنت", "الولد"]

out = {"dua": [], "comma": [], "marh": [], "paren": [], "t1": [], "hint": []}
for s in DUA:
    h, t = m.split_dua_tail(s)
    out["dua"].append({"s": s, "head": h, "tail": t})
for s in COMMA:
    out["comma"].append({"s": s, "v": m.split_comma_and(s)})
for s in MARH:
    out["marh"].append({"s": s, "v": m.split_marhoum_and(s)})
for s in PAREN:
    out["paren"].append({"s": s, "v": m.child_paren_to_title(s)})
for s in T1:
    out["t1"].append({"s": s, "v": bool(m.is_deceased_t1(s))})
for s in HINT:
    out["hint"].append({"s": s, "v": m.child_hint(s)})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "lines.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print({k: len(v) for k, v in out.items()})
