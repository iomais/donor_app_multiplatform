import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import donor_ref
m = donor_ref.load()
OUT = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "duo.json")

CASES = [
    (["أحمد"], [("ربنا يحفظه", "أحمد")], [], ["ربنا يحفظه"], {}, True),
    (["أحمد"], [("ربنا يحفظه", "أحمد")], ["الشفاء"], ["ربنا يحفظه"], {}, True),
    (["أحمد", "محمد"], [("ربنا يحفظه", "أحمد")], ["الشفاء"], ["ربنا يحفظه"], {}, True),
    (["أحمد", "محمد"], [("ربنا يحفظه", "أحمد")], [], ["ربنا يحفظه"], {}, True),
    (["أحمد", "محمد"], [("ربنا يحفظه", "أحمد"), ("ربنا يشفيه", "محمد")], [], ["ربنا يحفظه", "ربنا يشفيه"], {}, True),
    (["أحمد", "محمد"], [("ربنا يحفظه", "أحمد"), ("ربنا يشفيه", "محمد")], [], ["ربنا يحفظه"], {}, False),
    (["أحمد", "محمد"], [("ربنا يحفظه", "أحمد")], ["الشفاء"], ["ربنا يحفظه"], {0: 1}, True),
    (["أحمد", "محمد"], [("ربنا يحفظه", "زينب")], ["الشفاء"], ["ربنا يحفظه"], {}, True),
    ([], [("ربنا يحفظه", "أحمد")], [], [], {}, True),
    (["أحمد"], [("ربنا يحفظهم ويسعدهم", "أحمد")], [], ["ربنا يحفظهم ويسعدهم"], {}, True),
    (["أحمد", "محمد"], [("ربنا يحفظه", "أحمد")], [], ["ربنا يحفظه"], {0: 0}, True),
]

out = []
for names, heads, groups, notes_in, owned, fo in CASES:
    donors = [{"name": n, "title1": "", "title2": "", "gender": "", "hint": "", "intention": ""} for n in names]
    notes = list(notes_in)
    flags = []
    nt = type("NT", (list,), {})()
    nt.heads = dict(heads)
    nt.extend([t for t, _ in heads])
    owned_py = {gi: (donors[di], "x") for gi, di in owned.items()}
    field = [] if fo else None

    def note_add(s, _n=notes):
        s = s.strip()
        if s and s not in _n:
            _n.append(s)

    res = m.assign_dua_intentions(donors, list(groups), notes, nt, flags, note_add, note_add,
                                  owned=owned_py, field_out=field)
    out.append({
        "names": names,
        "heads": heads,
        "int_groups": groups,
        "notes_in": notes_in,
        "owned": [[gi, di] for gi, di in owned.items()],
        "field_out": fo,
        "expect": {
            "res": res,
            "intentions": [d["intention"] for d in donors],
            "notes": notes,
            "flags": flags,
            "field": field,
        },
    })
json.dump({"generated_from": "donor_original.py", "cases": out}, open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("wrote", len(out))
