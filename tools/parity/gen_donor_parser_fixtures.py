"""يولّد fixtures لمحلّل سطور المتبرعين (`_make_donor_text_parser`) من البرنامج الأصلي.

كل حالة = سلسلة سطور بتتغذي على نفس السياق، ولقطة بعد كل سطر.
"""
import collections
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import donor_ref  # noqa: E402

m = donor_ref.load()

PASTES = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "parse_all.json")
OUT = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "donor_parser.json")


class Tails(list):
    def __init__(self):
        super().__init__()
        self.heads = {}


def snap(ctx):
    return {
        "donors": [
            {
                "title1": d.get("title1", ""),
                "title2": d.get("title2", ""),
                "name": d.get("name", ""),
                "hint": d.get("hint", ""),
                "rahma_title": d.get("_rahma_title", ""),
                "st": "1" if d.get("_st") else "",
            }
            for d in ctx["donors"]
        ],
        "notes": list(ctx["notes"]),
        "flags": list(ctx["flags"]),
        "thanks_int": list(ctx["thanks_int"]),
        "name_tails": list(ctx["name_tails"]),
        "name_tails_heads": dict(ctx["name_tails"].heads),
        "int_groups": list(ctx["int_groups"]),
        "sticky": [ctx["sticky"]["t1"], ctx["sticky"]["t2"]],
        "pending": [ctx["pending"].get("t1", ""), ctx["pending"].get("rel", ""), ctx["pending"].get("rahim", "")],
        "child": [ctx["child"].get("state") or 0, ctx["child"].get("hint", ""), ctx["child"].get("t2", "")],
        "from_pending": ctx["state"].from_pending,
        "int_seen": getattr(ctx["state"], "int_seen", False),
        "await_date": ctx["state"].await_date,
    }


def run(lines):
    state = m.ParseState()
    ctx = {
        "donors": [],
        "notes": [],
        "flags": [],
        "thanks_int": [],
        "name_tails": Tails(),
        "int_groups": [],
        "int_owner": {},
        "sticky": collections.defaultdict(str),
        "pending": collections.defaultdict(str),
        "child": collections.defaultdict(lambda: None, {"state": 0, "hint": "", "last": None, "t2": ""}),
        "rest_keys": set(),
        "state": state,
    }
    mem_notes, mem_ignored = set(), set()

    def note_add(s):
        s = s.strip().strip("-").strip()
        if ctx["state"].from_pending and s and (m.is_location_line(s) or m.is_detail_line(s, True)):
            s = "من " + s
            ctx["state"].from_pending = False
        s = re.sub(r"\s+عن\s*$", "", s)
        if "الدعاء لسه" in s:
            s = s.replace("الدعاء لسه", "الدعاء له")
        if m.SYSTEM_RE.search(s):
            return
        if s and s not in ctx["notes"]:
            ctx["notes"].append(s)

    def int_new(s):
        t = " ".join(s.split())
        if not t:
            return None
        for i, g in enumerate(ctx["int_groups"]):
            if m.norm(g) == m.norm(t):
                return i
        ctx["int_groups"].append(t)
        return len(ctx["int_groups"]) - 1

    add = m._make_donor_text_parser(
        flags=ctx["flags"],
        donors=ctx["donors"],
        notes=ctx["notes"],
        state=ctx["state"],
        rest_keys=ctx["rest_keys"],
        sticky=ctx["sticky"],
        pending=ctx["pending"],
        child=ctx["child"],
        mem_notes=mem_notes,
        mem_ignored=mem_ignored,
        name_tails=ctx["name_tails"],
        thanks_int=ctx["thanks_int"],
        note_add=note_add,
        int_new=int_new,
    )
    out = []
    for ln in lines:
        add(ln)
        out.append(snap(ctx))
    return out


SYNTH = [
    ["الحاج / أحمد محمود", "الحاجة / فاطمة عبد الله"],
    ["المرحوم / سيد علي", "السيده / عائشة محمد"],
    ["المغفور له / حسن", "الأخ / محمود"],
    ["اسامة ابوالخير وزوجته سارة محمد عادل"],
    ["سليم العوضى والمرحوم فؤاد العوضى"],
    ["حسن ذهب ،و الحاجة راندا"],
    ["الطفلة / ملك أحمد", "بنت"],
    ["طفله (تيا عوض)"],
    ["تلطفله / سلمى محمد"],
    ["1- محمد علي", "٢) احمد سامي"],
    ["أحمد ربنا يحفظه", "ربنا يحفظهم يارب"],
    ["ملحوظة: الطفل مالك"],
    ["هديه عن"],
    ["خالته / هبه"],
    ["كلا من المغفور لهم"],
    ["بمناسبة ختم القران عن فلان"],
    ["وصدقة عن المغفور له"],
    ["لدفع البلاء عن المتصدق"],
    ["بالإطعام عن الطفل / مالك"],
    ["عن كل", "محمد سامي"],
    ["👈 أحمد محمد", "👉 كندا نجا"],
    ["فداء وبركه بإذن الله عن سياره"],
    ["شراء منزل جديد"],
    ["ل احمد هنداوي"],
    ["محمد علي ل سبب الزيارة"],
    ["أحمد تذبح غدا الخميس ١٩ مارس"],
    ["الطيبين أبناء الطيبين", "محمد سامي"],
    ["الطيبين بارك الله في أعمارهم"],
    ["أحمد / وفداء عن والده"],
    ["زوجة / منى عبد الله", "أحمد"],
    ["عن سيارة / بهاء الدين"],
    ["والمغفور لهما والديه"],
    ["أحمد سامي", "وزوجته وأبنائه"],
    ["عقيقه"],
    ["و"],
    ["نذر عن"],
    ["محمد سامي", "المرحوم له / علي"],
    ["صلاح الحال وفك الكرب والشكر ."],
    ["الاستاذ محمد على ربنا يحفظه"],
]


def main():
    cases = json.load(open(PASTES, encoding="utf-8"))["cases"]
    out = []
    for c in cases:
        lines = [x.strip() for x in c["input"].splitlines() if x.strip()]
        if not lines:
            continue
        out.append({"name": c["name"], "lines": lines, "steps": run(lines)})

    for i, lines in enumerate(SYNTH):
        out.append({"name": "synth%d" % i, "lines": lines, "steps": run(lines)})

    json.dump({"generated_from": "donor_original.py", "cases": out},
              open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("wrote", len(out), "cases", sum(len(c["lines"]) for c in out), "lines")


if __name__ == "__main__":
    main()
