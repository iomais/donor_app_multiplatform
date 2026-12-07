"""حالات _resolve_intention: النية النهائية + المراجعات + الملاحظات."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = __import__("donor_ref").load()

CASES = [
    (["الشفاء"], []),
    (["الشفاء و العافية"], []),
    (["فداء و بركه"], []),
    (["الشفاء لها ولوالدها"], []),
    (["تيسير الامور، سعه الرزق"], []),
    (["ربنا يشفيه ويعافيه"], []),
    (["اللهم اشفه شفاء لا يغادر سقما"], []),
    (["الشفاء", "ربنا يبارك فيها"], []),
    (["حفظ", "ستر", "توفيق"], []),
    (["الشفاء و الصحه و العافيه"], []),
    ([""], []),
    ([], []),
    ([], ["بنية ربنا يشفيه"]),
    ([], ["بنية الشفاء"]),
    ([], ["تاريخ 12/4"]),
    (["فداء وبركه عن سيارة"], []),
    (["الشكر"], []),
    (["ان شاء الله الشفاء"], []),
    (["صلاح الحال لامنية"], []),
    (["الشفاء من المرض"], []),
]

out = []
for groups, notes0 in CASES:
    flags, notes, at = [], list(notes0), []
    intention = m._resolve_intention(list(groups), flags=flags, notes=notes,
                                     note_add=notes.append, note_at_int=at.append)
    out.append({"groups": groups, "notes_in": notes0, "intention": intention,
                "flags": flags, "notes": notes, "at_int": at})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "intention_resolve.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(len(out))
