import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import donor_ref
m = donor_ref.load()
# نفس قائمة الأسماء المولّدة اللي الكور بيحمّلها في الاختبار (assets/generated_gender_by_name.json)
_gen_path = os.path.join(HERE, "..", "..", "assets", "generated_gender_by_name.json")
with open(_gen_path, encoding="utf-8") as _f:
    _gen = json.load(_f)
m.GENERATED["females"] = list(_gen.get("females", []))
m.GENERATED["males"] = list(_gen.get("males", []))
PASTES = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "parse_all.json")
OUT = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "record_parse.json")

_orig = m.parse_record
captured = []

def spy(pre_lines, start_line, post_lines):
    out = _orig(pre_lines, start_line, post_lines)
    captured.append({
        "pre_lines": list(pre_lines),
        "start_line": start_line,
        "post_lines": list(post_lines),
        "expect": {
            "category": out["category"],
            "coop": out["coop"],
            "quantity": out["quantity"],
            "animal": out["animal"],
            "purpose": out["purpose"],
            "intention": out["intention"],
            "donors": [
                {k: d.get(k, "") for k in ("title1", "title2", "name", "gender", "hint", "intention")}
                for d in out["donors"]
            ],
            "notes": list(out["notes"]),
            "flags": list(out["flags"]),
        },
    })
    return out

def main():
    cases = json.load(open(PASTES, encoding="utf-8"))["cases"]
    m.parse_record = spy
    for c in cases:
        try:
            m.parse_all(c["input"])
        except Exception as e:
            print("skip", c["name"], e, file=sys.stderr)
    m.parse_record = _orig
    json.dump({"generated_from": "donor_original.py", "cases": captured},
              open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("wrote", len(captured))

if __name__ == "__main__":
    main()
