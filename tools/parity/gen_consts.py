# -*- coding: utf-8 -*-
"""يولّد ثوابت Rust من كائنات البرنامج الأصلي (تعبيرات نمطية وقوائم) بدون أي تغيير.

المخرجات:
- core/src/parse/regexes.rs : الأنماط والقوائم وخرائط المحارف.
- core/src/tables.rs        : القواميس النصية، في ملف واحد يستخدمه المحلل والكارت،
                              وregexes.rs بيعيد تصديرها عشان كود المحلل ما يتغيّرش.
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from donor_ref import load

ROOT = os.path.dirname(os.path.dirname(HERE))
REGEX_PATH = os.path.join(ROOT, "core", "src", "parse", "regexes.rs")
TABLES_PATH = os.path.join(ROOT, "core", "src", "tables.rs")

SRC = sys.argv[1] if len(sys.argv) > 1 else os.environ.get(
    "DONOR_ORIGINAL", os.path.join(ROOT, "donor_original.py"))
if not os.path.exists(SRC):
    sys.exit(
        "مش لاقي ملف البرنامج الأصلي: %s\n"
        "مرّره كأول وسيط: python3 tools/parity/gen_consts.py /path/to/donor_original.py\n"
        "أو حطّ مساره في المتغير DONOR_ORIGINAL."
        % SRC)

m = load(SRC)

def snake(n): return n.lower()

regex = {}
for k, v in vars(m).items():
    if isinstance(v, re.Pattern):
        regex[k] = v.pattern

lists = {}
for k, v in vars(m).items():
    if isinstance(v, (list, tuple)) and v and all(isinstance(x, str) for x in v):
        lists[k] = list(v)

strdicts = {}
for k, v in vars(m).items():
    if isinstance(v, dict) and v and all(isinstance(x, str) for x in v.keys()) \
            and all(isinstance(x, str) for x in v.values()):
        strdicts[k] = dict(v)

BAD_RANGES = [(0x00, 0x1F), (0x7F, 0x9F), (0x200B, 0x200F), (0x202A, 0x202E),
              (0x2066, 0x2069), (0xFEFF, 0xFEFF), (0xFFF9, 0xFFFB)]

charmaps = {}
for k, v in vars(m).items():
    if isinstance(v, dict) and v and all(isinstance(x, int) for x in v.keys()) \
            and all(isinstance(x, str) for x in v.values()):
        charmaps[k] = dict(v)


def rs_str(s):
    """نص Rust عادي مع تهريب المحارف غير المطبوعة."""
    out = []
    for ch in s:
        o = ord(ch)
        if ch == '\\':
            out.append('\\\\')
        elif ch == '"':
            out.append('\\"')
        elif any(lo <= o <= hi for lo, hi in BAD_RANGES):
            out.append('\\u{%x}' % o)
        else:
            out.append(ch)
    return '"' + ''.join(out) + '"'

# ------------------------- regexes.rs -------------------------
out = []
out.append("//! ثوابت مولّدة آليًا من البرنامج الأصلي (بايثون). لا تُعدّل يدويًا.")
out.append("//! المصدر: tools/parity/gen_consts.py")
out.append("#![allow(dead_code)]")
out.append("use std::sync::OnceLock;")
out.append("use fancy_regex::Regex;")
out.append("")
out.append("fn build(pat: &str) -> Regex {")
out.append("    Regex::new(pat).unwrap_or_else(|e| panic!(\"bad regex: {e} in {pat}\"))")
out.append("}")
out.append("")
out.append("macro_rules! pyre {")
out.append("    ($fname:ident, $pat:expr) => {")
out.append("        pub fn $fname() -> &'static Regex {")
out.append("            static CELL: OnceLock<Regex> = OnceLock::new();")
out.append("            CELL.get_or_init(|| build($pat))")
out.append("        }")
out.append("    };")
out.append("}")
out.append("")
for k in sorted(regex):
    out.append(f"pyre!({snake(k)}, {rs_str(regex[k])});")
out.append("")
for k in sorted(lists):
    items = ", ".join(rs_str(x) for x in lists[k])
    out.append(f"pub const {k}: &[&str] = &[{items}];")
out.append("")
# القواميس نفسها في tables.rs، وبنعيد تصديرها هنا عشان كود المحلل ما يتغيّرش.
out.append("// القواميس نفسها في tables.rs (نسخة واحدة يستخدمها المحلل والكارت).")
out.append("pub use crate::tables::{")
for k in sorted(strdicts):
    out.append(f"    {k},")
out.append("};")
out.append("")
out.append("#[cfg(test)]")
out.append("mod compile_tests {")
out.append("    use super::*;")
out.append("    #[test]")
out.append("    fn all_patterns_compile() {")
for k in sorted(regex):
    out.append(f"        {snake(k)}();")
out.append("    }")
out.append("}")
out.append("")

for k in sorted(charmaps):
    items = ", ".join(f"(0x{a:x}, {rs_str(b)})" for a, b in sorted(charmaps[k].items()))
    out.append(f"pub const {k}: &[(u32, &str)] = &[{items}];")
out.append("")

# ------------------------- tables.rs -------------------------
tables = []
tables.append("//! ثوابت القواميس المولّدة آليًا من البرنامج الأصلي (بايثون). لا تُعدّل يدويًا.")
tables.append("//! المصدر: tools/parity/gen_consts.py")
tables.append("#![allow(dead_code)]")
tables.append("")
for k in sorted(strdicts):
    items = ", ".join(f"({rs_str(a)}, {rs_str(b)})" for a, b in strdicts[k].items())
    tables.append(f"pub const {k}: &[(&str, &str)] = &[{items}];")
tables.append("")

for path, body in ((REGEX_PATH, out), (TABLES_PATH, tables)):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write("\n".join(body))

print("regexes:", len(regex), "lists:", len(lists), "dicts:", len(strdicts))
print("wrote", REGEX_PATH, os.path.getsize(REGEX_PATH), "bytes")
print("wrote", TABLES_PATH, os.path.getsize(TABLES_PATH), "bytes")
