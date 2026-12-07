"""يولّد fixtures لـ _parse_record_post_lines من البرنامج الأصلي.

بيشتغل بطريقتين: بيصطاد النداءات الحقيقية أثناء parse_all على الـ21 لصقة،
وبعدين يعيد تشغيل كل نداء بمسجّلات (recorders) عشان الناتج يبقى قابل للمقارنة.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import donor_ref  # noqa: E402

m = donor_ref.load()

PASTES = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "parse_all.json")
OUT = os.path.join(HERE, "..", "..", "core", "tests", "fixtures", "post_lines.json")

_orig = m._parse_record_post_lines
captured = []


def spy(post_lines, **kw):
    captured.append({"post_lines": list(post_lines), "kw": kw})
    return _orig(post_lines, **kw)


def norm_note(s):
    s = s.strip().strip("-").strip()
    s = re.sub(r"\s+عن\s*$", "", s)
    if m.SYSTEM_RE.search(s):
        return None
    return s


def rerun(case):
    kw = case["kw"]
    donors = [{"name": d.get("name", "")} for d in kw["donors"]]
    notes = list(kw["notes"])
    flags = []
    int_groups = list(kw["int_groups"])
    int_owner = {}
    name_tails = m.NameTails() if hasattr(m, "NameTails") else _Tails()
    thanks_int = []
    calls = []

    state = m.ParseState()

    def note_add(s):
        n = norm_note(s)
        calls.append(["note", s])
        if n is None:
            return
        if n and n not in notes:
            notes.append(n)

    def int_new(s):
        t = " ".join(s.split())
        calls.append(["int_new", t])
        if not t:
            return None
        for i, g in enumerate(int_groups):
            if m.norm(g) == m.norm(t):
                return i
        int_groups.append(t)
        return len(int_groups) - 1

    def int_cont(s):
        t = " ".join(s.split())
        calls.append(["int_cont", t])
        if not t:
            return
        if int_groups:
            int_groups[-1] = int_groups[-1] + " " + t
        else:
            int_groups.append(t)

    def add_donor_text(s):
        calls.append(["donor", s.strip()])
        donors.append({"name": " ".join(s.split())})

    _orig(
        case["post_lines"],
        donors=donors,
        notes=notes,
        state=state,
        note_add=note_add,
        int_new=int_new,
        int_cont=int_cont,
        add_donor_text=add_donor_text,
        name_tails=name_tails,
        thanks_int=thanks_int,
        int_groups=int_groups,
        int_owner=int_owner,
        flags=flags,
    )

    return {
        "post_lines": case["post_lines"],
        "donors_in": [d["name"] for d in case["kw"]["donors"]],
        "notes_in": list(case["kw"]["notes"]),
        "int_groups_in": list(case["kw"]["int_groups"]),
        "expect": {
            "calls": calls,
            "donors": [d["name"] for d in donors],
            "notes": notes,
            "int_groups": int_groups,
            "int_owner": {str(k): next((i for i, d in enumerate(donors) if d is v), 0) for k, v in int_owner.items()},
            "flags": flags,
            "name_tails": list(name_tails),
            "name_tails_heads": dict(getattr(name_tails, "heads", {})),
            "thanks_int": thanks_int,
            "state": {
                "in_int": state.in_int,
                "in_notes": state.in_notes,
                "in_notes_flag": state.in_notes_flag,
                "blank_seen": state.blank_seen,
                "await_date": state.await_date,
                "int_seen": getattr(state, "int_seen", False),
                "int_pos": state.int_pos,
            },
        },
    }


class _Tails(list):
    def __init__(self):
        super().__init__()
        self.heads = {}


SYNTH = [
    # (post_lines, donors_in, notes_in, int_groups_in)
    (["بنية الشفاء", "عن أحمد", "", "محمد علي"], ["سامي"], [], []),
    (["وبنية الشفاء عن أحمد"], ["سامي", "منى"], [], []),
    (["بنية الشفاء"], ["سامي"], [], []),
    (["ربنا يحفظهم يارب"], ["أحمد"], [], []),
    (["أحمد ربنا يحفظه"], [], [], []),
    (["تاريخ الوفاة", "٢٨/٨/٢٠٢٥"], ["أحمد"], [], []),
    (["الدفع كاش عند الاستلام"], ["أحمد"], [], []),
    (["ملحوظة: الطفل مالك"], ["أحمد"], [], []),
    (["ملحوظة: الطفل جه متأخر"], ["أحمد"], [], []),
    (["صدقة بالشفاء ان شاء الله"], [], [], []),
    (["فداء وبركه بإذن الله عن سياره"], ["أحمد"], [], []),
    (["صلاح الحال وفك الكرب والشكر ."], ["أحمد"], [], []),
    (["👉 أحمد محمد"], ["أحمد"], [], []),
    (["01012345678"], ["أحمد"], [], []),
    (["رحمه الله"], ["أحمد"], [], []),
    (["ورقتين منفصلين"], ["أحمد"], [], []),
    (["اهداء الى روح المرحوم فلان"], ["أحمد"], [], []),
    (["الاستاذ محمد على"], ["أحمد"], ["ربنا يحفظهم"], []),
    (["بنية الشفاء", "عن أحمد"], [], [], []),
    (["بنية الشفاء", "محمد علي", "الحاجة فاطمة"], [], [], []),
    (["بنية الشفاء عن سياره"], ["أحمد"], [], []),
    (["الشيخ محمد", "بنية الشفاء"], ["أحمد"], [], []),
    (["٢٨/٨/٢٠٢٥"], ["أحمد"], [], []),
    (["محمد علي", "ربنا يحفظه", "أحمد سامي"], ["سامي"], [], []),
    (["بنية فك الكرب", "عن", "منى"], ["أحمد"], [], []),
    (["اخوته واقاربه"], ["أحمد"], [], []),
    (["بنية الشفاء"], ["أحمد"], [], ["الستر"]),
]


def main():
    cases = json.load(open(PASTES, encoding="utf-8"))["cases"]
    m._parse_record_post_lines = spy
    for c in cases:
        try:
            m.parse_all(c["input"])
        except Exception as e:  # noqa: BLE001
            print("skip", c["name"], e, file=sys.stderr)
    m._parse_record_post_lines = _orig

    out = []
    seen = set()
    for cap in captured:
        key = "\n".join(cap["post_lines"])
        if key in seen:
            continue
        seen.add(key)
        out.append(rerun(cap))

    for post_lines, donors_in, notes_in, int_in in SYNTH:
        out.append(rerun({
            "post_lines": post_lines,
            "kw": {
                "donors": [{"name": n} for n in donors_in],
                "notes": list(notes_in),
                "int_groups": list(int_in),
            },
        }))

    json.dump({"generated_from": "donor_original.py", "cases": out},
              open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("wrote", len(out), "cases")


if __name__ == "__main__":
    main()
