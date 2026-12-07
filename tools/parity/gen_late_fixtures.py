import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import donor_ref
m = donor_ref.load()
OUT = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "late_purpose.json")
CASES = [
    (["صدقة بالشفاء"], [], True),
    (["عقيقة"], [], True),
    (["نذر عن أحمد"], [], True),
    (["بالشفاء وسعة الرزق"], [], False),
    (["بالشفاء عنه"], [], False),
    (["بالفداء عن والده"], [], False),
    (["ربنا يحفظهم", "صدقة"], [], True),
    (["صدقة"], ["الشفاء"], True),
    (["بالشفاء"], ["الستر"], False),
    (["ملاحظة عادية"], [], True),
    ([], [], True),
    (["عقيقة لأحمد", "بالستر"], [], True),
    (["الدفع كاش"], [], False),
]
out = []
for notes, groups, missing in CASES:
    n = list(notes); g = list(groups)
    purpose = m.pull_late_purpose_intention(n, g, missing)
    out.append({"notes_in": notes, "int_in": groups, "purpose_missing": missing,
                "expect": {"purpose": purpose, "notes": n, "int_groups": g}})
pa = json.load(open(os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "parse_all.json"), encoding="utf-8"))
for c in pa["cases"]:
    for r in c["records"]:
        if not r.get("notes"):
            continue
        for missing in (True, False):
            n = list(r["notes"]); g = []
            purpose = m.pull_late_purpose_intention(n, g, missing)
            out.append({"notes_in": r["notes"], "int_in": [], "purpose_missing": missing,
                        "expect": {"purpose": purpose, "notes": n, "int_groups": g}})
json.dump({"generated_from": "donor_original.py", "cases": out}, open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("wrote", len(out))
