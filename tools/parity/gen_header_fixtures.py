"""حالات اختبار لمقدمة السجل (_parse_record_header) + أرقام الوكلاء."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = __import__("donor_ref").load()

AGENTS = [{"name": "ذبائح نور البخاري", "phones": ["01559881414"], "coop": ""},
          {"name": "ذبائح ش/ايهاب", "phones": ["01096795555"], "coop": "جروب \"قوافل الخير\""}]

PRE = [
    ["أضاحي التيسير", "بالتعاون مع فريق ومما رزقناهم ينفقون"],
    ["بالتعاون مع فريق ومما رزقناهم ينفقون", "أضاحي التيسير"],
    ["مؤسسة أمة واحدة"],
    ["ذبائح نور البخاري"],
    ["مؤسسة نور البخاري"],
    ["أضاحي التيسير", "بقرية شها المنصورة", "بالتعاون مع جروب قوافل الخير"],
    ["ضروري", "أضاحي عمر", "بالتعاون مع محمد خضير"],
    ["01096795555", "أضاحي التيسير"],
    ["01559881414"],
    [],
    ["الجيزة"],
    ["فريق ومما رزقناهم ينفقون", "بالتعاون مع", "أضاحي النبيلة"],
    ["اضاحي ش/هادي", "بالتعاون مع صنائع المعروف"],
]
PHONES = ["01096795555", "+201096795555", "00201096795555", "0109 679 5555",
          "٠١٠٩٦٧٩٥٥٥٥", "201096795555", "9679555", "01096795555123"]
LINES = [
    ["اتصل 01096795555", "أضاحي"],
    ["+20 109 679 5555", "كلام"],
    ["من غير رقم"],
    ["٠١٠٩٦٧٩٥٥٥٥ و 01559881414"],
    ["1234567890123456789012345"],
]

idx = {}
for a in AGENTS:
    for ph in a["phones"]:
        idx[m.phone_key(ph)] = (a["name"], a["coop"])
m.agent_phone_index = lambda: idx

out = {"header": [], "phone_key": [], "preamble": []}
for lines in PRE:
    notes = []
    cat, coop = m._parse_record_header(list(lines), notes.append)
    out["header"].append({"lines": lines, "cat": cat, "coop": coop, "notes": notes})
for ph in PHONES:
    out["phone_key"].append({"s": ph, "v": m.phone_key(ph)})
for lines in LINES:
    out["preamble"].append({"lines": lines, "v": m.preamble_phone_keys(list(lines))})

p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "core", "tests", "fixtures", "header.json")
json.dump(out, open(p, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print({k: len(v) for k, v in out.items()})
