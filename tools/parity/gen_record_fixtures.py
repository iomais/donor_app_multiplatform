"""حالات مراجعة المتوفين والألقاب (split_desc_titles / apply_deceased_policy / drop_redundant_rahma)."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = __import__("donor_ref").load()

def D(name, t1="", t2="", st=""):
    d = {"name": name, "title1": t1, "title2": t2}
    if st:
        d["_st"] = st
    return d

KINDS = ["المغفور له", "المغفور لها", "المغفور لهم", "المغفور لهما", "المرحوم",
         "المرحومة", "الحاج", "", "المغفور له عريس الجنة"]

SPLIT = [
    [D("أحمد", "المغفور لهم فقيدة الشباب"), D("سارة")],
    [D("أحمد", "المغفور له عريس الجنة", "الشيخ"), D("سارة")],
    [D("أحمد", "المغفور لهم فقيده الشباب"), D("سارة", "", "الحاجة")],
    [D("أحمد", "الحاج")],
]
POLICY = [
    [D("أحمد", "المغفور له"), D("سارة", "المغفور لها")],
    [D("أحمد", "المغفور له"), D("سارة")],
    [D("أحمد", "المغفور لهم"), D("سارة", "المغفور له")],
    [D("أحمد", "المغفور له بإذن الله", st="1"), D("سارة", "المغفور له بإذن الله", st="1")],
    [D("أحمد", "المغفور لها السيده"), D("سارة")],
    [D("أحمد", "المغفور له - رحمه الله"), D("سارة", "المغفور لها")],
    [D("أحمد", "المرحوم"), D("سارة")],
    [D("أحمد"), D("سارة")],
    [D("أحمد", "المغفور له عريس الجنة"), D("سارة")],
    [D("خالد وسارة", "المغفور له"), D("سارة")],
]
RAHMA = [
    [D("أحمد - رحمه الله", "المغفور له")],
    [D("أحمد - رحمه الله")],
    [D("خالد وسارة - رحمهم الله", "المغفور لهم")],
    [D("أحمد - رحمها الله", "المغفور لها")],
    [D("أحمد - رحمه الله", "الحاج")],
]

def snap(donors):
    out = []
    for d in donors:
        out.append({"name": d.get("name", ""), "title1": d.get("title1", ""),
                    "title2": d.get("title2", ""), "st": d.get("_st", "")})
    return out

out = {"kind": [], "split": [], "policy": [], "rahma": []}
for k in KINDS:
    out["kind"].append({"s": k, "v": m.deceased_kind(k)})
for case in SPLIT:
    ds = [dict(x) for x in case]
    m.split_desc_titles(ds)
    out["split"].append({"in": snap(case), "out": snap(ds)})
for case in POLICY:
    ds = [dict(x) for x in case]
    flags = []
    m.apply_deceased_policy(ds, flags)
    out["policy"].append({"in": snap(case), "out": snap(ds), "flags": flags})
for case in RAHMA:
    ds = [dict(x) for x in case]
    m.drop_redundant_rahma(ds)
    out["rahma"].append({"in": snap(case), "out": snap(ds)})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "record.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print({k: len(v) for k, v in out.items()})
