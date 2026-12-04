part of engine;

// ---------------------------------------------------------------------
// تقسيم الرسائل وسطر البداية
// ---------------------------------------------------------------------

List<String> splitMessages(String text) {
  final matches = HEADER_RE.allMatches(text).toList();
  if (matches.isEmpty) return [text];
  final parts = <String>[];
  if (sl(text, 0, matches[0].start).trim().isNotEmpty) {
    parts.add(sl(text, 0, matches[0].start));
  }
  for (var i = 0; i < matches.length; i++) {
    final m = matches[i];
    final end = i + 1 < matches.length ? matches[i + 1].start : text.length;
    parts.add(reSubPlain(FORWARDED_RE, sl(text, m.end, end), ""));
  }
  return parts;
}

int findCut(List<String> seg) {
  var j = seg.length;
  for (var idx = seg.length - 1; idx >= 0; idx--) {
    if (reSearch(ORG_RE, norm(seg[idx])) != null) {
      j = idx;
      break;
    }
  }
  var cut = j;
  if (j < seg.length && reMatch(COOP_RE, norm(seg[j]).trimLeft()) != null) {
    var k = j - 1;
    while (k >= 0 && seg[k].trim().isEmpty) {
      k--;
    }
    if (k >= 0 && isCoopText(seg[k]) && !isCatText(seg[k])) {
      cut = k;
    }
  }
  while (cut - 1 >= 0 &&
      (seg[cut - 1].trim().isEmpty ||
          reSearch(URGENT_RE, norm(seg[cut - 1])) != null ||
          isPhoneLine(seg[cut - 1]))) {
    cut--;
  }
  return cut;
}

Map<String, dynamic> parseStart(String line) {
  var count = 1;
  final m = reSearch(KEYCAP_RE, line);
  var raw = line;
  if (m != null) {
    count = pyInt(m.group(1)!);
    raw = reSubPlain(KEYCAP_RE, line, " ");
    final mk = reMatch(
        RegExp("\\s*((?:[0-9٠-٩]\\ufe0f?\\u20e3\\s*)+)"), line);
    if (mk != null) {
      final ds = KEYCAP_RE.allMatches(mk.group(1)!)
          .map((x) => x.group(1)!)
          .join();
      if (ds.length > 1) {
        count = pyInt(ds.startsWith("0")
            ? String.fromCharCodes(ds.codeUnits.reversed)
            : ds);
      }
    }
  } else {
    final m2 = reMatch(RegExp("\\s*([0-9]{1,3})\\s*[-.)]?\\s+"), line);
    if (m2 != null) {
      count = pyInt(m2.group(1)!);
      raw = sl(line, m2.end);
    }
  }
  raw = raw.replaceAll(EMOJI_RE, "");
  // v8: "خروف آخر عقيقة" - كلمة "آخر" بعد النوع بتتشال
  final idxAn = raw.indexOf(" عن ");
  var pre = idxAn >= 0 ? sl(raw, 0, idxAn) : raw;
  final sepPost = idxAn >= 0 ? sl(raw, idxAn) : "";
  if (reSearch(ANIMAL_RE, norm(pre)) != null) {
    pre = reSubPlain(RegExp(r"(?<=\s)(?:آخر|اخر|أخر)(?![ء-ي])\s*"), pre, "");
  }
  raw = pre + sepPost;
  final nl = norm(raw);

  final am = reSearch(ANIMAL_RE, nl);
  var animal = am != null ? ANIMAL_CANON[am.group(1)] ?? "" : "";
  if (am != null &&
      reFullmatch(ANIMAL_DUAL_RE, am.group(0)!) != null &&
      count == 1 &&
      m == null) {
    count = 2; // "خروفين" = 2 خروف
  }
  final purposes = <String>[];
  final fixes = <List<String>>[];
  final typoSpans = <(int, int)>[];
  if (am != null) {
    // "عجل بقر 3" = 3
    final mn = reMatch(
        RegExp("\\s+([0-9٠-٩]{1,3})(?![0-9٠-٩])"), sl(nl, am.end));
    if (mn != null) {
      count = pyInt(mn.group(1)!);
      final s1 = groupSpan(mn, 1);
      typoSpans.add((am.end + s1.$1, am.end + s1.$2));
    }
  }
  for (final pm in PURPOSE_START_RE.allMatches(nl)) {
    final p = PURPOSE_CANON[pm.group(1)];
    if (p != null && !purposes.contains(p)) {
      purposes.add(p);
      fixes.add(["الغرض", sl(raw, pm.start, pm.end), p]);
    }
  }
  // غرض مكتوب بغلطة
  var cut0 = nl.length;
  for (final rx in [AN_TOKEN, INT_RE]) {
    final m0 = reSearch(rx, nl);
    if (m0 != null) cut0 = min(cut0, m0.start);
  }
  final spans = RegExp(r"\S+")
      .allMatches(sl(nl, 0, cut0))
      .map((mm) => (mm.start, mm.end))
      .toList();
  for (final sp in spans) {
    final w = sl(nl, sp.$1, sp.$2);
    if (reFullmatch(ANIMAL_RE, w) != null ||
        reFullmatch(PURPOSE_START_RE, w) != null ||
        reFullmatch(EAT_RE, w) != null) {
      continue;
    }
    final fp = fuzzyPurpose(w);
    if (fp.isNotEmpty &&
        !purposes.contains(fp) &&
        (purposes.isEmpty || fp == "نذر")) {
      purposes.add(fp);
      fixes.add(["الغرض", sl(raw, sp.$1, sp.$2), fp]);
      typoSpans.add(sp);
    }
  }

  if (purposes.contains("نذر") && purposes.contains("صدقة")) {
    purposes.remove("صدقة");
  }
  var fida = false, typo = false, fidyaSiyam = false;
  if (purposes.isEmpty) {
    var cut = nl.length;
    for (final rx in [AN_TOKEN, INT_RE]) {
      final mm = reSearch(rx, nl);
      if (mm != null) cut = min(cut, mm.start);
    }
    final mf = reSearch(FIDA_PURPOSE_RE, sl(nl, 0, cut));
    final ms = reSearch(SADAQA_TYPO_RE, sl(nl, 0, cut));
    if (reSearch(FIDYA_SIYAM_RE, sl(nl, 0, cut)) != null) {
      purposes.add("صدقة");
      fidyaSiyam = true;
    } else if (mf != null) {
      purposes.add("صدقة");
      fida = true;
      fixes.add(["الغرض", sl(raw, mf.start, mf.end), "صدقة"]);
    } else if (ms != null) {
      typo = true;
      purposes.add("صدقة");
      fixes.add(["الغرض", sl(raw, ms.start, ms.end), "صدقة"]);
    }
  }

  // "2️⃣ عقيقة" من غير نوع = خروفين
  if (animal.isEmpty && count == 2 && purposes.isNotEmpty && purposes[0] == "عقيقة") {
    animal = "خروف";
  }

  var eatDefault = false;
  var shukrDefault = false;
  if (purposes.isEmpty && reSearch(_SHUKR_START_RE, nl) != null) {
    purposes.add("صدقة");
    shukrDefault = true;
  }
  if (purposes.isEmpty && reSearch(EAT_RE, nl) != null) {
    purposes.add("صدقة");
    eatDefault = true;
  }
  fixes.removeWhere((f) => purposes.isEmpty || f[2] != purposes[0]);

  var intention = fidyaSiyam ? "فدية صيام" : "";
  var rest = "";
  var isOpen = false;
  var head = "";
  final mi = reSearch(INT_RE, nl);
  if (mi != null) {
    head = sl(raw, 0, mi.start);
    final segRaw = sl(raw, mi.end), segNl = sl(nl, mi.end);
    final toks = AN_TOKEN.allMatches(segNl).toList();
    if (toks.isNotEmpty) {
      var t = toks.last;
      if (toks.length > 1 &&
          sl(segNl, toks[0].end, t.start).contains("/")) {
        t = toks[0];
      }
      intention = sl(segRaw, 0, t.start);
      rest = sl(segRaw, t.end);
    } else {
      final ht = AN_TOKEN.allMatches(norm(head)).toList();
      if (ht.isNotEmpty) {
        final t = ht.last;
        rest = sl(head, t.end);
        head = sl(head, 0, t.start);
        intention = segRaw;
      } else {
        intention = segRaw;
        isOpen = true;
      }
    }
  } else {
    final t = reSearch(AN_TOKEN, nl);
    if (t != null) {
      head = sl(raw, 0, t.start);
      rest = sl(raw, t.end);
    } else {
      head = raw;
    }
  }

  // أي كلام زيادة في سطر البداية يروح للملاحظات
  final chars = head.split("");
  final hn = norm(head);
  final rxs = <RegExp>[ANIMAL_RE, PURPOSE_START_RE, EAT_RE, ORG_RE, URGENT_RE, FILLER_RE];
  if (fida) rxs.add(FIDA_PURPOSE_RE);
  if (fidyaSiyam) rxs.add(FIDYA_SIYAM_RE);
  if (typo) rxs.add(SADAQA_TYPO_RE);
  for (final rx in rxs) {
    for (final mm in rx.allMatches(hn)) {
      for (var k = mm.start; k < mm.end; k++) {
        chars[k] = " ";
      }
    }
  }
  for (final sp in typoSpans) {
    for (var k = sp.$1; k < min(sp.$2, chars.length); k++) {
      chars[k] = " ";
    }
  }
  var left = stripChars(ws(chars.join()).join(" "), " .,-_:/،");
  if (RegExp(r"[ء-ي]{2,}").allMatches(left).isEmpty) {
    left = "";
  }

  if (shukrDefault && intention.isEmpty) {
    intention = thanksIntention(nl).isNotEmpty
        ? thanksIntention(nl)
        : (reSearch(_SHUKR_START_RE, nl) != null && !nl.contains("شكر")
            ? "الحمد"
            : "الشكر");
  }
  return {
    "count": count,
    "animal": animal,
    "purposes": purposes,
    "intention": intention,
    "open": isOpen,
    "rest": rest,
    "leftover": left,
    "fida": fida,
    "fixes": fixes,
    "eat_default": eatDefault,
  };
}

(String, String) processStartLeftover(String left) {
  final toks = left.split(RegExp(r"\s+")).where((t) => t.isNotEmpty).toList();
  final nt = toks.map((t) => stripChars(norm(t), ".,،:;()-*")).toList();
  final keep = List.filled(toks.length, true);
  final phrases = <List<String>>[...START_DROP_PHRASES];
  final rulesPhrases = RULES["start_line_drop_phrases"];
  if (rulesPhrases is List) {
    for (final x in rulesPhrases) {
      phrases.add(ws(x.toString()));
    }
  }
  for (final ph in phrases) {
    final L = ph.length;
    for (var i = 0; i + L <= nt.length; i++) {
      var eq = true;
      for (var k = 0; k < L; k++) {
        if (nt[i + k] != ph[k]) {
          eq = false;
          break;
        }
      }
      if (eq) {
        for (var k = i; k < i + L; k++) {
          keep[k] = false;
        }
      }
    }
  }
  final drops = <String>{...START_DROP_WORDS};
  final rulesDrop = RULES["start_line_drop"];
  if (rulesDrop is List) {
    drops.addAll(rulesDrop.map((w) => norm(w.toString())));
  }
  var intention = "";
  final restN = [
    for (var i = 0; i < nt.length; i++)
      if (keep[i]) nt[i]
  ].join(" ");
  if (reMatch(_START_THANKS_RE, restN) != null) return ("", "الشكر");
  if (reMatch(_START_KAFFARA_RE, restN) != null) return ("", "الكفارة");
  for (var i = 0; i < nt.length; i++) {
    if (drops.contains(nt[i])) keep[i] = false;
  }
  var note = stripChars(
      [
        for (var i = 0; i < toks.length; i++)
          if (keep[i]) toks[i]
      ].join(" "),
      " .,،:;-");
  if (RegExp(r"[ء-ي]{2,}").allMatches(note).isEmpty) note = "";
  return (note, intention);
}

// ---------------------------------------------------------------------
// لزق الأسطر
// ---------------------------------------------------------------------

List<String> joinSplitStart(List<String> lines) {
  final out = List<String>.from(lines);
  for (var i = 0; i < out.length; i++) {
    final l = out[i];
    final nl = norm(l);
    if (!(reSearch(ANIMAL_RE, nl) != null &&
        !(reSearch(PURPOSE_RE, nl) != null || reSearch(EAT_RE, nl) != null) &&
        (reSearch(KEYCAP_RE, l) != null ||
            reMatch(RegExp("\\s*[0-9]{1,3}\\s*[-.)]?\\s+"), l) != null))) {
      continue;
    }
    var j = i + 1;
    while (j < out.length && reSearch(HAS_LETTER, out[j]) == null) {
      j++;
    }
    if (j < out.length) {
      final nj = norm(out[j]);
      if ((reSearch(PURPOSE_RE, nj) != null || reSearch(EAT_RE, nj) != null) &&
          reSearch(ANIMAL_RE, nj) == null) {
        out[i] = l.trimRight() + " " + out[j].trim();
        out[j] = "";
      }
    }
  }
  return out;
}

List<String> joinLatePurpose(List<String> lines) {
  final out = List<String>.from(lines);
  for (var i = 0; i < out.length; i++) {
    final l = out[i];
    final nl = norm(l);
    if (!(reSearch(ANIMAL_RE, nl) != null &&
        reSearch(AN_TOKEN, nl) != null &&
        !(reSearch(PURPOSE_RE, nl) != null || reSearch(EAT_RE, nl) != null))) {
      continue;
    }
    final mo = reSearch(RegExp(r"(?<!\S)عن(?=[\s/:.…،,؛]|$)"), l);
    if (mo == null) continue;
    var seen = 0;
    for (var j = i + 1; j < out.length; j++) {
      if (out[j].trim().isEmpty) continue;
      seen++;
      if (seen > 4 || reSearch(ANIMAL_RE, norm(out[j])) != null) break;
      final mt = reMatch(RegExp(r"\s*(\S+)\s*(.*)$", dotAll: true), out[j]);
      if (mt != null && reFullmatch(PURPOSE_START_RE, norm(mt.group(1)!)) != null) {
        out[i] = sl(l, 0, mo.start) + mt.group(1)! + " " + sl(l, mo.start);
        out[j] = mt.group(2)!;
        break;
      }
    }
  }
  return out;
}

List<String> normalizeMultiPurposeLines(List<String> lines) {
  final out = List<String>.from(lines);
  for (var i = 0; i < out.length; i++) {
    final l = out[i];
    if (isStartLine(l)) continue;
    final n = norm(l);
    final m = reSearch(RegExp(r"و?(?:صدقه|عقيقه|نذر)\s+(?=بني[هت]\s)"), n);
    if (m == null ||
        reSearch(RegExp("(?<![\\u0621-\\u064A])عن(?![\\u0621-\\u064A])"),
                sl(n, max(0, m.start - 12), m.start)) !=
            null) {
      continue;
    }
    var l2 = sl(l, 0, m.start) + " " * (m.end - m.start) + sl(l, m.end);
    final m2 = reSearch(RegExp("بني[هت]\\s+(.+?)\\s+عن\\s*\$"), norm(l2));
    if (m2 != null) {
      final gs = groupSpan(m2, 1);
      final inten = sl(l2, gs.$1, gs.$2).trim();
      var j = i + 1;
      while (j < out.length && reSearch(HAS_LETTER, out[j]) == null) {
        j++;
      }
      if (j < out.length) {
        out[j] = out[j].trimRight() + " - بنية " + inten;
        l2 = "";
      }
    }
    out[i] = l2;
  }
  return out;
}

List<String> joinOpenIntention(List<String> lines) {
  final out = List<String>.from(lines);
  for (var i = 0; i < out.length; i++) {
    final l = out[i];
    if (!isStartLine(l)) continue;
    final nl = norm(l);
    final mi = reSearch(INT_RE, nl);
    if (mi == null ||
        reSearch(AN_TOKEN, sl(nl, mi.end)) != null ||
        sl(nl, mi.end).trim().isEmpty) {
      continue;
    }
    var j = i + 1;
    while (j < out.length && out[j].trim().isEmpty) {
      j++;
    }
    if (j >= out.length) continue;
    final nxt = out[j];
    final nn = norm(nxt);
    if (reSearch(HAS_LETTER, nxt) == null ||
        isStartLine(nxt) ||
        reSearch(INT_RE, nn) != null ||
        startsDua(nxt) ||
        isNoteLine(nn) ||
        reSearch(ANIMAL_RE, nn) != null ||
        reSearch(PURPOSE_RE, nn) != null) {
      continue;
    }
    out[i] = l.trimRight() + " عن " + nxt.trim();
    out[j] = "";
  }
  return out;
}

List<String> fixGluedLines(List<String> lines) {
  final out = <String>[];
  for (var l in lines) {
    l = reSub(GLUED_ANIMAL_PURPOSE_RE, l, (m) => "${m.group(1)} ${m.group(2)}");
    l = reSub(EAT_MIN_RE, l, (m) => "${m.group(1)} عن");
    out.add(l);
  }
  return out;
}
