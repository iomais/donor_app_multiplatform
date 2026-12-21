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
  // مقارنة النص زي div:has-text في Playwright: من غير محارف اتجاه وفروق مسافات
  const normText = (s) => String(s == null ? '' : s)
    .replace(/[\u200e\u200f\u2066-\u2069\u202a-\u202e\u061c]/g, '')
    .replace(/\s+/g, ' ')
    .trim();
  const pickSelect = (el, wanted) => {
    if (!el || !wanted) return false;
    const want = normText(wanted);
    const opts = Array.from(el.options || []);
    const hit = opts.find((o) => normText(o.textContent) === want)
      || opts.find((o) => normText(o.textContent).includes(want))
      || opts.find((o) => normText(o.value) === want);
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

  // ===== خانة الكود: بنشيلها قبل أي تعبئة =====
  // الموقع بيشيل خانة الكود ويحط مكانها «سيتم توليد الكود تلقائياً» أول ما
  // خانات التصنيف/النوع/الغرض تتلمس. لو الخانة فضلت موجودة، الحفظ بيبعت الكود
  // القديم اللي الموقع كان كاتبه فيها، والسجل بياخد كود من عندنا بدل كود الموقع.
  const setTriplet = (cat, typ, purp) => {
    const miss = [];
    if (!setField(['category_id', 'category'], cat, true)) miss.push('category');
    if (!setField(['type_id', 'type'], typ, true)) miss.push('type');
    if (!setField(['purpose_id', 'purpose'], purp, true)) miss.push('purpose');
    return miss;
  };
  const codeCleared = () => (window.__donorsCodeCleared ? window.__donorsCodeCleared() === true : false);
  const waitCleared = async (ms) => {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      if (codeCleared()) return true;
      await sleep(150);
    }
    return codeCleared();
  };
  // قيم مخالفة لبيانات السجل. أول تلاتة هي اللي المستخدم وافق عليها، والباقي
  // احتياطي لو الموقع مارضيش يغيّر حالته بالمجموعة الأولى.
  const DECOYS = [
    { cat: 'ذبائح يوم عرفه', type: 'بقرة', purpose: 'عقيقة' },
    { cat: 'ذبائح ش/ايهاب', type: 'بقرة', purpose: 'عقيقة' },
    { cat: 'اضاحي التيسير', type: 'ماعز', purpose: 'نذر' },
  ];
  // فتح قايمة التصنيف وقفلها من غير اختيار: أسرع طريقة بيرد بيها الموقع.
  const openCategoryList = async () => {
    try {
      const el = byName('category') || byName('category_id');
      if (!el) return false;
      const sib = el.nextElementSibling;
      const btn = sib && sib.tagName === 'BUTTON' ? sib
        : (el.parentElement ? el.parentElement.querySelector('button') : null);
      if (!btn) return false;
      btn.click();
      await sleep(400);
      const ok = await waitCleared(1500);
      // نقفل القايمة من غير ما نختار حاجة
      document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
      await sleep(200);
      return ok;
    } catch (e) {
      return false;
    }
  };
  // بنلف لحد ما خانة الكود تختفي. بيرجّع اللي اتجرب عشان يتسجل في النتيجة.
  const ensureAutoCode = async () => {
    const tried = [];
    if (codeCleared()) return { ok: true, via: 'already', tried };
    const opened = await openCategoryList();
    tried.push('فتح قايمة التصنيف');
    if (opened && codeCleared()) return { ok: true, via: 'open-category', tried };
    for (let i = 0; i < DECOYS.length; i += 1) {
      const d = DECOYS[i];
      setTriplet(d.cat, d.type, d.purpose);
      tried.push(d.cat + ' / ' + d.type + ' / ' + d.purpose);
      if (await waitCleared(2500)) return { ok: true, via: 'decoy:' + i, tried };
    }
    return { ok: false, via: '', tried };
  };

  // مكشوفة كمان عشان تتختبر لوحدها (وفي حالة احتجنا نتحقق منها من راست قبل الحفظ).
  window.__donorsEnsureAutoCode = ensureAutoCode;

  // ١) قبل تعبئة بيانات السجل: نشيل خانة الكود
  const auto = await ensureAutoCode();

  // ٢) بيانات السجل الحقيقية في نفس الصفحة، من غير ريفريش ولا رجوع
  const missing = [];
  const realMiss = setTriplet(rec.category, rec.animal, rec.purpose);
  realMiss.forEach((m) => missing.push(m));
  setField(['coop'], rec.coop || '', false);
  setField(['count'], rec.quantity || '1', false);
  // «عن»: لو السجل مافيهوش «عن» مش بنلمس الخانة أصلًا — الموقع بيحط فيها قيمة
  // افتراضية («صدقة بالاطعام عن») وهي مطلوبة، وتفضيتها بتخلي الحفظ يرفض بـ«مطلوب».
  if (onBehalf && String(onBehalf).trim()) setField(['on_behalf'], onBehalf, false);
  if (rec.body_text && rec.body_text !== '??') setField(['prayer'], rec.body_text, false);

  // عدد صفوف المتبرعين من أسماء الراديو الحقيقية على الموقع: donors.0.gender
  const rowCount = () => {
    const idx = new Set();
    document.querySelectorAll('input[type="radio"][name^="donors."]').forEach((el) => {
      const m = /^donors\.(\d+)\.gender$/.exec(el.name || '');
      if (m) idx.add(Number(m[1]));
    });
    return idx.size ? Math.max(...idx) + 1 : 0;
  };
  // زر «إضافة» بتاع المتبرعين: آخر button.btn.btn-sm نصه فيه إضافة (زي البايثون)
  const findAddBtn = () => {
    const list = Array.from(document.querySelectorAll('button.btn.btn-sm'))
      .filter((b) => (b.textContent || '').includes('إضافة'));
    return list.length ? list[list.length - 1] : null;
  };
  // الحقول اللي مالهاش name على الموقع: بنوصلها بالـplaceholder ورقم المتبرع
  const nthInput = (ph, i) => {
    const list = Array.from(document.querySelectorAll('input[placeholder="' + ph + '"]'));
    return list[i] || null;
  };
  const waitFor = async (fn, ms) => {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      const v = fn();
      if (v) return v;
      await sleep(150);
    }
    return fn();
  };
  // النوع: ذكر = 1 وأنثى = 2. بنقراه بنفس ترتيب الواجهة: hint الأول (المحلل
  // بيحط فيه نوع الاسم من اللقب أو من ذاكرة الأسماء)، وبعده حقل gender،
  // وأخيرًا الفاضي = ذكر زي البايثون (default).
  const genderValue = (d) => {
    const h = String(d && d.hint != null ? d.hint : '').trim();
    if (h === 'أنثى') return '2';
    if (h === 'ذكر') return '1';
    const g = String(d && d.gender != null ? d.gender : '').trim();
    return (g === '' || g === 'ذكر' || g === 'm' || g === 'male') ? '1' : '2';
  };
  const pickGender = async (i, val) => {
    if (!val) return false;
    const sel = 'input[type="radio"][name="donors.' + i + '.gender"][value="' + val + '"]';
    const el = await waitFor(() => document.querySelector(sel), 2000);
    if (!el) return false;
    el.click();
    await sleep(120);
    return el.checked === true;
  };
  // الصكوك: الـselect المخفي اللي فيه خيار «الصكوك»، رقمه = رقم المتبرع.
  // زي البايثون: نضغط الزر اللي جنبه ونختار النص، ولو مظبطش نضبط القيمة مباشرة.
  const pickSook = async (i, value) => {
    const want = String(value == null ? '' : value).trim();
    if (!want || want === '0') return true;
    const selects = Array.from(document.querySelectorAll('select.sr-only')).filter((s) =>
      Array.from(s.options || []).some((o) => (o.textContent || '').includes('الصكوك')));
    const el = selects[i];
    if (!el) return false;
    try {
      const sib = el.nextElementSibling;
      const btn = sib && sib.tagName === 'BUTTON' ? sib
        : (el.parentElement ? el.parentElement.querySelector('button') : null);
      if (btn) {
        btn.click();
        await sleep(300);
        const same = Array.from(document.querySelectorAll('div,span,li,button,a'))
          .filter((n) => normText(n.textContent) === want && n.offsetParent !== null);
        const opt = same.length ? same[same.length - 1] : null;
        if (opt) {
          opt.click();
          await sleep(150);
        }
      }
    } catch (e) {
      // بنكمل بالطريقة البديلة تحت
    }
    if (String(el.value) !== want) setVal(el, want);
    return String(el.value) === want;
  };

  // صفوف الرفع = صفوف تبويب «إضافة» بالحرف، جاية من الكور (site_rows).
  // المرافق اللي على نفس السطر داخل في نص الاسم، واللي في صف لوحده بقى صف
  // متبرع مستقل. مفيش أي مفهوم «مرافق» في الـ payload.
  const donors = Array.isArray(rec.site_rows)
    ? rec.site_rows
    : (Array.isArray(rec.donors) ? rec.donors : []);
  let guard = 0;
  while (rowCount() < donors.length && guard < 20) {
    const addBtn = findAddBtn();
    if (!addBtn) break;
    addBtn.click();
    await sleep(250);
    guard += 1;
  }
  if (rowCount() < donors.length) missing.push('donor rows');
  for (let i = 0; i < donors.length; i += 1) {
    const d = donors[i] || {};
    if (d.title2) {
      const t2 = nthInput('التمييز', i);
      if (t2) setVal(t2, d.title2);
      else missing.push('donors[' + i + '].title2');
    }
    const nm = nthInput('الإسم', i);
    if (nm) setVal(nm, d.name || '');
    else missing.push('donors[' + i + '].name');
    const gv = genderValue(d);
    if (!(await pickGender(i, gv))) missing.push('donors[' + i + '].gender');
    if (d.sook) {
      if (!(await pickSook(i, d.sook))) missing.push('donors[' + i + '].quota');
    }
  }

  // ٣) تأكيد قبل الحفظ: لو خانة الكود رجعت بعد تعبئة البيانات، نكرر الحلقة
  // ونعيد التلات خانات الحقيقية بس (مش صفوف المتبرعين، عشان ما نضيفش صفوف
  // زيادة على اللي اتعملوا).
  let rounds = 0;
  while (!codeCleared() && rounds < 2) {
    rounds += 1;
    await ensureAutoCode();
    setTriplet(rec.category, rec.animal, rec.purpose);
    await sleep(200);
  }
  const codeAuto = codeCleared();

  const codeEl = byName('code');
  const form = (byName('category_id') || byName('category') || codeEl || document.body).closest('form');
  const submitBtn = form ? (form.querySelector('button[type="submit"]') ||
    Array.from(form.querySelectorAll('button')).find((b) => /حفظ|إرسال|ارسال|تسجيل|submit|save/i.test(b.textContent || ''))) : null;
  if (!form && !submitBtn) return { ok: false, error: 'مفيش زرار إرسال في صفحة الإنشاء.', missing };
  // الحفظ نفسه بيحصل من __donorsSubmit بعد ما شرط الرسالة يتحقق (الحلقة في راست).
  return { ok: true, filled: true, missing, code_auto: codeAuto, code_rounds: rounds, code_decoy: auto };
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

// هل خانة الكود بقت «سيتم توليد الكود تلقائياً»؟ يعني اتشالت من الفورم، والحفظ
// مش هيبعت كود من عندنا. بنشوف الخانة نفسها الأول، وبعدها الرسالة اللي مكانها.
window.__donorsCodeCleared = function () {
  const el = document.querySelector('[name="code"]');
  const value = el ? String(el.value || '').trim() : '';
  if (value) return false;                 // فيه كود جاهز في الخانة = لسه مش متولّد
  if (window.__donorsCodeNote && window.__donorsCodeNote()) return true;
  const body = document.body ? String(document.body.innerText || '') : '';
  return !el && body.indexOf('سيتم توليد الكود تلقائياً') !== -1;
};

// حالة خانة الكود: رسالة التوليد التلقائي، أو خانة كود جاهزة بقيمة من الموقع.
// الموقع مش بيولّد تلقائي لكل التصنيفات، فالاتنين معناهم إن الفورم جاهز للحفظ.
window.__donorsCodeState = function () {
  const el = document.querySelector('[name="code"]');
  const value = el ? String(el.value || '').trim() : '';
  return {
    note: window.__donorsCodeNote ? window.__donorsCodeNote() : false,
    input: !!el,
    value,
    ready: (window.__donorsCodeNote ? window.__donorsCodeNote() : false) || (!!el && value !== ''),
  };
};

// الإرسال: بنختار الزرار بنصه بالظبط مش بأول تطابق فيه «حفظ»، لأن في الصفحة
// تلات أزرار كلها فيها «حفظ»: «حفظ» و«حفظ و إضافة آخر» و«حفظ و معاينة».
// mode = 'add'  → «حفظ و إضافة آخر» (بيفضل على صفحة الإنشاء بفورم جديد للسجل اللي بعده)
// mode = 'save' → «حفظ» العادي (بيرجّع لصفحة الذبائح)
window.__donorsSubmit = function (mode) {
  const byName = (n) => document.querySelector('[name="' + n + '"]');
  const norm = (s) => String(s || '').replace(/\s+/g, ' ').trim();
  const codeEl = byName('code');
  const form = (byName('category_id') || byName('category') || codeEl || document.body).closest('form');
  const scope = form || document;
  const btns = Array.from(scope.querySelectorAll('button')).filter(
    (b) => !b.disabled && (b.offsetParent !== null || scope === form)
  );
  const exact = (want) => btns.find((b) => norm(b.textContent) === want) || null;
  let want = mode === 'save' ? 'حفظ' : 'حفظ و إضافة آخر';
  let submit = exact(want);
  let matched = !!submit;
  if (!submit && want !== 'حفظ') {
    // الزرار مش موجود بنصه؟ بنرجع للحفظ العادي بدل ما ندوس زرار غلط
    want = 'حفظ';
    submit = exact(want);
  }
  if (!submit) return { ok: false, submitted: false, message: 'مفيش زرار «حفظ» في صفحة الإنشاء.' };
  // كليك حقيقي على الزرار: الموقع بيحط فلاج «حفظ و إضافة آخر» في onClick بتاعه،
  // وrequestSubmit بينفّذ submit بس من غير onClick — فالفلاج كان بيضيع والموقع
  // يرجع لصفحة السجلات. لو الكليك نفسه مش متاح، requestSubmit احتياطي.
  if (typeof submit.click === 'function') submit.click();
  else if (form && typeof form.requestSubmit === 'function') form.requestSubmit(submit);
  return { ok: true, submitted: true, button: want, matched };
};

// أخطاء الموقع من props بتاعة Inertia (errors) + رسايل الفلاش + أي نص خطأ ظاهر
// في الفورم. ده المصدر الحقيقي لسبب الرفض بدل التخمين من نص الصفحة.
window.__donorsErrors = function () {
  const out = { errors: {}, flash: {}, fields: [], shown: [], url: location.href };
  const el = document.querySelector('[data-page]') || document.getElementById('app');
  if (!el) return out;
  let page = null;
  try {
    page = JSON.parse(el.getAttribute('data-page') || '{}');
  } catch (e) {
    return out;
  }
  const props = (page && page.props) || {};
  const errs = props.errors || {};
  if (errs && typeof errs === 'object') {
    Object.keys(errs).forEach((k) => {
      const v = errs[k];
      const msg = Array.isArray(v) ? v.join(' / ') : String(v == null ? '' : v);
      if (!String(msg).trim()) return;
      out.errors[k] = String(msg).trim();
      out.fields.push(k);
    });
  }
  const flash = props.flash || {};
  if (flash && typeof flash === 'object') {
    ['error', 'errors', 'danger', 'warning', 'success', 'message', 'status'].forEach((k) => {
      if (!flash[k]) return;
      const v = flash[k];
      const msg = Array.isArray(v) ? v.join(' / ') : String(v);
      if (msg.trim()) out.flash[k] = msg.trim();
    });
  }
  // رسايل الخطأ المرسومة جوه الفورم (لو الصفحة مابتحطش errors في الـprops)
  const seen = {};
  Array.from(document.querySelectorAll('.text-red-500, .text-red-600, .text-danger, [class*="error"]')).forEach((n) => {
    const t = (n.innerText || '').trim();
    if (!t || t.length > 300 || seen[t]) return;
    seen[t] = true;
    out.shown.push(t);
  });
  out.shown = out.shown.slice(0, 8);
  return out;
};

// صفوف صفحة السجلات: الـ id والكود ونص الصف (للمقارنة بالكود).
// root = مستند الصفحة الحالية، أو مستند متحلل من HTML جاي من fetch (من غير تنقل).
window.__donorsRowsFrom = function (root) {
  const doc = root || document;
  const els = new Set();
  doc.querySelectorAll('table tr').forEach((tr) => { if (tr.querySelector('td')) els.add(tr); });
  doc.querySelectorAll('form[action*="sacrifices/"]').forEach((f) => {
    els.add(f.closest('tr') || f.parentElement || f);
  });
  // عمود الكود: من هيدر الجدول نفسه (العمود اللي عنوانه فيه «كود»). العمود
  // الأول في جدول الموقع خانة تحديد فاضية، فمينفعش ناخد أول خانة ككود.
  const codeIdx = (() => {
    const ths = Array.from(doc.querySelectorAll('table thead tr th'));
    for (let i = 0; i < ths.length; i++) {
      const t = (ths[i].innerText || ths[i].textContent || '').trim();
      if (t.indexOf('كود') !== -1) return i;
    }
    return 1;
  })();
  // أسماء المتبرعين لكل صف: من نفس مصدر الكور (props بتاعة Inertia)، مش من
  // شكل الجدول — عشان لوج الحذف يقول كود + أسماء زي لوج الرفع.
  const namesById = (() => {
    const map = {};
    try {
      const el = doc.querySelector('[data-page]') || doc.getElementById('app');
      const page = JSON.parse((el && el.getAttribute('data-page')) || '{}');
      const sac = page && page.props ? page.props.sacrifices : null;
      const list = Array.isArray(sac) ? sac : (sac && Array.isArray(sac.data) ? sac.data : []);
      list.forEach((r) => {
        if (r && r.id !== null && r.id !== undefined) {
          map[String(r.id)] = String(r.donors_names == null ? '' : r.donors_names);
        }
      });
    } catch (e) { /* props مش موجودة: بنسيب الأسماء فاضية */ }
    return map;
  })();
  return Array.from(els).map((row) => {
    const form = row.querySelector ? row.querySelector('form[action*="sacrifices/"]') : null;
    let id = form ? ((form.getAttribute('action') || '').split('/').filter(Boolean).pop() || '') : '';
    if (!id && row.querySelector) {
      const a = row.querySelector('a[href*="sacrifices/"]');
      const m = a ? /sacrifices\/(\d+)/.exec(a.getAttribute('href') || '') : null;
      if (m) id = m[1];
    }
    const cells = row.querySelectorAll ? Array.from(row.querySelectorAll('td')).map((td) => (td.innerText || td.textContent || '').trim()) : [];
    const inp = row.querySelector ? row.querySelector('input[name="code"]') : null;
    const cellCode = (cells[codeIdx] || '').trim() || (cells[1] || '').trim() || (cells[0] || '').trim();
    return {
      id,
      code: inp && String(inp.value || '').trim() ? String(inp.value).trim() : cellCode,
      names: namesById[String(id)] || '',
      cells,
      // المستند المتحلل مالوش layout، فـinnerText بيرجع فاضي — بنرجع لـtextContent
      text: row.innerText || row.textContent || '',
    };
  });
};

window.__donorsRows = function () {
  return window.__donorsRowsFrom(document);
};

// صفوف السجلات من props بتاعة Inertia (data-page) — دي الحاجة اللي بتيجي فعلاً
// في HTML صفحة السجلات: الجدول نفسه بيترسم بالجافاسكريبت، فالـHTML الخام مالوش
// صفوف. كل سجل في props فيه id وcode وdonors_names.
window.__donorsRowsFromProps = function (root) {
  const doc = root || document;
  try {
    const el = doc.querySelector('[data-page]') || doc.getElementById('app');
    if (!el) return [];
    const page = JSON.parse(el.getAttribute('data-page') || '{}');
    const sac = page && page.props ? page.props.sacrifices : null;
    const list = Array.isArray(sac) ? sac : (sac && Array.isArray(sac.data) ? sac.data : []);
    return list.map((r) => {
      const code = String(r && r.code != null ? r.code : '').trim();
      const names = String(r && r.donors_names != null ? r.donors_names : '').trim();
      return {
        id: String(r && r.id != null ? r.id : ''),
        code: code,
        names: names,
        cells: [],
        text: (code + ' ' + names).trim(),
      };
    });
  } catch (e) {
    return [];
  }
};

// نفس صفوف صفحة السجلات بس من غير ما نسيب صفحة الإنشاء: بنجيب /sacrifices
// بـfetch (نفس الأصل وبكوكيز الجلسة) ونقرا الـprops من الرد. الحذف أصلًا
// بيستخدم fetch نفس الأصل، فده مسار شغال في التطبيق.
window.__donorsRowsRemote = async function () {
  try {
    const res = await fetch('/sacrifices', { credentials: 'same-origin', headers: { 'Accept': 'text/html' } });
    if (!res || !res.ok) return { ok: false, error: 'HTTP ' + (res ? res.status : '?') };
    const html = await res.text();
    if (!html || html.length < 200) return { ok: false, error: 'رد فاضي من صفحة السجلات.' };
    const doc = new DOMParser().parseFromString(html, 'text/html');
    // props الأول (دي اللي فيها الأكواد)، والجدول كاحتياطي لو الصفحة اتغيّرت
    let rows = window.__donorsRowsFromProps(doc);
    if (!rows.length) rows = window.__donorsRowsFrom(doc);
    // الجلسة خلصت؟ صفحة الدخول فيها خانة كلمة مرور ومفيش سجلات
    if (!rows.length && doc.querySelector('input[type="password"]')) {
      return { ok: false, error: 'NEEDS_LOGIN:صفحة السجلات رجّعت شاشة الدخول.' };
    }
    return { ok: true, rows: rows };
  } catch (e) {
    return { ok: false, error: String(e) };
  }
};

// حذف كل الصفوف اللي على الموقع من صفحة السجلات.
window.__donorsListIds = function () {
  return Array.from(document.querySelectorAll('form[action*="sacrifices/"]'))
    .map((f) => (f.getAttribute('action') || '').split('/').filter(Boolean).pop())
    .filter((x) => x && /^\d+$/.test(x));
};

// توكن الحماية بتاع الموقع: صفحة السجلات مفيهاش أي <form> ولا input مخفي
// اسمه _token، فالتوكن لازم يتقري من props بتاعة الصفحة (csrf_token).
// لو مش موجود بنرجع للخانة المخفية وبعدها للميتا.
window.__donorsCsrf = function () {
  try {
    const el = document.querySelector('[data-page]') || document.getElementById('app');
    if (el) {
      const page = JSON.parse(el.getAttribute('data-page') || '{}');
      const t = page && page.props ? page.props.csrf_token : '';
      if (t) return String(t);
    }
  } catch (e) { /* props مش موجودة: بنكمل للاحتياطي */ }
  const inp = document.querySelector('input[name="_token"]');
  if (inp && inp.value) return String(inp.value);
  const meta = document.querySelector('meta[name="csrf-token"]');
  return meta ? String(meta.getAttribute('content') || '') : '';
};

// حذف صف واحد. الحلقة والتحقق من الإيقاف بيحصلوا في راست عشان الإيقاف يشتغل بين الصفوف.
window.__donorsDeleteOne = async function (id) {
  const token = window.__donorsCsrf();
  if (!token) return { ok: false, error: 'مفيش توكن حماية في الصفحة.' };
  const body = new URLSearchParams({ _method: 'DELETE', _token: token });
  try {
    const r = await fetch('/sacrifices/' + id, { method: 'POST', body, credentials: 'same-origin',
      headers: { 'X-Requested-With': 'XMLHttpRequest', 'X-CSRF-TOKEN': token } });
    return { ok: r.ok || r.status === 302 || r.status === 0, status: r.status };
  } catch (e) {
    return { ok: false, error: String(e) };
  }
};

// صفحة السجلات بتفتح على ذبائح اليوم (date_from = date_to = النهارده)،
// فبنجمع أكواد اللي في الصفحة (وكل صفحاتها) ونعلّم «تحديد الكل» لو موجود،
// ونرجّع الأكواد عشان نفتح بها معاينة الطباعة — نفس اللي بيتعمل بالإيد.
window.__donorsTodayPreview = async function (wanted) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const want = (Array.isArray(wanted) ? wanted : []).map((x) => String(x || '').trim()).filter(Boolean);
  let codes = [];
  let last = 1;
  let version = '';
  try {
    const el = document.getElementById('app');
    const pg = JSON.parse((el && el.dataset.page) || '{}');
    const s = pg.props ? pg.props.sacrifices : null;
    if (s && Array.isArray(s.data)) codes = s.data.map((x) => String(x.code || '')).filter(Boolean);
    last = (s && s.meta && s.meta.last_page) || 1;
    version = pg.version || '';
  } catch (e) {
    codes = [];
  }
  for (let p = 2; p <= last; p += 1) {
    try {
      const u = new URL(location.href);
      u.searchParams.set('page', p);
      const r = await fetch(u.toString(), {
        headers: {
          'X-Inertia': 'true',
          'X-Requested-With': 'XMLHttpRequest',
          'X-Inertia-Version': version,
        },
      });
      const j = await r.json();
      const d = (j.props && j.props.sacrifices && j.props.sacrifices.data) || [];
      codes = codes.concat(d.map((x) => String(x.code || '')).filter(Boolean));
    } catch (e) {
      break;
    }
  }
  // الكود على الموقع فيه علامات اتجاه مخفية (LRI/PDI/LRM)، فبنقارن بعد تنضيفها
  const norm = (v) =>
    String(v || '')
      .replace(/[\u200e\u200f\u2066-\u2069\u202a-\u202e]/g, '')
      .replace(/\s+/g, '')
      .toUpperCase();

  if (want.length) {
    // مدى محدد: بنعلّم صفوف الأكواد دي بس، ونسيب أي صف تاني فاضي
    let matched = 0;
    try {
      const wantSet = {};
      want.forEach((c) => {
        wantSet[norm(c)] = true;
      });
      document.querySelectorAll('tbody tr, table tr').forEach((tr) => {
        const box = tr.querySelector('input[type="checkbox"]');
        if (!box) return;
        const txt = norm(tr.innerText);
        const hit = Object.keys(wantSet).some((w) => w && txt.indexOf(w) >= 0);
        if (box.checked !== hit) box.click();
        if (hit) matched += 1;
      });
      await sleep(250);
    } catch (e) {
      // لو الجدول مختلف، الأكواد نفسها كفاية للمعاينة
    }
    // نبعث كود الموقع نفسه لو الكود بتاعنا موجود في الصفحة
    const byNorm = {};
    codes.forEach((c) => {
      byNorm[norm(c)] = c;
    });
    const out = want.map((c) => byNorm[norm(c)] || c);
    return { codes: out, count: out.length, matched: matched, url: location.href, picked: 'range' };
  }
  // مفيش مدى: «تحديد الكل» لذبائح اليوم
  try {
    const all =
      document.querySelector('thead input[type="checkbox"]') ||
      document.querySelector('input[type="checkbox"]');
    if (all && !all.checked) {
      all.click();
      await sleep(250);
    }
  } catch (e) {
    // مفيش تحديد كل — الأكواد كفاية
  }
  return { codes, count: codes.length, matched: codes.length, url: location.href, picked: 'today' };
};
