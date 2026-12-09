// سكربتات بتتشاف جوه المتصفح نفسه (Chrome/Edge على الجهاز) عن طريق CDP.
// الحاجات اللي بترجع بتبقى JSON: {ok:true, ...} أو {ok:false, error:"..."}.
// الملف ده بيتحمّل بـinclude_str! من browser.rs.

// دخول: تعبئة الإيميل وكلمة السر والضغط على زر الدخول.
window.__donorsLogin = async function (user, pass) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const setVal = (el, v) => {
    const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype
      : el instanceof HTMLSelectElement ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
    const setter = Object.getOwnPropertyDescriptor(proto, 'value').set;
    setter.call(el, v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  };
  // صفحة الدخول الحالية (Inertia) بتبني الفورم بعد ما الصفحة تخلص تحميل،
  // فبنستنى الخانات تظهر بدل ما نفشل من أول لقطة (كانت أول 4 سجلات بتفشل كده).
  const findEmail = () => document.querySelector('input[type="email"], input[name="email"], input[name="username"]');
  const findPwd = () => document.querySelector('input[type="password"], input[name="password"]');
  // مكوّن الصفحة من props بتاعة Inertia (data-page) — زي ما توكن الـAPI بقى
  // بيتقري من props بدل ما نخمّن من الشكل
  const component = () => {
    try {
      const page = document.querySelector('[data-page]');
      return page ? String(JSON.parse(page.getAttribute('data-page') || '{}').component || '') : '';
    } catch (e) {
      return '';
    }
  };
  const onLoginPage = () => /\/login\b/i.test(location.pathname) || /login/i.test(component());
  const deadline = Date.now() + 20000;
  let email = findEmail();
  let pwd = findPwd();
  if (!email || !pwd) {
    // مش صفحة دخول ومفيش خانات = إحنا داخلين بالفعل
    if (!onLoginPage()) return { ok: true, already: true, url: location.href };
    // صفحة دخول: الفورم بيتبني بعد التحميل، فبنستنى بدل ما نفشل
    while ((!email || !pwd) && Date.now() < deadline) {
      await sleep(250);
      email = findEmail();
      pwd = findPwd();
    }
  }
  if (!email || !pwd) return { ok: false, error: 'صفحة الدخول مظهرتش فيها خانات إيميل وكلمة سر.' };
  setVal(email, user);
  setVal(pwd, pass);
  await sleep(120);
  const form = pwd.closest('form');
  const btn = (form && (form.querySelector('button[type="submit"]') || form.querySelector('button'))) || null;
  if (form) {
    if (btn && typeof form.requestSubmit === 'function') form.requestSubmit(btn);
    else if (btn) btn.click();
    else form.submit();
  } else if (btn) btn.click();
  // مبنستناش هنا: الإرسال بيعمل تنقل، وانتظار الصفحة بيحصل من برّه.
  return { ok: true, url: location.href };
};

// تعبئة صفحة الإنشاء ورفع سجل واحد.
window.__donorsUpload = async function (rec, onBehalf) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  window.confirm = () => true;   // مربع التكرار: نقبله تلقائيًا زي السكريبت القديم
  window.alert = () => {};
  const setVal = (el, v) => {
    if (!el) return false;
    const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype
      : el instanceof HTMLSelectElement ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
    const setter = Object.getOwnPropertyDescriptor(proto, 'value').set;
    setter.call(el, v == null ? '' : String(v));
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  };
  const byName = (n) => document.querySelector('[name="' + n + '"]');
  const pickSelect = (el, wanted) => {
    if (!el || !wanted) return false;
    const want = String(wanted).trim();
    const opts = Array.from(el.options || []);
    const hit = opts.find((o) => (o.textContent || '').trim() === want)
      || opts.find((o) => (o.textContent || '').includes(want))
      || opts.find((o) => String(o.value) === want);
    if (!hit) return false;
    setVal(el, hit.value);
    return true;
  };
  const setField = (names, value, isSelect) => {
    for (const n of names) {
      const el = byName(n);
      if (!el) continue;
      if (isSelect || el.tagName === 'SELECT') return pickSelect(el, value);
      return setVal(el, value);
    }
    return false;
  };

  const missing = [];
  if (!setField(['category_id', 'category'], rec.category, true)) missing.push('category');
  if (!setField(['type_id', 'type'], rec.animal, true)) missing.push('type');
  if (!setField(['purpose_id', 'purpose'], rec.purpose, true)) missing.push('purpose');
  setField(['coop'], rec.coop || '', false);
  setField(['count'], rec.quantity || '1', false);
  setField(['on_behalf'], onBehalf || '', false);
  if (rec.body_text && rec.body_text !== '??') setField(['prayer'], rec.body_text, false);

  // صفوف المُهدين: نضغط زر الإضافة لحد ما العدد يوصل
  const donors = Array.isArray(rec.donors) ? rec.donors : [];
  const rowCount = () => document.querySelectorAll('[name^="donors["]').length
    ? Math.max(...Array.from(document.querySelectorAll('[name^="donors["]')).map((e) => {
      const m = /donors\[(\d+)\]/.exec(e.name); return m ? Number(m[1]) + 1 : 0;
    })) : 0;
  const addBtn = Array.from(document.querySelectorAll('button, a')).find((b) => {
    const t = (b.textContent || '').trim();
    return t === '+' || t.includes('إضافة') || t.includes('اضافة') || (b.getAttribute('title') || '').includes('إضافة');
  });
  let guard = 0;
  while (rowCount() < donors.length && addBtn && guard < 20) { addBtn.click(); await sleep(150); guard += 1; }
  donors.forEach((d, i) => {
    setField(['donors[' + i + '][name]'], d.name || '', false);
    setField(['donors[' + i + '][discrimination]'], d.title2 || '', false);
    const g = String(d.gender || '').trim();
    setField(['donors[' + i + '][gender]'], (g === 'ذكر' || g === 'm' || g === 'male') ? '1' : '2', false);
    if (d.sook) setField(['donors[' + i + '][quota]'], d.sook, false);
  });

  const codeEl = byName('code');
  const form = (byName('category_id') || byName('category') || codeEl || document.body).closest('form');
  const submitBtn = form ? (form.querySelector('button[type="submit"]') ||
    Array.from(form.querySelectorAll('button')).find((b) => /حفظ|إرسال|ارسال|تسجيل|submit|save/i.test(b.textContent || ''))) : null;
  if (!form && !submitBtn) return { ok: false, error: 'مفيش زرار إرسال في صفحة الإنشاء.', missing };
  // الحفظ نفسه بيحصل من __donorsSubmit بعد ما شرط الرسالة يتحقق (الحلقة في راست).
  return { ok: true, filled: true, missing };
};

// رسالة «سيتم توليد الكود تلقائياً» جوه نفس صندوق حقل الكود.
window.__donorsCodeNote = function () {
  const lbl = document.querySelector("label[for='code']");
  const box = lbl ? lbl.parentElement : null;
  if (!box) return false;
  return Array.from(box.children).some(
    (el) => el.tagName === 'P'
      && (el.innerText || '').includes('سيتم توليد الكود تلقائياً')
      && el.offsetParent !== null
  );
};

// الإرسال: بنضغط زرار الحفظ بعد ما الشرط يتحقق.
window.__donorsSubmit = function () {
  const byName = (n) => document.querySelector('[name="' + n + '"]');
  const codeEl = byName('code');
  const form = (byName('category_id') || byName('category') || codeEl || document.body).closest('form');
  const submit = (form && (form.querySelector('button[type="submit"]') ||
    Array.from(form.querySelectorAll('button')).find((b) => /حفظ|إرسال|ارسال|تسجيل|submit|save/i.test(b.textContent || '')))) || null;
  if (form) {
    if (submit && typeof form.requestSubmit === 'function') form.requestSubmit(submit);
    else if (submit) submit.click();
    else form.submit();
  } else if (submit) submit.click();
  else return { ok: false, submitted: false, message: 'مفيش زرار إرسال في صفحة الإنشاء.' };
  return { ok: true, submitted: true };
};

// صفوف صفحة السجلات: الـ id والكود ونص الصف (للمقارنة بالكود).
window.__donorsRows = function () {
  const els = new Set();
  document.querySelectorAll('table tr').forEach((tr) => { if (tr.querySelector('td')) els.add(tr); });
  document.querySelectorAll('form[action*="sacrifices/"]').forEach((f) => {
    els.add(f.closest('tr') || f.parentElement || f);
  });
  return Array.from(els).map((row) => {
    const form = row.querySelector ? row.querySelector('form[action*="sacrifices/"]') : null;
    let id = form ? ((form.getAttribute('action') || '').split('/').filter(Boolean).pop() || '') : '';
    if (!id && row.querySelector) {
      const a = row.querySelector('a[href*="sacrifices/"]');
      const m = a ? /sacrifices\/(\d+)/.exec(a.getAttribute('href') || '') : null;
      if (m) id = m[1];
    }
    const cells = row.querySelectorAll ? Array.from(row.querySelectorAll('td')).map((td) => (td.innerText || '').trim()) : [];
    const inp = row.querySelector ? row.querySelector('input[name="code"]') : null;
    return { id, code: inp ? String(inp.value || '').trim() : (cells[0] || ''), cells, text: row.innerText || '' };
  });
};

// حذف كل الصفوف اللي على الموقع من صفحة السجلات.
window.__donorsListIds = function () {
  return Array.from(document.querySelectorAll('form[action*="sacrifices/"]'))
    .map((f) => (f.getAttribute('action') || '').split('/').filter(Boolean).pop())
    .filter((x) => x && /^\d+$/.test(x));
};

// حذف صف واحد. الحلقة والتحقق من الإيقاف بيحصلوا في راست عشان الإيقاف يشتغل بين الصفوف.
window.__donorsDeleteOne = async function (id) {
  const tokenEl = document.querySelector('input[name="_token"]');
  const token = tokenEl ? tokenEl.value : '';
  const body = new URLSearchParams({ _method: 'DELETE', _token: token });
  try {
    const r = await fetch('/sacrifices/' + id, { method: 'POST', body, credentials: 'same-origin',
      headers: { 'X-Requested-With': 'XMLHttpRequest' } });
    return { ok: r.ok || r.status === 302 || r.status === 0, status: r.status };
  } catch (e) {
    return { ok: false, error: String(e) };
  }
};
