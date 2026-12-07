"""حالات _finalize_record_donors."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = __import__("donor_ref").load()
m.MEMORY["females"] = {"نورا"}
m.MEMORY["males"] = {"مصطفى"}

def D(name, t1="", t2="", intn="", rahma=""):
    d = {"name": name, "title1": t1, "title2": t2, "intention": intn, "gender": "", "hint": ""}
    if rahma:
        d["_rahma_title"] = rahma
    return d

CASES = [
    ([D("أحمد محمد علي")], [], [], "الشفاء", {"purposes": ["عقيقة"], "animal": "خروف"}),
    ([D("أحمد محمد علي")], [], [], "", {"purposes": [], "animal": ""}),
    ([D("أحمد محمد علي")], [], [], "", {"purposes": ["صدقة", "نذر"], "animal": "خروف", "animal_defaulted": True}),
    ([D("الحامل فيه زوجته يكون سليم ومعفي من كل شيء")], [], [], "",
     {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("المتصدق")], [], [], "", {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("أحمد", "الحاج", "", rahma="رحمه الله"), D("سارة", "المغفور له")], [], [], "",
     {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("أحمد", "الطيب ابن الطيبين"), D("سارة")], [], [], "", {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("أحمد", "الحاج"), D("سارة")], [], [], "", {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("أحمد", "المغفور له"), D("سارة", "الحاج")], [], [], "", {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("أحمد - رحمه الله")], ["أحمد - رحمه الله"], ["أحمد - رحمه الله"], "الشفاء",
     {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("أحمد محمد علي"), D("نورا")], [], [], "", {"purposes": ["عقيقة"], "animal": "خروف"}),
    ([], [], [], "", {"purposes": ["صدقة"], "animal": "خروف"}),
    ([D("أحمد", "المغفور لهم")], [], [], "", {"purposes": ["صدقة"], "animal": "خروف"}),
]

def snap(ds):
    return [{"name": d.get("name", ""), "title1": d.get("title1", ""),
             "title2": d.get("title2", ""), "intention": d.get("intention", ""),
             "rahma": d.get("_rahma_title", "")} for d in ds]

out = []
for donors, notes, tails, intention, st in CASES:
    ds = [dict(x) for x in donors]
    nt = list(notes)
    flags = []
    m._finalize_record_donors(ds, nt, flags, list(tails), intention, st)
    out.append({"donors": snap(donors), "notes": notes, "name_tails": tails,
                "intention": intention, "st": st,
                "out_donors": snap(ds), "out_notes": nt, "flags": flags})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "finalize.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(len(out))
