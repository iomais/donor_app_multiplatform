// واجهة سطح المكتب: كل المنطق في الـ core (Rust)، والملف ده بيرسم ويعرض.
// في وضع المعاينة (من غير Tauri) بيشتغل ببيانات تجريبية عشان تصميم الواجهة يتشاف.

const tauri = window.__TAURI__ && window.__TAURI__.core ? window.__TAURI__.core : null;
const demo = !tauri;

// الحد الأقصى لعدد الصكوك في السجل الواحد (وفي المتبرع الواحد كمان)
const MAX_SOOK = 7;

// ---------- صيغة العدد بالعربية الفصحى: مفرد / مثنى / جمع قلة (3-10) / تمييز مفرد (11+) ----------
function arCount(n, one, two, few, many) {
  const v = Number(n) || 0;
  if (v === 1) return one;
  if (v === 2) return two;
  if (v >= 3 && v <= 10) return v + ' ' + few;
  return v + ' ' + many;
}

// ---------- إحساس البرنامج الأصلي: مفيش كليك يمين ولا تحديد نص ----------
// القائمة والتحديد مسموحين بس في خانات الكتابة/التعديل (input, textarea, contenteditable).
const EDITABLE_SEL = 'textarea, input:not([type=checkbox]):not([type=radio]):not([type=button]):not([type=submit]):not([type=reset]), [contenteditable=""], [contenteditable="true"]';
// السجلات (سجل الرفع وسجل الاستماع) استثناء: نصها بيتحدد ويتنسخ عادي
const SELECTABLE_SEL = '.upload-log';
function editableTarget(t) {
  const node = t && t.nodeType === 1 ? t : (t && t.parentElement);
  if (!node || !node.closest) return false;
  return !!(node.closest(EDITABLE_SEL) || node.closest(SELECTABLE_SEL));
}
document.addEventListener('contextmenu', (e) => {
  if (!editableTarget(e.target)) e.preventDefault();
}, true);
document.addEventListener('selectstart', (e) => {
  if (!editableTarget(e.target)) e.preventDefault();
}, true);
document.addEventListener('dragstart', (e) => {
  if (!editableTarget(e.target)) e.preventDefault();
}, true);

const state = {
  records: [],
  options: null,
  view: 'records',
  sort: { col: 'serial', dir: 'asc' },
  statusFilter: 'الكل',
  typeFilter: 'الكل',
  // فلتر النوع بالكروت: أكتر من نوع مع بعض = اتحاد، وفاضي = الكل
  animalFilters: [],
  agentFilter: '',
  coopFilter: '',
  search: '',
  editing: null,
  // رقم السجل المفتوح في تبويب «إضافة» (نفس المسلسل بتاع تبويب السجل)
  navSerial: null,
  selected: new Set(),
  recordsPath: '',
  parsed: [],
  listen: { mode: 'approve', running: false, status: 'offline', stopped: false, loggedOut: false, linked: false, startAfterConnect: false, checked: false, paused: false, awaitQr: false, qr: '', installed: false, supported: true, fileName: 'donor_listener.exe', count: 0, excluded: [], feed: [], dropped: {}, groups: [], groupId: '', groupName: '', groupSent: false, pendingStart: false, setupLines: [], pairCode: '', pairPhone: '', pairBusy: false, qrRefreshing: false },
};

const STATUS_CYCLE = ['معتمد', 'مراجعة', 'مرفوع', 'محذوف', 'الكل'];
const TYPE_CYCLE = ['الكل', 'ذبائح', 'أضاحي'];

const DEMO_OPTIONS = {
  animals: ['خروف', 'ماعز', 'بقرة'],
  purposes: ['صدقة', 'عقيقة', 'نذر', 'أضحية', 'أخرى'],
  categories: ['ذبائح امه واحده', 'ذبائح نور البخاري', 'ذبائح يوم عرفه'],
  category_options: ['ذبائح امه واحده', 'ذبائح نور البخاري', 'ذبائح ش/ايهاب', 'ذبائح يوم عرفه'],
  adahi_categories: ['أضاحي النبيلة', 'أضاحي عمر', 'أضاحي محمود ماهر'],
  coops: ['مؤسسة الخير', 'مؤسسة النبيلة', 'مؤسسة الرحمة'],
  titles: ['الحاج', 'الحاجة', 'الدكتور', 'المهندس'],
  title2: ['عائلة', 'أسرة'],
  intentions: ['صدقة', 'عقيقة', 'نذر'],
  professions: ['طبيب', 'مهندس', 'معلم'],
  agent_settings: {
    'ذبائح امه واحده': { code_letter: 'UW', phones: ['0100 111 2233', '0122 445 6677'], default_coop: 'مؤسسة الخير' },
    'ذبائح نور البخاري': { code_letter: 'NB', phones: ['0109 887 7665'], default_coop: 'نور البخاري' },
    'ذبائح ش/ايهاب': { code_letter: 'EH' },
    'ذبائح يوم عرفه': { code_letter: 'عرفة', phones: ['0106 332 1188'] },
    'أضاحي النبيلة': { use_custom: true, code_letter: 'KR', phones: ['0111 200 3040'], default_coop: 'مؤسسة النبيلة' },
    'أضاحي عمر': { code_letter: 'OR' },
    'أضاحي محمود ماهر': { code_letter: 'ZA', phones: ['0128 556 7788'], default_coop: 'مؤسسة الرحمة' },
  },
  max_sook: 7,
  listen_group: '',
};

const DEMO_RECORDS = [
  {
    code: '1001', category: 'مسجد الرحمة', coop: 'مؤسسة الخير', quantity: '1',
    animal: 'خروف', purpose: 'صدقة', intention: '', title: 'الحاج',
    donors: [{ sook: '1', profession: 'عائلة', name: 'أحمد محمود', gender: 'm' }],
    body_text: '', timestamp: '2026-12-03T09:00:00', status: 'معتمد',
  },
  {
    code: '1002', category: 'دار الأيتام', coop: '', quantity: '1',
    animal: 'بقرة', purpose: 'عقيقة', intention: '', title: '',
    donors: [
      { sook: '2', profession: 'أسرة', name: 'محمد علي حسن', gender: 'm' },
      { sook: '3', profession: '', name: 'فاطمة عبد الله', gender: 'f' },
    ],
    body_text: 'الذبح في دار الأيتام بالمنطقة الصناعية', timestamp: '2026-12-04T10:30:00',
    status: 'مراجعة',
  },
  {
    code: '1003', category: 'مسجد الرحمة', coop: '', quantity: '3',
    animal: 'ماعز', purpose: 'نذر', intention: '', title: 'الحاجة',
    donors: [{ sook: '', profession: '', name: 'سعيد إبراهيم', gender: 'm' }],
    body_text: '', timestamp: '2026-12-05T12:00:00', uploaded: true,
  },
  {
    code: '1004', category: 'مسجد الرحمة', coop: '', quantity: '2',
    animal: 'خروف', purpose: 'صدقة', intention: '', title: '',
    donors: [{ sook: '', profession: '', name: 'منى سالم', gender: 'f' }],
    body_text: '', timestamp: '2026-12-06T08:15:00', deleted: true,
  },
];

// ---------- أدوات ----------
const el = (id) => document.getElementById(id);

function statusOf(rec) {
  if (rec.deleted === true) return 'محذوف';
  if (rec.uploaded === true) return 'مرفوع';
  const s = (rec.status || '').trim();
  return s || 'معتمد';
}

function statusClass(status) {
  return { 'مرفوع': 'uploaded', 'محذوف': 'deleted', 'مراجعة': 'review' }[status] || 'approved';
}

function quantityOf(rec) {
  const n = parseInt(String(rec.quantity ?? '1').replace(/[^\d-]/g, ''), 10);
  if (!Number.isFinite(n) || n < 1) return 1;
  return n;
}

function animalType(rec) {
  const animal = (rec.animal || '').trim();
  const purpose = (rec.purpose || '').trim() || 'أضحية';
  return animal ? animal + ' / ' + purpose : purpose;
}

function peopleOf(rec) {
  const donors = Array.isArray(rec.donors) ? rec.donors : [];
  const names = donors
    .map((d) => {
      const sook = (d.sook || '').trim();
      const name = (d.name || '').trim();
      let out = [sook, name].filter(Boolean).join(' ');
      if (!out) out = (d.profession || '').trim();
      return out;
    })
    .filter(Boolean);
  return names.length ? names.join('، ') : '—';
}

function totalsOf(records) {
  const totals = { 'خروف': 0, 'ماعز': 0, 'بقرة': 0 };
  records.forEach((rec) => {
    if (statusOf(rec) === 'محذوف') return;
    const animal = (rec.animal || '').trim();
    if (animal in totals) totals[animal] += quantityOf(rec);
  });
  return totals;
}

// اللقب الأول للكارت: لقب السجل، ولو فاضي لقب أول متبرع، و«بإذن الله» لأي لقب
// فيه «المغفور» — نفس قاعدة الكور بالحرف (record_title1 + MARTYR_SUFFIX).
function cardTitle1(rec) {
  const r = rec || {};
  const donors = Array.isArray(r.donors) ? r.donors : [];
  let t1 = String(r.title || '').trim();
  if (t1 && t1.indexOf('المغفور') >= 0 && t1.indexOf('بإذن') < 0 && t1.indexOf('باذن') < 0) t1 += ' بإذن الله';
  return t1;
}

function cardLines(rec) {
  // سطور العرض من المصدر الوحيد في الكور (card_lines). الواجهة بترسم السطور
  // دي زي ما هي، ومابتحسبش شكلها بنفسها.
  const src = Array.isArray(rec.card_lines) ? rec.card_lines : null;
  if (src && src.length) {
    const donors = Array.isArray(rec.donors) ? rec.donors : [];
    return src
      .filter((l) => l && String(l.text || '').trim())
      .map((l) => {
        const kind = String(l.kind || '');
        let text = String(l.text || '').trim();
        // الصك بيانات المتبرع، بيتحط قبل الاسم في سطر المتبرع بس
        if (kind === 'donor' && l.donor !== null && l.donor !== undefined) {
          const sook = String((donors[l.donor] || {}).sook || '').trim();
          if (sook) text = sook + ': ' + text;
        }
        let cls = '';
        if (kind === 'donor' || kind === 'companion') cls = 'donor';
        else if (kind === 'note') cls = 'note';
        else if (kind === 'category' || kind === 'coop') cls = 'head-line';
        return { text, cls };
      });
  }
  const lines = [];
  const category = (rec.category || '').trim();
  const coop = (rec.coop || '').trim();
  if (category || coop) lines.push({ text: [category, coop].filter(Boolean).join('  |  '), cls: 'head-line' });
  // الترويسة دي اتضافت من وكيل الباتش المختار، مش مكتوبة في الرسالة
  if (rec.agent_from_batch) lines.push({ text: 'ترويسة يدوية', cls: 'batch-chip' });

  const qty = quantityOf(rec);
  const animal = (rec.animal || '').trim();
  const purpose = (rec.purpose || '').trim() || 'أضحية';
  const intention = (rec.intention || '').trim();
  let second = [qty, animal, purpose].filter((x) => x !== '').join(' ');
  if (intention) second += ' ' + intention;
  if (second.trim()) lines.push({ text: second.trim(), cls: '' });

  const donors = Array.isArray(rec.donors) ? rec.donors : [];
  if (donors.length) {
    const title1 = cardTitle1(rec);
    lines.push({ text: 'بالإطعام عن كلٍّ من' + (title1 ? ' ' + title1 : '') + ':', cls: '' });
    const multi = donors.length > 1;
    donors.forEach((d) => {
      const sook = (d.sook || '').trim();
      const title2 = (d.profession || '').trim();
      const name = (d.name || '').trim();
      let line = sook ? sook + ': ' : '';
      if (title2) line += title2 + '/ ';
      line += name;
      const text = line.trim();
      // سجل فيه أكتر من متبرع: المرافق بيفضل بشكل اللي جاي في الرسالة —
      // على نفس سطر صاحبه لو كان معاه، وفي سطر لوحده لو كان لوحده.
      const companion = (d.companion || '').trim();
      const inline = multi && !!companion && d.companion_inline === true;
      if (text) lines.push({ text: inline ? (text + ' ' + companion).trim() : text, cls: 'donor' });
      if (companion && !(inline && text)) lines.push({ text: companion, cls: 'donor' });
    });
  }

  const body = (rec.body_text || '').trim();
  if (body) lines.push({ text: body, cls: 'note' });
  return lines;
}

function dateLabel(ts) {
  const d = new Date(ts || Date.now());
  if (Number.isNaN(d.getTime())) return '';
  const days = ['الأحد', 'الاثنين', 'الثلاثاء', 'الأربعاء', 'الخميس', 'الجمعة', 'السبت'];
  return days[d.getDay()] + ':' + d.getDate() + '/' + (d.getMonth() + 1);
}

// تأكيد داخل التطبيق بدل confirm() بتاع النظام: نفس شكل حوارات التطبيق،
// عربي RTL، «موافق» على اليمين و«إلغاء» على الشمال، وبيرجّع true/false.
function appConfirm(message) {
  const box = el('confirm-dlg');
  const okBtn = el('confirm-ok');
  const cancelBtn = el('confirm-cancel');
  el('confirm-msg').textContent = String(message || '');
  box.hidden = false;
  okBtn.focus();
  return new Promise((resolve) => {
    const done = (value) => {
      box.hidden = true;
      okBtn.removeEventListener('click', onOk);
      cancelBtn.removeEventListener('click', onCancel);
      document.removeEventListener('keydown', onKey, true);
      resolve(value);
    };
    const onOk = () => done(true);
    const onCancel = () => done(false);
    // Escape = إلغاء زي أي حوار
    const onKey = (e) => {
      if (e.key === 'Escape') { e.preventDefault(); done(false); }
    };
    okBtn.addEventListener('click', onOk);
    cancelBtn.addEventListener('click', onCancel);
    document.addEventListener('keydown', onKey, true);
  });
}

function toast(message, isError = false) {
  const box = el('toast');
  box.textContent = message;
  box.className = 'toast' + (isError ? ' error' : '');
  box.hidden = false;
  clearTimeout(toast._t);
  toast._t = setTimeout(() => { box.hidden = true; }, 4200);
}

// ---------- قراءة/كتابة ----------
async function loadAll() {
  if (demo) {
    state.records = DEMO_RECORDS.slice();
    state.options = DEMO_OPTIONS;
    return;
  }
  state.records = await tauri.invoke('list_records');
  state.options = await tauri.invoke('load_options');
  await loadAgentDefaults();
  // «بالتعاون مع» اللي المستخدم غيّره بنفسه بيفضل للجلسة بس: أول تشغيل جديد
  // بيرجع لافتراضي الوكيل. فالاختيار القديم بيتشال من الملف هنا.
  if (state.options && typeof state.options === 'object' && 'batch_coop' in state.options) {
    delete state.options.batch_coop;
    batchCoopOverride = null;
    try { await tauri.invoke('save_options', { options: state.options }); } catch (_) {}
  }
}

// نسخ مسار البيانات كامل للكليبورد، والأيقونة تبقى علامة صح لثانية
async function copyDataDir() {
  const btn = el('btn-copy-dir');
  const text = el('data-dir').textContent.trim();
  if (!text || text === '…') return toast('لم يتم تحميل المسار بعد.', true);
  let ok = false;
  try {
    await navigator.clipboard.writeText(text);
    ok = true;
  } catch (err) {
    // احتياطي لو الكليبورد API مش متاح
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.cssText = 'position:fixed;opacity:0;top:0;left:0';
    document.body.appendChild(ta);
    ta.select();
    try { ok = document.execCommand('copy'); } catch (e) { ok = false; }
    ta.remove();
  }
  if (!ok) return toast('تعذر نسخ المسار.', true);
  btn.classList.add('copied');
  btn.title = 'تم النسخ';
  clearTimeout(copyDataDir._t);
  copyDataDir._t = setTimeout(() => { btn.classList.remove('copied'); btn.title = 'نسخ المسار'; }, 1000);
}

async function refreshInfo() {
  if (demo) {
    el('data-dir').textContent = '(وضع المعاينة) مجلد بيانات التطبيق على ويندوز';
    el('setup-count').textContent = String(state.records.length);
    el('setup-version').textContent = '0.1.2';
    state.recordsPath = '(وضع المعاينة) records.json';
    return;
  }
  const info = await tauri.invoke('app_info');
  state.recordsPath = info.records_path || '';
  el('data-dir').textContent = info.dir;
  el('setup-count').textContent = String(info.count);
  el('setup-version').textContent = info.version;
}

// ---------- الرسم ----------
function setView(view) {
  // تبويب التهيئة مقفول: مفيش فتح ليه من أي مكان
  if (view === 'setup') return;
  const prevView = state.view;
  state.view = view;
  // توجل «اعتماد / تهيئة» في تبويب الاستماع بياخد اسم التبويب النشط
  const activeMode = view === 'setup' ? 'clean' : 'approve';
  if (state.listen.mode !== activeMode) state.listen.mode = activeMode;
  document.querySelectorAll('.rail-btn').forEach((b) => {
    b.classList.toggle('active', b.dataset.view === view);
  });
  ['records', 'add', 'setup', 'approve', 'upload', 'listen', 'settings'].forEach((name) => {
    el('view-' + name).hidden = name !== view;
  });
  if (view === 'records') renderRecords();
  if (view === 'add') {
    if (!el('donors-list').children.length) renderDonors();
    renderAddRows();
    syncAddTypeUi();
    renderNav();
    renderPreview();
  }
  if (view === 'setup') renderSetupPreview();
  if (view === 'approve') renderApprove();
  if (view === 'upload') {
    // لو جاي من تبويب السجل وفيه اختيار: الاختيار بينتقل معاه لتبويب الرفع
    if (prevView === 'records' && state.selected.size) uploadCarrySelection();
    renderUpload();
  }
  if (view === 'listen') { renderListen(); listenQuietCheck(); }
  if (view === 'settings') renderSetup();
}

function filteredRecords() {
  const q = state.search.trim().toLowerCase();
  const animals = state.animalFilters || [];
  return state.records.filter((rec) => {
    // المحذوف مش بيظهر في القايمة العادية — ليه فلتر لوحده
    const st = statusOf(rec);
    if (state.statusFilter === 'محذوف') {
      if (st !== 'محذوف') return false;
    } else if (st === 'محذوف') {
      return false;
    } else if (state.statusFilter !== 'الكل' && st !== state.statusFilter) {
      return false;
    }
    const isAdahi = (rec.purpose || '').trim() === 'أضحية';
    if (state.typeFilter === 'ذبائح' && isAdahi) return false;
    if (state.typeFilter === 'أضاحي' && !isAdahi) return false;
    // كروت النوع: مختار واحد أو أكتر = السجلات من الأنواع دي بس
    if (animals.length && !animals.includes(String(rec.animal || '').trim())) return false;
    if (state.agentFilter && String(rec.category || '').trim() !== state.agentFilter) return false;
    if (state.coopFilter && String(rec.coop || '').trim() !== state.coopFilter) return false;
    if (!q) return true;
    const haystack = [rec.code, peopleOf(rec), rec.category, rec.coop].join(' ').toLowerCase();
    return haystack.includes(q);
  });
}

// المسلسل الثابت: مكان السجل في الملف + 1. المحذوف بيفضل واخد رقمه، فالأرقام
// فيها فراغات — وده اللي بيخلي «رقم السجل» في تبويب إضافة يطابق تبويب السجل.
function serialOf(rec) {
  const i = (state.records || []).indexOf(rec);
  return i >= 0 ? i + 1 : null;
}

function sortValue(rec, col) {
  if (col === 'serial') return serialOf(rec) || 0;
  if (col === 'code') {
    const n = parseInt(rec.code, 10);
    return Number.isFinite(n) ? String(n).padStart(12, '0') : String(rec.code || '');
  }
  if (col === 'quantity') return quantityOf(rec);
  if (col === 'animal') return animalType(rec);
  if (col === 'people') return peopleOf(rec);
  if (col === 'status') return statusOf(rec);
  return '';
}

// بطاقات الإحصاء زي تبويب السجل في السكريبت القديم: شريط لون فوق، رقم كبير،
// ووصف تحته — وبتتحسب على كل السجلات، مش على المفلتر.
const STAT_CARDS = [
  { key: 'records', title: 'السجلات', emoji: '📋', color: '#173b59' },
  { key: 'donors', title: 'المتبرعون', emoji: '👥', color: '#5b4b8a' },
  { key: 'خروف', title: 'خروف', emoji: '🐑', color: '#2e7d32' },
  { key: 'ماعز', title: 'ماعز', emoji: '🐐', color: '#1565c0' },
  { key: 'بقرة', title: 'بقرة', emoji: '🐄', color: '#c2571a' },
];

// «مجموعة العمل» اللي أرقام الكروت بتتفصّل عليها:
// - مفيش صفوف محددة: السجلات اللي بتعدي الفلاتر (نوع/وكيل/حالة/وضع/بحث)
// - فيه صفوف محددة في الجدول: الصفوف دي بس، وجوه الأنواع المختارة
function workingRecords() {
  const base = filteredRecords();
  if (!state.selected || !state.selected.size) return base;
  return base.filter((rec) => state.selected.has(rowKey(rec)));
}

// أرقام الكروت = تفصيل مجموعة العمل الحالية، مهما كانت طريقة الاختيار.
function statValues() {
  const out = { records: 0, donors: 0, 'خروف': 0, 'ماعز': 0, 'بقرة': 0 };
  const set = workingRecords();
  out.records = set.length;
  set.forEach((rec) => {
    const animal = String(rec.animal || '').trim();
    if (animal in out) out[animal] += Number(rec.quantity) || 1;
    out.donors += Array.isArray(rec.donors) ? rec.donors.length : 0;
  });
  return out;
}

// كروت النوع (خروف/ماعز/بقرة) هي فلتر السجل: ضغطة تعزل النوع، ضغطة تانية تلغيه،
// وأكتر من كارت مع بعض = الأنواع دي مع بعض. كروت المتبرعين والسجلات للعرض بس.
const FILTER_CARDS = ['خروف', 'ماعز', 'بقرة'];

function renderStatCards() {
  const box = el('stat-cards');
  if (!box) return;
  const values = statValues();
  const picked = state.animalFilters || [];
  // كارت «السجلات» بقى هو زرار «تحديد الكل»: بياخد شكل الكارت المختار لما كل المعروض محدد.
  const visible = filteredRecords();
  const allSelected = visible.length > 0 && visible.every((r) => state.selected.has(rowKey(r)));
  box.innerHTML = STAT_CARDS.map((card) => {
    // كارت «السجلات» وكارت «المتبرعين» مربوطين ببعض: الضغط على أي واحد فيهم
    // بيحدد كل المعروض، والضغط تاني بيشيل التحديد من الاتنين مع بعض.
    const selectAll = card.key === 'records' || card.key === 'donors';
    const filterable = FILTER_CARDS.includes(card.key);
    const sel = selectAll ? allSelected : (filterable && picked.includes(card.key));
    const clickable = filterable || selectAll;
    return '<div class="stat-card' + (clickable ? ' filterable' : '') + (sel ? ' sel' : '') + '"' +
      (filterable ? ' data-animal="' + card.key + '"' : '') +
      (selectAll ? ' data-select-all="1" title="تحديد كل السجلات الظاهرة"' : '') +
      ' style="--c:' + card.color + '">' +
      '<span class="strip" style="background:' + card.color + '"></span>' +
      '<span class="num" style="color:' + card.color + '">' + values[card.key] + '</span>' +
      '<span class="cap">' + card.emoji + ' ' + card.title + '</span>' +
    '</div>';
  }).join('');
}

// قيم فلتر الوكلاء/المتعاونين: من السجلات الموجودة بس
function uniqueFieldOf(pick) {
  const out = [];
  (state.records || []).forEach((rec) => {
    const v = String(pick(rec) || '').trim();
    if (v && !out.includes(v)) out.push(v);
  });
  return out.sort((a, b) => a.localeCompare(b, 'ar'));
}

function fillFilterSelect(sel, allLabel, values, current) {
  if (!sel) return;
  sel.innerHTML = '<option value="">' + escapeHtml(allLabel) + '</option>' +
    values.map((v) => '<option value="' + escapeHtml(v) + '">' + escapeHtml(v) + '</option>').join('');
  sel.value = values.includes(current || '') ? current : '';
}

function renderFilters() {
  // الوكيل = فئة السجل (مفيش حقل وكيل مخزّن في السجل)، والمتعاون = خانة «التعاون»
  const agents = uniqueFieldOf((rec) => rec.category);
  const coops = uniqueFieldOf((rec) => rec.coop);
  if (state.agentFilter && !agents.includes(state.agentFilter)) state.agentFilter = '';
  if (state.coopFilter && !coops.includes(state.coopFilter)) state.coopFilter = '';
  fillFilterSelect(el('filter-agent'), 'كل الوكلاء', agents, state.agentFilter);
  fillFilterSelect(el('filter-coop'), 'كل المتعاونين', coops, state.coopFilter);
}

// ---------- تحديد السجلات ----------
function rowKey(rec) {
  const code = String(rec && rec.code ? rec.code : '').trim();
  return code || '#' + state.records.indexOf(rec);
}

function pruneSelection() {
  const alive = new Set(state.records.map(rowKey));
  Array.from(state.selected).forEach((k) => {
    if (!alive.has(k)) state.selected.delete(k);
  });
}

// حالة أزرار الشغل على المحدد (النقل للرفع + عكس التحديد)
function updateSelectionUI(rows) {
  // زرار «تحديد الكل» بقى كارت عدد السجلات نفسه (شوف renderStatCards)
  const none = state.selected.size === 0;
  const move = el('btn-move-upload');
  if (move) move.disabled = none;
  // «عكس التحديد» ملهوش معنى ومفيش حاجة محددة، فبيتقفل لحد ما يبقى فيه اختيار
  const inv = el('btn-invert');
  if (inv) inv.disabled = none;
}

// نقل المحدد لتبويب الرفع: بنكتب أرقام السجلات في «متفرقة»
// (الرقم = ترتيب السجل في قائمة الرفع، وهي السجلات غير المحذوفة بترتيب الملف).
// نفس الدالة بتشتغل لما المستخدم يدوس تبويب «رفع» وهو في تبويب السجل وفيه اختيار.
function uploadCarrySelection() {
  // تبويب الرفع بقى شغال على ملف الجيسون اللي المستخدم فيه
  upload.loaded = true;
  const live = uploadLive();
  const picked = state.records.filter((rec) => state.selected.has(rowKey(rec)));
  const numbers = [];
  const missing = [];
  picked.forEach((rec) => {
    const idx = live.indexOf(rec);
    if (idx >= 0) numbers.push(idx + 1);
    else missing.push(rec);
  });
  const uniq = Array.from(new Set(numbers)).sort((a, b) => a - b);
  const contiguous = uniq.every((n, i) => i === 0 || n === uniq[i - 1] + 1);
  if (uniq.length) {
    // متتالية = من/إلى، ومتفرقة = أرقام بينها فجوات
    if (contiguous) {
      el('upload-from').value = String(uniq[0]);
      el('upload-to').value = String(uniq[uniq.length - 1]);
      el('upload-stray').value = '';
    } else {
      // غير متتالية = «متفرقة» بس، و«من»/«إلى» بيفضلوا فاضيين
      el('upload-from').value = '';
      el('upload-to').value = '';
      el('upload-stray').value = uniq.join(', ');
    }
  }
  upload.lastCarry = { uniq, missing, contiguous };
  return upload.lastCarry;
}

function moveSelectedToUpload() {
  if (state.selected.size) uploadCarrySelection();
  setView('upload');
  const res = upload.lastCarry || { uniq: [], missing: [], contiguous: true };
  const uniq = res.uniq;
  if (!uniq.length) {
    toast('السجلات المحددة ليست في قائمة الرفع (محذوفة)، ولا يوجد ما يمكن نقله.', true);
    return;
  }
  const targets = uploadTargets();
  uploadLog('نقل من تبويب السجل: ' + uniq.length + ' سجل — ' +
    (res.contiguous ? 'من ' + uniq[0] + ' إلى ' + uniq[uniq.length - 1] : 'أرقام ' + uniq.join('، ')));
  if (res.missing.length) {
    const codes = res.missing.map((r) => String(r.code || '')).filter(Boolean).join('، ');
    uploadLog('تم تخطي ' + res.missing.length + ' سجل ليس في قائمة الرفع (محذوف): ' + codes, 'bad');
    toast('تم نقل ' + targets.length + ' سجل، وتم تخطي ' + res.missing.length + ' سجل محذوف.', true);
  } else {
    toast('تم نقل ' + targets.length + ' سجل إلى تبويب الرفع.');
  }
}

// عكس التحديد: المحدد يتشال وغير المحدد يتحدد (على السجلات المعروضة)
function invertSelection() {
  const rows = filteredRecords();
  rows.forEach((r) => {
    const key = rowKey(r);
    if (state.selected.has(key)) state.selected.delete(key);
    else state.selected.add(key);
  });
  renderRecords();
}

// الضغط مرة يحدد كل المعروض، والضغط تاني يشيل التحديد
function toggleSelectAll() {
  const rows = filteredRecords();
  const all = rows.length > 0 && rows.every((r) => state.selected.has(rowKey(r)));
  if (all) state.selected.clear();
  else rows.forEach((r) => state.selected.add(rowKey(r)));
  renderRecords();
}

// أسباب المراجعة في جدول السجل: الحالة نفسها «مراجعة» (وكل الأسباب في title
// بتاعها)، وأول سبب في سطر صغير تحت اسم المتبرع — من غير أي اسم تاني.
function recordReviewFlags(rec) {
  return (Array.isArray(rec && rec.flags) ? rec.flags : [])
    .map((x) => String(x || '').trim())
    .filter(Boolean);
}

function reviewRowTitle(rec) {
  const flags = recordReviewFlags(rec);
  if (!flags.length) return '';
  return ' title="' + escapeHtml(flags.join('\n')) + '"';
}

function reviewRowLine(rec) {
  const flags = recordReviewFlags(rec);
  if (!flags.length) return '';
  return '<div class="row-review-line">' + escapeHtml(flags[0]) + '</div>';
}

function renderRecords() {
  pruneSelection();
  const rows = filteredRecords();
  const { col, dir } = state.sort;
  rows.sort((a, b) => {
    const va = sortValue(a, col);
    const vb = sortValue(b, col);
    if (typeof va === 'number' && typeof vb === 'number') return dir === 'asc' ? va - vb : vb - va;
    return dir === 'asc' ? String(va).localeCompare(String(vb), 'ar') : String(vb).localeCompare(String(va), 'ar');
  });

  renderStatCards();
  renderFilters();

  document.querySelectorAll('thead th.sortable').forEach((th) => {
    th.classList.remove('sorted-asc', 'sorted-desc');
    if (th.dataset.col === col) th.classList.add(dir === 'asc' ? 'sorted-asc' : 'sorted-desc');
  });

  el('chip-status').textContent = 'الحالة: ' + state.statusFilter;
  el('chip-type').textContent = 'الوضع: ' + state.typeFilter;
  const emptyBox = el('records-empty');
  emptyBox.hidden = rows.length > 0;
  emptyBox.textContent = state.records.length
    ? 'لا توجد سجلات مطابقة للفلتر'
    : 'لا توجد سجلات بعد. ابدأ من «إضافة».';
  el('records-table').hidden = rows.length === 0;

  const body = el('records-body');
  body.innerHTML = '';
  rows.forEach((rec) => {
    const status = statusOf(rec);
    const tr = document.createElement('tr');
    const key = rowKey(rec);
    const checked = state.selected.has(key);
    tr.classList.toggle('selected', checked);
    tr.innerHTML = `
      <td class="check-col"><input type="checkbox" class="row-check"${checked ? ' checked' : ''} aria-label="تحديد السجل" /></td>
      <td class="num serial">${serialOf(rec) ?? ''}</td>
      <td class="code">${escapeHtml(rec.code || '—')}</td>
      <td>${escapeHtml(animalType(rec))}</td>
      <td class="num">${quantityOf(rec)}</td>
      <td class="people">${escapeHtml(peopleOf(rec))}${reviewRowLine(rec)}</td>
      <td><span class="status ${statusClass(status)}"${reviewRowTitle(rec)}>${status}</span></td>
      <td>
        <div class="row-actions">
          <button class="icon-btn" data-act="edit" title="تعديل">✎</button>
          ${status === 'محذوف'
            ? '<button class="icon-btn" data-act="restore" title="استرجاع">↺</button>'
            : '<button class="icon-btn danger" data-act="delete" title="حذف">🗑</button>'}
        </div>
      </td>`;
    const box = tr.querySelector('.row-check');
    box.addEventListener('click', (e) => e.stopPropagation());
    box.addEventListener('change', () => {
      if (box.checked) state.selected.add(key);
      else state.selected.delete(key);
      tr.classList.toggle('selected', box.checked);
      updateSelectionUI(rows);
      renderStatCards();
    });
    tr.addEventListener('dblclick', () => startEdit(rec));
    tr.querySelector('[data-act="edit"]').addEventListener('click', (e) => { e.stopPropagation(); startEdit(rec); });
    const delBtn = tr.querySelector('[data-act="delete"]');
    if (delBtn) delBtn.addEventListener('click', async (e) => {
      e.stopPropagation();
      if (!(await appConfirm('تحويل السجل ' + (rec.code || '') + ' إلى محذوف؟'))) return;
      if (demo) {
        rec.deleted = true;
      } else {
        state.records = await tauri.invoke('delete_record', { code: rec.code });
      }
      renderRecords();
      toast('تم تحويل السجل إلى محذوف. تلاقيه في فلتر «محذوف».');
    });
    const resBtn = tr.querySelector('[data-act="restore"]');
    if (resBtn) resBtn.addEventListener('click', async (e) => {
      e.stopPropagation();
      if (!(await appConfirm('استرجاع السجل ' + (rec.code || '') + ' من المحذوف؟'))) return;
      approveUndoPush({
        kind: 'restore', label: 'استرجاع ' + (rec.code || ''),
        items: [{ code: rec.code || '', prevStatus: statusOf(rec), prevDeleted: true }],
      });
      if (demo) {
        const target = state.records.find((r) => (r.code || '') === (rec.code || ''));
        if (target) {
          delete target.deleted;
          if (!target.status) target.status = 'معتمد';
        }
      } else {
        state.records = await tauri.invoke('restore_record', { code: rec.code });
      }
      renderRecords();
      toast('تم استرجاع السجل ' + (rec.code || '') + '.');
    });
    body.appendChild(tr);
  });
  updateSelectionUI(rows);
}

function escapeHtml(text) {
  return String(text).replace(/[&<>"']/g, (ch) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  }[ch]));
}


// ---------- قائمة الاقتراحات المخصّصة (بحد 10 صفوف) ----------
// بديل datalist: نفس القيم، بس الارتفاع متحكم فيه — 10 صفوف وبعدها سكرول.
const COMBO_MAX_ROWS = 10;
const COMBO_ROW_H = 34;
const combo = { el: null, input: null, items: [], active: -1, suppress: false };

function comboValues(input) {
  const id = input.getAttribute('data-list');
  const dl = id ? document.getElementById(id) : null;
  if (!dl) return [];
  // القيم الفاضية مش اقتراح — بتتشال من القائمة بس الخانة بتفضل كتابة حرة
  return [...dl.options].map((o) => o.value).filter((v) => String(v).trim() !== '');
}

function comboPop() {
  if (combo.el) return combo.el;
  const pop = document.createElement('div');
  pop.className = 'combo-pop';
  pop.hidden = true;
  pop.setAttribute('role', 'listbox');
  document.body.appendChild(pop);
  combo.el = pop;
  return pop;
}

function comboClose() {
  if (combo.el) {
    combo.el.hidden = true;
    combo.el.innerHTML = '';
  }
  combo.input = null;
  combo.items = [];
  combo.active = -1;
}

function comboHighlight() {
  const pop = comboPop();
  [...pop.children].forEach((n, i) => n.classList.toggle('on', i === combo.active));
  const on = pop.children[combo.active];
  if (on) on.scrollIntoView({ block: 'nearest' });
}

function comboOpen(input, filter) {
  const all = comboValues(input);
  const q = String(filter || '').trim().toLowerCase();
  const items = q ? all.filter((v) => v.toLowerCase().includes(q)) : all;
  if (!items.length) {
    comboClose();
    return;
  }
  const same = combo.input === input;
  combo.input = input;
  combo.items = items;
  if (!same || combo.active < 0 || combo.active >= items.length) combo.active = 0;
  const pop = comboPop();
  pop.innerHTML = items
    .map((v, i) => `<div class="it${i === combo.active ? ' on' : ''}" role="option">${escapeHtml(v)}</div>`)
    .join('');
  pop.hidden = false;
  const r = input.getBoundingClientRect();
  pop.style.minWidth = Math.round(r.width) + 'px';
  pop.style.maxWidth = Math.min(460, window.innerWidth - 16) + 'px';
  const pr = pop.getBoundingClientRect();
  let left = Math.round(r.right - pr.width);
  if (left < 8) left = 8;
  let top = Math.round(r.bottom + 2);
  if (top + pr.height > window.innerHeight - 8) {
    const above = Math.round(r.top - 2 - pr.height);
    top = above > 8 ? above : Math.max(8, window.innerHeight - 8 - pr.height);
  }
  pop.style.left = left + 'px';
  pop.style.top = top + 'px';
  comboHighlight();
}

function comboPick(i) {
  const input = combo.input;
  const v = combo.items[i];
  if (!input || v == null) return;
  combo.suppress = true;
  input.value = v;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  combo.suppress = false;
  comboClose();
  input.focus();
}

function comboInputOf(target) {
  return target && target.closest ? target.closest('input[data-list]') : null;
}

document.addEventListener('focusin', (e) => {
  const input = comboInputOf(e.target);
  if (input) comboOpen(input, '');
});

document.addEventListener('input', (e) => {
  const input = comboInputOf(e.target);
  if (input && !combo.suppress) comboOpen(input, input.value);
}, true);

document.addEventListener('keydown', (e) => {
  const popOpen = combo.el && !combo.el.hidden;
  const input = comboInputOf(e.target);
  if (!input) {
    if (popOpen && e.key === 'Escape') {
      e.preventDefault();
      e.stopImmediatePropagation();
      comboClose();
    }
    return;
  }
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault();
    e.stopImmediatePropagation();
    if (!popOpen || combo.input !== input) {
      comboOpen(input, '');
      return;
    }
    const n = combo.items.length;
    combo.active = e.key === 'ArrowDown' ? (combo.active + 1) % n : (combo.active - 1 + n) % n;
    comboHighlight();
  } else if (e.key === 'Enter') {
    if (popOpen && combo.input === input && combo.active >= 0) {
      e.preventDefault();
      e.stopImmediatePropagation();
      comboPick(combo.active);
    }
  } else if (e.key === 'Escape') {
    if (popOpen) {
      e.preventDefault();
      e.stopImmediatePropagation();
      comboClose();
    }
  } else if (e.key === 'Tab') {
    comboClose();
  }
}, true);

document.addEventListener('mousedown', (e) => {
  const pop = combo.el;
  if (!pop || pop.hidden) return;
  // أي ضغطة جوه القائمة نفسها (سكرول بار أو حشو) مش سبب للقفل —
  // كده سحب السكرول بار بالماوس مش بيقفل القائمة
  if (e.target === pop || pop.contains(e.target)) {
    const it = e.target.closest ? e.target.closest('.combo-pop .it') : null;
    if (!it) return;
    e.preventDefault();
    comboPick([...pop.children].indexOf(it));
    return;
  }
  if (!comboInputOf(e.target)) comboClose();
}, true);

document.addEventListener('mouseover', (e) => {
  const pop = combo.el;
  if (!pop || pop.hidden) return;
  const it = e.target.closest ? e.target.closest('.combo-pop .it') : null;
  if (!it) return;
  const i = [...pop.children].indexOf(it);
  if (i >= 0 && i !== combo.active) {
    combo.active = i;
    comboHighlight();
  }
});

document.addEventListener('scroll', (e) => {
  if (!combo.el || combo.el.hidden) return;
  // السكرول جوه القائمة نفسها مش سبب للقفل
  if (e.target === combo.el || (e.target && combo.el.contains(e.target))) return;
  comboClose();
}, true);
window.addEventListener('resize', () => { if (combo.el && !combo.el.hidden) comboClose(); });

// ---------- النموذج ----------
// التمييز بيتبع النوع: الدكتور -> الدكتورة (نفس جدول الكور)
const T2_FEM_OF = {
  'الدكتور': 'الدكتورة', 'الأستاذ': 'الأستاذة', 'المهندس': 'المهندسة',
  'الحاج': 'الحاجة', 'المستشار': 'المستشارة', 'الطفل': 'الطفلة',
};
const T2_MALE_OF = Object.fromEntries(Object.entries(T2_FEM_OF).map(([m, f]) => [f, m]));

function titleFollowsGender(input, gender) {
  if (!input) return;
  const v = String(input.value || '').trim();
  if (!v) return;
  const next = gender === 'أنثى' ? (T2_FEM_OF[v] || v)
    : (gender === 'ذكر' ? (T2_MALE_OF[v] || v) : v);
  if (next !== input.value) input.value = next;
}

function donorRow(donor = {}, opts = {}) {
  const row = document.createElement('div');
  row.className = 'donor-row';
  // صف مرافق: نفس حقول المتبرع، بس مش متبرع — بيمثّل «companion» بتاع صاحبه
  const companionFor = (opts && opts.companionFor !== undefined) ? opts.companionFor : null;
  if (companionFor !== null) row.dataset.companionFor = String(companionFor);
  // النوع في السجل بيتخزن «ذكر»/«أنثى» (زي المحلل والموقع)، وبنقرا كمان m/f القديمة
  const gRaw = String(donor.gender || '').trim();
  const gUse = gRaw || String(donor.hint || '').trim();
  const female = gUse === 'أنثى' || gUse === 'f';
  const male = gUse === 'ذكر' || gUse === 'm';
  // نوع الاسم اللي جاي من التحليل بيتحفظ مع الصف. اللقب بقى مصدره واحد
  // (خانة السجل) فمفيش نسخة جوه المتبرع.
  row._orig = donor;
  row.dataset.hint = String(donor.hint || '').trim();
  row.dataset.genderRaw = female ? 'أنثى' : (male ? 'ذكر' : '');
  row.innerHTML = `
    <label class="field tiny sook-field"><span>الصك</span><input data-f="sook" readonly value="${escapeHtml(donor.sook || '0')}" /></label>
    <label class="field"><span>التمييز</span><input data-f="profession" data-list="titles2" value="${escapeHtml(donor.profession || '')}" /></label>
    <label class="field"><span>الاسم</span><input data-f="name" value="${escapeHtml(donor.name || '')}" /></label>
    <div class="field tiny">
      <span>النوع</span>
      <div class="gender-toggle" role="group" aria-label="النوع">
        <button type="button" data-g="ذكر"${male ? ' class="on"' : ''}>ذكر</button>
        <button type="button" data-g="أنثى"${female ? ' class="on"' : ''}>أنثى</button>
      </div>
      <input type="hidden" data-f="gender" value="${escapeHtml(row.dataset.genderRaw)}">
    </div>
    <button type="button" class="icon-btn danger" title="حذف المتبرع">✕</button>`;
  // المرافق زي ما هو في الكارت بالظبط (نفس قرار الكور companion_inline):
  // على نفس سطر الاسم لو كان معاه في الرسالة، وفي سطر لوحده تحته لو كان لوحده.
  // نص المرافق المتحسب في الكور (بيتبع جنس صاحبه) — مش النص الخام
  const compText = companionFor === null
    ? String(donor.companion_text || donor.companion || '').trim()
    : '';
  if (compText) {
    if (donor.companion_inline === true) {
      // نفس سطر الكارت: «إبراهيم شعبان جلال وزوجته» في خانة الاسم
      row.dataset.companionInline = '1';
      const nameEl = row.querySelector('[data-f="name"]');
      if (nameEl) nameEl.value = ((nameEl.value || '').trim() + ' ' + compText).trim();
    }
    // المرافق اللي جاي في سطر لوحده بقى له صف متبرع مستقل (شوف renderDonors)
  }
  row.querySelector('.icon-btn.danger').addEventListener('click', () => {
    // صف مرافق: بيتشال لوحده، وبيتفرّغ المرافق من صاحبه
    if (companionFor !== null) {
      const owner = [...el('donors-list').children][companionFor];
      if (owner) {
        owner.dataset.companionInline = '';
        if (owner._orig) owner._orig.companion = '';
      }
      row.remove();
      sookChanged();
      return;
    }
    const realRows = [...el('donors-list').children].filter((r) => r.dataset.companionFor === undefined);
    if (realRows.length === 1) {
      toast('يلزم متبرع واحد على الأقل.', true);
      return;
    }
    row.remove();
    sookChanged();
  });
  // النوع: توجل صغير (ذكر/أنثى) بيكتب في نفس حقل البيانات data-f="gender"
  const genderSel = row.querySelector('[data-f="gender"]');
  const genderBtns = [...row.querySelectorAll('.gender-toggle button')];
  genderBtns.forEach((b) => {
    b.addEventListener('click', () => {
      // صف مرافق: النوع هنا نوع المرافق نفسه، بيتخزن في companion_gender
      if (companionFor !== null) {
        const owner = [...el('donors-list').children].filter((r) => r.dataset.companionFor === undefined)[companionFor];
        genderSel.value = b.dataset.g;
        genderBtns.forEach((x) => x.classList.toggle('on', x === b));
        if (owner && owner._orig) {
          owner._orig.companion_gender = b.dataset.g;
          const rec = state.editing;
          if (!demo && rec && tauri) {
            tauri
              .invoke('refresh_record_lines', { record: rec })
              .then((fresh) => {
                if (fresh && Array.isArray(fresh.donors)) {
                  state.editing = fresh;
                  renderDonors(fresh.donors);
                }
              })
              .catch(() => {});
          }
        }
        return;
      }
      genderSel.value = b.dataset.g;
      // اختيار صريح من المستخدم: بيلغي نوع الاسم اللي التحليل استنتجه
      row.dataset.genderTouched = '1';
      titleFollowsGender(row.querySelector('[data-f="profession"]'), b.dataset.g);
      // لاحقة الترحم بعد الاسم بتتبع النوع المختار هنا كمان
      const nameEl = row.querySelector('[data-f="name"]');
      if (nameEl) {
        const tmp = { name: nameEl.value, gender: b.dataset.g, hint: b.dataset.g };
        refreshRahmaSuffix(tmp);
        if (tmp.name !== nameEl.value) nameEl.value = tmp.name;
      }
      genderBtns.forEach((x) => x.classList.toggle('on', x === b));
      genderSel.dispatchEvent(new Event('change', { bubbles: true }));
    });
  });
  // التمييز يتبع النوع لما السجل يتفتح
  titleFollowsGender(row.querySelector('[data-f="profession"]'), gUse === 'أنثى' ? 'أنثى' : (male ? 'ذكر' : ''));
  const sookEl = row.querySelector('[data-f="sook"]');
  let sookTimer = null; let sookLong = false;
  // قيمة الصك: مينفعش تتحدد بالماوس ولا بـCtrl+A، ومينفعش يفتح عليها كليك يمين.
  // الحقل نفسه شغال زي ما هو: الضغط بيلفّ الرقم في وضع أضاحي، ومقفول في وضع ذبائح.
  const sookNoSelect = (e) => e.preventDefault();
  sookEl.addEventListener('contextmenu', sookNoSelect);
  sookEl.addEventListener('selectstart', sookNoSelect);
  sookEl.addEventListener('dragstart', sookNoSelect);
  sookEl.addEventListener('select', () => {
    try { sookEl.setSelectionRange(0, 0); } catch (err) { /* مش مؤثر */ }
  });
  // في وضع الذبائح الصك مقفول: القيمة تفضل 0 ومينفعش تتعدل
  sookEl.addEventListener('pointerdown', () => {
    if (sookLocked()) return;
    sookLong = false;
    sookTimer = setTimeout(() => { sookLong = true; sookEl.value = '0'; sookChanged(); }, 600);
  });
  const sookCancel = () => { clearTimeout(sookTimer); };
  sookEl.addEventListener('pointerup', sookCancel);
  sookEl.addEventListener('pointerleave', sookCancel);
  sookEl.addEventListener('click', () => {
    if (sookLocked()) return;
    if (sookLong) { sookLong = false; return; }
    const max = Math.max(0, Math.min(MAX_SOOK, MAX_SOOK - sookTotal(row)));
    const v = (parseInt(sookEl.value, 10) || 0) + 1;
    sookEl.value = String(v > max ? 0 : v);
    sookChanged();
  });
  row.addEventListener('input', sookChanged);
  return row;
}

function renderDonors(donors) {
  const list = el('donors-list');
  list.innerHTML = '';
  const rows = Array.isArray(donors) && donors.length ? donors : [{}];
  rows.forEach((d, i) => {
    list.appendChild(donorRow(d));
    // المرافق اللي جاي في سطر لوحده في الرسالة: صف متبرع مستقل بنفس الحقول
    const comp = String((d && (d.companion_text || d.companion)) || '').trim();
    if (comp && d.companion_inline !== true) {
      // نوع صف المرافق: النوع اللي المستخدم حدده، وإلا نوع صاحبه
      const compGender = String((d && (d.companion_gender || d.gender)) || '').trim();
      list.appendChild(donorRow({ name: comp, gender: compGender }, { companionFor: i }));
    }
  });
  applySookLock();
}

function renderSelects() {
  const options = state.options || DEMO_OPTIONS;
  const animalSelect = el('animal-select');
  const purposeSelect = el('purpose-select');
  const animals = Array.isArray(options.animals) ? options.animals : [];
  animalSelect.innerHTML = animals.map((a) => `<option>${escapeHtml(a)}</option>`).join('');
  purposeSelect.innerHTML = modePurposes(purposeSelect.value).map((p) => `<option>${escapeHtml(p)}</option>`).join('');
  const fill = (id, values) => {
    const list = Array.isArray(values) ? values : [];
    el(id).innerHTML = list.map((v) => `<option value="${escapeHtml(v)}">`).join('');
  };
  fill('categories', modeCategories());
  fill('coops', options.coops);
  fill('titles', options.titles);
  fill('titles2', options.title2);
  fill('intentions', options.intentions);
}


// ---------- وضع ذبائح/أضاحي (زي add_tab.dart) ----------
const MODE_ADAHI = 'adahi';
const MODE_DHABAIH = 'dhabaih';
const ADAHI_DEFAULT_CATEGORY = 'اضاحى أمه واحده';
const DHABAIH_DEFAULT_CATEGORY = 'ذبائح امه واحده';
const adahiSession = { category: '', coop: '', animal: '' };
state.mode = MODE_DHABAIH;

function modeCategories() {
  const o = state.options || DEMO_OPTIONS;
  if (state.mode === MODE_ADAHI) return o.adahi_categories || o.categories || [];
  return o.category_options || o.categories || [];
}

function modePurposes(current) {
  const o = state.options || DEMO_OPTIONS;
  if (state.mode === MODE_ADAHI) return ['أضحية'];
  const base = (o.purposes || []).filter((p) => p !== 'أضحية');
  if (current === 'أضحية') base.splice(Math.max(0, base.length - 1), 0, 'أضحية');
  return base;
}

// الصك بيتقفل في وضع الذبائح: القيمة 0 ومينفعش تتعدل، وفي أضاحي شغال عادي
function sookLocked() {
  return state.mode !== MODE_ADAHI;
}

function applySookLock() {
  const locked = sookLocked();
  [...el('donors-list').children].forEach((row) => {
    const input = row.querySelector('[data-f="sook"]');
    if (!input) return;
    if (locked) input.value = '0';
    const field = input.closest('.sook-field');
    if (field) field.classList.toggle('locked', locked);
    input.disabled = locked;
    input.setAttribute('aria-disabled', locked ? 'true' : 'false');
  });
  sookChanged();
}

// النية بتتقفل في وضع أضاحي: disabled فعلاً (مفيش تركيز ولا كتابة)، والمحفوظ فاضي من formRecord
function applyIntentionLock() {
  const input = el('record-form').intention;
  if (!input) return;
  const locked = state.mode === MODE_ADAHI;
  if (locked) input.value = '';
  input.disabled = locked;
  const field = input.closest('.field');
  if (field) field.classList.toggle('locked', locked);
  if (locked && typeof comboClose === 'function') comboClose();
}

function sookTotal(exceptRow) {
  let t = 0;
  [...el('donors-list').children].forEach((row) => {
    if (row === exceptRow) return;
    t += parseInt(row.querySelector('[data-f="sook"]').value, 10) || 0;
  });
  return t;
}

function sookChanged() {
  const t = sookTotal();
  const node = el('sook-total');
  node.textContent = 'الصكوك: ' + t + ' من ' + MAX_SOOK;
  node.classList.toggle('over', t > MAX_SOOK);
  renderPreview();
}

function applyModeUi(currentPurpose) {
  el('view-add').classList.toggle('mode-adahi', state.mode === MODE_ADAHI);
  document.querySelectorAll('#mode-toggle button').forEach((b) => {
    b.classList.toggle('on', b.dataset.mode === state.mode);
  });
  const form = el('record-form');
  const dl = el('categories');
  dl.innerHTML = modeCategories().map((v) => `<option value="${escapeHtml(v)}">`).join('');
  const ps = modePurposes(currentPurpose);
  form.purpose.innerHTML = ps.map((p) => `<option>${escapeHtml(p)}</option>`).join('');
  applySookLock();
  applyIntentionLock();
  sookChanged();
}

function applyModeDefaults() {
  const form = el('record-form');
  const cats = modeCategories();
  applyModeUi('');
  if (state.mode === MODE_ADAHI) {
    form.category.value = adahiSession.category && cats.includes(adahiSession.category)
      ? adahiSession.category
      : (cats.includes(ADAHI_DEFAULT_CATEGORY) ? ADAHI_DEFAULT_CATEGORY : (cats[0] || ''));
    form.coop.value = adahiSession.coop;
    if (adahiSession.animal) form.animal.value = adahiSession.animal;
    form.purpose.value = 'أضحية';
  } else {
    form.category.value = cats.includes(DHABAIH_DEFAULT_CATEGORY) ? DHABAIH_DEFAULT_CATEGORY : (cats[0] || '');
    form.coop.value = '';
    form.animal.value = (state.options?.animals?.[0]) || 'خروف';
    form.purpose.value = 'صدقة';
  }
}

function setMode(mode) {
  if (state.mode === mode) return;
  state.mode = mode;
  // في وضع أضاحي النية مش بتتسجل — بنفضّي الخانة عشان اللي على الشاشة = اللي هيتسجل
  if (mode === MODE_ADAHI) el('record-form').intention.value = '';
  if (state.editing) applyModeUi(el('record-form').purpose.value);
  else applyModeDefaults();
  // تغيير الوضع بيغيّر قوائم النوع/الغرض، فصفوف الأنواع الزيادة بتبدأ من جديد
  state.addRows = [];
  renderAddRows();
  syncAddTypeUi();
  renderPreview();
}

function trackAdahiSession() {
  if (state.mode !== MODE_ADAHI || state.editing) return;
  const f = el('record-form');
  adahiSession.category = f.category.value.trim();
  adahiSession.coop = f.coop.value.trim();
  adahiSession.animal = f.animal.value;
}

function formRecord() {
  const form = el('record-form');
  // صفوف المرافق: مش متبرعين، ونصّها بيرجع لخانة companion بتاعة صاحبها
  const rows = [...el('donors-list').children];
  const companionText = {};
  rows.forEach((row) => {
    if (row.dataset.companionFor === undefined) return;
    const nameEl = row.querySelector('[data-f="name"]');
    companionText[row.dataset.companionFor] = (nameEl ? nameEl.value.trim() : '');
  });
  const donorRows = rows.filter((row) => row.dataset.companionFor === undefined);
  const donors = donorRows.map((row, rowIndex) => {
    const picked = row.querySelector('[data-f="gender"]').value;
    const donor = Object.assign({}, row._orig || {}, {
      sook: state.mode === MODE_ADAHI ? (row.querySelector('[data-f="sook"]').value.trim() === '0' ? '' : row.querySelector('[data-f="sook"]').value.trim()) : '',
      profession: row.querySelector('[data-f="profession"]').value.trim(),
      name: row.querySelector('[data-f="name"]').value.trim(),
      // النوع: لو المستخدم اختار بنفسه ناخد اختياره؛ ولو ماختارش (سجل جاي من
      // التحليل) بيفضل زي ما هو فاضي — مفيش قلب لـ«ذكر» عند الحفظ
      gender: row.dataset.genderTouched === '1' ? picked : (row.dataset.genderRaw || ''),
    });
    // المرافق بيفضل مع المتبرع بعد التعديل والحفظ. لو كان معروض مع الاسم
    // (نفس سطر الكارت) بنشيله من الاسم تاني عشان ما يتخزنش مرتين.
    if (companionText[rowIndex] !== undefined) {
      donor.companion = companionText[rowIndex];
    } else if (row._orig && String(row._orig.companion || '').trim()) {
      const comp = String(row._orig.companion || '').trim();
      donor.companion = comp;
      if (row._orig.companion_inline === true) {
        donor.companion_inline = true;
        if (row.dataset.companionInline === '1' && donor.name.endsWith(comp)) {
          donor.name = donor.name.slice(0, donor.name.length - comp.length).trim();
        }
      }
    }
    // اللقب مصدره واحد (خانة السجل) — مفيش نسخة جوه المتبرع تتحفظ
    delete donor.title1;
    delete donor.title2;
    if (row.dataset.hint && row.dataset.genderTouched !== '1') donor.hint = row.dataset.hint;
    return donor;
  });
  const rec = Object.assign({}, state.editing || {}, {
    category: form.category.value.trim(),
    coop: form.coop.value.trim(),
    quantity: form.quantity.value.trim() || '1',
    animal: form.animal.value,
    purpose: form.purpose.value,
    // في وضع أضاحي النية بتتسجل فاضية (زي الصك في وضع الذبائح)
    intention: state.mode === MODE_ADAHI ? '' : form.intention.value.trim(),
    title: form.title1.value.trim(),
    donors,
    body_text: form.body_text.value.trim(),
    timestamp: state.editing ? state.editing.timestamp : new Date().toISOString().slice(0, 19),
  });
  if (state.editing && state.editing.code) rec.code = state.editing.code;
  // الشكل الموحّد: مفيش نسخة تانية للقب، والملاحظات نص واحد بس
  delete rec.title1;
  delete rec.notes;
  return rec;
}

function renderPreview() {
  const box = el('card-preview');
  if (!box) return; // لوحة المعاينة اتشالت من واجهة «إضافة»
  const rec = formRecord();
  const lines = cardLines(rec);
  const head = `
    <div class="paper-head">
      <span>${rec.code ? escapeHtml(rec.code) : 'بطاقة جديدة'}</span>
      <span class="paper-date">${dateLabel(rec.timestamp)}</span>
    </div>`;
  const body = lines.length
    ? lines.map((line) => `<div class="paper-line ${line.cls}">${escapeHtml(line.text)}</div>`).join('')
    : '<div class="paper-empty">اكتب بيانات الذبيحة في النموذج، وستتحدث المعاينة هنا.</div>';
  box.innerHTML = head + '<div class="paper-body">' + body + '</div>';
}

// اختيار قيمة في <select>؛ لو مش موجودة في القايمة بنضيفها عشان ما تضيعش
function setSelectValue(sel, value) {
  const v = String(value || '');
  if (!sel) return;
  if (v && ![...sel.options].some((o) => o.value === v || o.textContent === v)) {
    const opt = document.createElement('option');
    opt.textContent = v;
    sel.appendChild(opt);
  }
  sel.value = v;
}

// ---------- التنقّل بين السجلات في تبويب إضافة ----------
// أول سجل موجود (مش محذوف) في اتجاه معيّن — عشان المحذوف يتخطّاه التنقّل،
// والزرار يتقفل لو مفيش سجل ظاهر بعده.
function serialStepFrom(cur, delta) {
  const total = (state.records || []).length;
  let n = (cur || 0) + delta;
  while (n >= 1 && n <= total) {
    if (statusOf(state.records[n - 1]) !== 'محذوف') return n;
    n += delta;
  }
  return null;
}

// أول وآخر سجل ظاهر (مش محذوف) — للنموذج الفاضي.
function firstVisibleSerial() {
  const total = (state.records || []).length;
  for (let n = 1; n <= total; n += 1) {
    if (statusOf(state.records[n - 1]) !== 'محذوف') return n;
  }
  return null;
}

function lastVisibleSerial() {
  const total = (state.records || []).length;
  for (let n = total; n >= 1; n -= 1) {
    if (statusOf(state.records[n - 1]) !== 'محذوف') return n;
  }
  return null;
}

// وجهة زرار التنقل: من سجل مفتوح بخطوة عادية، ومن نموذج فاضي من الطرف
// («السابق» آخر سجل، «التالي» أول سجل) عشان الشريط يبقى شغال من أول ما
// يفتح تبويب الإضافة، مش بس بعد «تعديل».
function navTarget(delta) {
  const cur = state.navSerial || null;
  if (cur) return serialStepFrom(cur, delta);
  return delta < 0 ? lastVisibleSerial() : firstVisibleSerial();
}

function renderNav(force) {
  const box = el('add-nav');
  if (!box) return;
  const total = (state.records || []).length;
  const cur = state.navSerial || null;
  const num = el('nav-num');
  if (force || document.activeElement !== num) num.value = cur ? String(cur) : '';
  num.max = String(Math.max(total, 1));
  // الزرار بيتقفل بس عند الطرف الحقيقي: أول سجل أو آخره (أو مفيش سجلات خالص).
  el('btn-prev').disabled = navTarget(-1) === null;
  el('btn-next').disabled = navTarget(1) === null;
}

function goToSerial(n) {
  const total = (state.records || []).length;
  if (!Number.isFinite(n) || n < 1 || n > total) {
    renderNav(true);
    return toast('مفيش سجل برقم ' + (Number.isFinite(n) ? n : '') + '.', true);
  }
  const rec = state.records[n - 1];
  if (statusOf(rec) === 'محذوف') {
    renderNav(true);
    return toast('السجل رقم ' + n + ' محذوف.', true);
  }
  startEdit(rec);
}

// السابق/التالي بيتخطّوا المحذوف وبالسلامة على أول وآخر سجل
function navStep(delta) {
  const target = navTarget(delta);
  if (target === null) return renderNav(true);
  startEdit(state.records[target - 1]);
}

function setSaveButton(label, isUpdate) {
  const btn = el('btn-save');
  const lbl = btn.querySelector('.lbl');
  if (lbl) lbl.textContent = label;
  btn.classList.toggle('is-update', !!isUpdate);
}

function startEdit(rec) {
  state.editing = rec;
  // سجل محفوظ = نوع واحد دايمًا؛ صفوف الأنواع الزيادة بتتفضّى عند فتحه للتعديل
  state.addRows = [];
  renderAddRows();
  setSaveButton('تحديث', true);
  syncAddTypeUi();
  state.navSerial = serialOf(rec);
  renderNav();
  state.mode = String(rec.purpose || '').trim() === 'أضحية' ? MODE_ADAHI : MODE_DHABAIH;
  const form = el('record-form');
  applyModeUi(rec.purpose || '');
  // قارئ متسامح: نفس مفاتيح البرنامج الأول، وبعدها مفاتيح السجلات القديمة/المستوردة
  const pick = (obj, keys) => {
    for (const k of keys) {
      const v = obj ? obj[k] : undefined;
      if (v === undefined || v === null) continue;
      const text = Array.isArray(v) ? v.filter(Boolean).join('\n') : String(v);
      if (text.trim()) return text;
    }
    return '';
  };
  const first = (rec.donors || [])[0] || {};
  form.category.value = pick(rec, ['category', 'agent', 'org', 'entity']);
  form.coop.value = pick(rec, ['coop', 'cooperation']);
  form.quantity.value = pick(rec, ['quantity', 'count', 'qty']) || '1';
  const animal = pick(rec, ['animal', 'type', 'kind']);
  const purpose = pick(rec, ['purpose', 'intent_type']);
  setSelectValue(form.animal, animal || (state.options?.animals?.[0] ?? 'خروف'));
  setSelectValue(form.purpose, purpose || (state.options?.purposes?.[0] ?? 'صدقة'));
  form.intention.value = pick(rec, ['intention']);
  applyIntentionLock();
  form.title1.value = pick(rec, ['title', 'title1']);
  form.body_text.value = pick(rec, ['body_text', 'notes', 'note', 'text']);
  renderDonors(rec.donors);
  sookChanged();
  const addTitle = el('add-title');
  if (addTitle) addTitle.textContent = 'تعديل السجل ' + (rec.code || '');
  setView('add');
  renderPreview();
}

function clearForm() {
  state.editing = null;
  setSaveButton('حفظ', false);
  state.navSerial = null;
  renderNav();
  el('record-form').reset();
  showAddMissing([]);
  state.addRows = [];
  renderAddRows();
  syncAddTypeUi();
  const addTitle = el('add-title');
  if (addTitle) addTitle.textContent = 'إضافة ذبيحة';
  renderDonors([]);
  applyModeDefaults();
  renderPreview();
}

// تبويب «إضافة»: نفس قايمة الاعتماد بالظبط (recordMissingFields)، بس بأسماء حقول الفورم
const ADD_FIELD_LABELS = { 'التصنيف': 'الوكيل' };
function addMissingFields(rec) {
  return recordMissingFields(rec).map((f) => ADD_FIELD_LABELS[f] || f);
}

// سطر واحد واضح بكل الناقص — مش زرار مقفول ومش رسالة بتطير
function showAddMissing(list, label) {
  const box = el('add-missing');
  if (!box) return;
  const items = (list || []).filter(Boolean);
  box.textContent = items.length ? 'ينقص ' + (label || 'للحفظ') + ': ' + items.join('، ') : '';
  box.hidden = items.length === 0;
}

// ---------- تعدد الأنواع في تبويب «إضافة» ----------
// كل صف زيادة = نوع تاني بنفس المتبرعين والنية والملاحظات. السجل متعدد الأنواع
// بيتطبع من الشاشة دي وخلاص: مابيتحفظش، فمابيوصلش تبويب «السجل» ولا مسار الرفع.
function addRowsList() {
  if (!Array.isArray(state.addRows)) state.addRows = [];
  return state.addRows;
}

function animalOptionsHtml(selected) {
  const animals = (state.options && state.options.animals) || (DEMO_OPTIONS && DEMO_OPTIONS.animals) || [];
  return animals.map((a) => '<option' + (a === selected ? ' selected' : '') + '>' + escapeHtml(a) + '</option>').join('');
}

function purposeOptionsHtml(selected) {
  const list = modePurposes(el('purpose-select').value || selected);
  return list.map((p) => '<option' + (p === selected ? ' selected' : '') + '>' + escapeHtml(p) + '</option>').join('');
}

function renderAddRows() {
  const box = el('animal-rows');
  if (!box) return;
  box.innerHTML = '';
  addRowsList().forEach((row, i) => {
    const div = document.createElement('div');
    div.className = 'field-row type-row';
    div.dataset.row = String(i);
    div.innerHTML =
      '<label class="field small"><span>العدد</span><input type="number" min="1" max="999" step="1" inputmode="numeric" data-f="quantity" value="' + escapeHtml(row.quantity || '1') + '" /></label>' +
      '<label class="field"><span>النوع</span><select data-f="animal">' + animalOptionsHtml(row.animal) + '</select></label>' +
      // الغرض في السطور الإضافية ظاهر ومقفول، وبياخد غرض السطر الأول
      '<label class="field"><span>الغرض</span><select data-f="purpose" disabled>' + purposeOptionsHtml(el('purpose-select').value) + '</select></label>' +
      '<button type="button" class="icon-btn danger type-del" data-del="' + i + '" title="حذف النوع">✕</button>';
    box.appendChild(div);
    const read = () => {
      row.animal = div.querySelector('[data-f="animal"]').value;
      row.quantity = div.querySelector('[data-f="quantity"]').value.trim() || '1';
      row.purpose = el('purpose-select').value || div.querySelector('[data-f="purpose"]').value;
    };
    div.querySelectorAll('[data-f]').forEach((inp) => {
      inp.addEventListener('input', () => { read(); renderPreview(); });
      inp.addEventListener('change', () => { read(); renderPreview(); });
    });
  });
}

// الغرض في السطور الإضافية تابع لغرض السطر الأول (مقفول ومش بيتكتب فيه)
function syncExtraPurposes() {
  const base = el('purpose-select') ? el('purpose-select').value : '';
  if (!base) return;
  const list = addRowsList();
  document.querySelectorAll('#animal-rows .type-row').forEach((div) => {
    const sel = div.querySelector('[data-f="purpose"]');
    if (sel && sel.value !== base) sel.value = base;
    const i = parseInt(div.dataset.row, 10);
    if (list[i]) list[i].purpose = base;
  });
}

function addAnimalType() {
  if (state.mode === MODE_ADAHI) return;
  const f = el('record-form');
  const list = addRowsList();
  const last = list.length ? list[list.length - 1] : null;
  list.push({
    animal: last ? last.animal : f.animal.value,
    quantity: last ? (last.quantity || '1') : (f.quantity.value.trim() || '1'),
    // الغرض دايماً غرض السطر الأول
    purpose: f.purpose.value,
  });
  renderAddRows();
  syncAddTypeUi();
  renderPreview();
}

function removeAnimalType(i) {
  addRowsList().splice(i, 1);
  renderAddRows();
  syncAddTypeUi();
  renderPreview();
}

// حذف السطر الأول: اللي بعده يبقى هو الأول (بعدده ونوعه) والغرض يفضل مفتوح فيه
function removeFirstType() {
  const list = addRowsList();
  if (!list.length) return;
  // القيم بتتقرا من الصف نفسه في الشاشة (مش من المخزّن) عشان مفيش قيمة قديمة
  const firstDiv = document.querySelector('#animal-rows .type-row');
  const f = el('record-form');
  if (firstDiv) {
    const q = firstDiv.querySelector('[data-f="quantity"]');
    const a = firstDiv.querySelector('[data-f="animal"]');
    if (q && q.value.trim()) f.quantity.value = q.value.trim();
    if (a && a.value) f.animal.value = a.value;
  }
  list.shift();
  renderAddRows();
  syncAddTypeUi();
  renderPreview();
}

function isMultiType() {
  return addRowsList().length > 0;
}

// سجل واحد فيه كل الأنواع — الكارت بيطلع ورقة واحدة بعنوان سطرين
// (الأعداد والأنواع / الغرض والنية) والمحرك هو اللي بيبني العنوان.
function addTypeRecord() {
  const base = formRecord();
  const types = [{
    quantity: base.quantity || '1',
    animal: base.animal,
    purpose: base.purpose,
  }].concat(addRowsList().map((row) => ({
    quantity: row.quantity || '1',
    animal: row.animal,
    purpose: row.purpose,
  })));
  const rec = JSON.parse(JSON.stringify(base));
  rec.types = types;
  return rec;
}

async function printAddTypes() {
  const rec = addTypeRecord();
  if (!rec) return;
  // الطباعة مقفولة لحد ما الحقول الأساسية تكتمل — نفس قائمة الحفظ بالظبط
  const miss = addMissingFields(rec);
  if (miss.length) {
    showAddMissing(miss, 'للطباعة');
    return;
  }
  showAddMissing([]);
  if (demo) {
    printCardBrowser(rec);
    return;
  }
  try {
    const path = await tauri.invoke('print_pdf', { records: [rec] });
    toast('تم تجهيز ملف الطباعة: ' + path);
  } catch (err) {
    toast('تعذر تجهيز ملف الطباعة: ' + err, true);
  }
}

// شيب الحالة + تحويل زر الحفظ لطباعة لما يبقى فيه أكتر من نوع
function syncAddTypeUi() {
  const multi = isMultiType();
  // تعدد الأنواع متاح في وضع «ذبائح» بس — في «أضاحي» زر الإضافة مقفول والشيب بيفضل ظاهر
  const adahi = state.mode === MODE_ADAHI;
  const badge = el('count-badge');
  if (badge) {
    // الشيب ظاهر دايماً في الوضعين — في الأضاحي بيبقى حالة واحدة
    badge.style.display = '';
    badge.classList.toggle('multi', multi);
    badge.classList.toggle('single', !multi);
    const txt = el('count-text');
    if (txt) txt.textContent = multi ? 'ذبائح متعددة' : 'ذبيحة موحدة';
  }
  const addBtn = el('btn-add-animal');
  if (addBtn) {
    addBtn.disabled = adahi;
    addBtn.title = adahi ? 'غير متاح في وضع الأضاحي' : '';
  }
  const del0 = el('type-del-0');
  if (del0) del0.hidden = !multi;
  const btn = el('btn-save');
  if (btn) {
    btn.classList.toggle('is-print', multi);
    const lbl = btn.querySelector('.lbl');
    if (lbl) lbl.textContent = multi ? 'طباعة' : (state.editing ? 'تحديث' : 'حفظ');
  }
}

function saveOrPrintAdd() {
  if (isMultiType()) return printAddTypes();
  return saveRecord();
}

async function saveRecord() {
  const rec = formRecord();
  const miss = addMissingFields(rec);
  if (miss.length) {
    showAddMissing(miss);
    return;
  }
  showAddMissing([]);
  const qty = quantityOf(rec);
  if (!(qty >= 1 && qty <= 999)) return toast('يجب أن يكون العدد رقمًا صحيحًا من 1 إلى 999.', true);
  const sookSum = rec.donors.reduce((a, d) => a + (/^[0-9]+$/.test(d.sook) ? parseInt(d.sook, 10) : 0), 0);
  if (sookSum > MAX_SOOK) return toast('مجموع أرقام الصكوك للمتبرعين يتجاوز الحد الأقصى (' + MAX_SOOK + ' صكوك). راجع وعدّل أرقام الصكوك.', true);

  const wasEdit = !!rec.code;
  if (rec.code) {
    const prevRec = (state.records || []).find((r) => r.code === rec.code);
    if (prevRec) {
      const snapshot = JSON.parse(JSON.stringify(prevRec));
      approveUndoPush({
        kind: 'record-edit', label: 'تعديل سجل ' + rec.code,
        undo: async () => {
          if (demo) {
            const i = state.records.findIndex((r) => r.code === snapshot.code);
            if (i >= 0) state.records[i] = snapshot;
          } else {
            state.records = await tauri.invoke('save_record', { record: snapshot });
          }
        },
      });
    }
  }
  if (demo) {
    if (rec.code) {
      const i = state.records.findIndex((r) => r.code === rec.code);
      if (i >= 0) state.records[i] = rec; else state.records.push(rec);
    } else {
      rec.code = String(1000 + state.records.length + 1);
      rec.status = 'معتمد';
      state.records.push(rec);
    }
  } else {
    state.records = await tauri.invoke('save_record', { record: rec });
  }
  // تراجع عن الإضافة: السجل الجديد بيتشال خالص
  if (!wasEdit && rec.code) {
    const code = rec.code;
    pushUndo({
      kind: 'record-add',
      label: 'إضافة سجل ' + code,
      undo: async () => {
        if (demo) {
          state.records = (state.records || []).filter((r) => r.code !== code);
        } else {
          state.records = await tauri.invoke('purge_record', { code });
        }
      },
    });
  }
  toast(rec.code ? 'تم تحديث السجل ' + rec.code + '.' : 'تم حفظ السجل الجديد.');
  // تعديل سجل موجود: بنفضل واقفين في تبويب «إضافة» والسجل مفتوح زي ما هو —
  // مفيش تنقّل لتبويب «السجل» ومفيش تفريغ للنموذج (قرار إسلام 2026-12-16).
  if (wasEdit) {
    state.editing = rec;
    renderNav();
    return;
  }
  clearForm();
  setView('records');
}

// ---------- الإعدادات ----------
function renderSetup() {
  refreshInfo();
  siteFillForm();
  fillOptionsJson(true);
  setSettingsTab(state.setTab);
}

// تابات أقسام الإعدادات: الحساب / مكان البيانات / القوائم / خيارات متقدمة
state.setTab = 'lists';
const SET_TABS = ['account', 'data', 'lists', 'opts'];

function setSettingsTab(key) {
  if (!SET_TABS.includes(key)) key = 'lists';
  state.setTab = key;
  document.querySelectorAll('#settings-tabs .pill').forEach((b) => {
    b.classList.toggle('active', b.dataset.setTab === key);
  });
  SET_TABS.forEach((k) => { el('set-' + k).hidden = k !== key; });
  if (key === 'opts') fillOptionsJson();
  if (key === 'lists') renderLists();
}

// نص JSON في «خيارات متقدمة»: بيتكتب من state.options، وبنسيبه لو المستخدم
// عدّل فيه ولسه ما حفظش (عشان ما يضيعش شغله لما يتنقل بين التابات).
let optsDirty = false;
function fillOptionsJson(force) {
  if (!force && optsDirty) return;
  el('options-json').value = JSON.stringify(state.options || DEMO_OPTIONS, null, 2);
  optsDirty = false;
}

// ---------- تاب القوائم ----------
// مفاتيح سطح المكتب نفسها اللي القوايم بتقرا منها (modeCategories / coops /
// intentions)، فالتعديل هنا بيظهر في شاشة الإضافة فورًا.
const KEY_DHABAIH = 'category_options';
const KEY_ADAHI = 'adahi_categories';
const KEY_COOPS = 'coops';
const KEY_INTENTIONS = 'intentions';
const LIST_KINDS = {
  agents: { add: '＋ إضافة وكيل', empty: 'مفيش وكلاء في القايمة دي.' },
  coops: { add: '＋ إضافة متعاون', empty: 'مفيش جهات تعاون.' },
  intentions: { add: '＋ إضافة نية', empty: 'مفيش نوايا.' },
};
state.listsKind = 'agents';

state.agentCodes = {};
let dlgAgent = null;
let dlgKind = 'dhabaih';
let dlgKind0 = 'dhabaih';
let dlgLogo = '';

function optionList(key) {
  const v = (state.options || {})[key];
  if (!Array.isArray(v)) return [];
  return v.map((x) => String(x)).filter((x) => x.trim() !== '');
}

function setOptionList(key, list) {
  state.options = state.options || {};
  state.options[key] = list;
}

// كل تعديل في القوائم بيتحفظ في نفس ملف الخيارات فورًا (زي الموبايل)،
// والقوايم في شاشة الإضافة بتتحدّث في نفس اللحظة.
async function persistOptions() {
  renderSelects();
  if (!demo) await tauri.invoke('save_options', { options: state.options });
}

function listsSnapshot() {
  const snap = JSON.stringify(state.options || {});
  pushUndo({
    label: 'تعديل في القوائم',
    undo: async () => {
      state.options = JSON.parse(snap);
      await persistOptions();
      await renderLists();
      fillOptionsJson(true);
    },
  });
}

function agentSettingsAll() {
  const all = (state.options || {}).agent_settings;
  if (!all || typeof all !== 'object' || Array.isArray(all)) return {};
  return all;
}

// الافتراضيات المدمجة من الكور: {الاسم: {code, phones, coop}}
function agentDefaultsAll() {
  return state.agentDefaults || {};
}

async function loadAgentDefaults() {
  if (demo || !tauri) {
    state.agentDefaults = {};
    return;
  }
  try {
    const list = await tauri.invoke('agent_defaults');
    const map = {};
    (Array.isArray(list) ? list : []).forEach((d) => {
      if (d && d.name) map[String(d.name)] = d;
    });
    state.agentDefaults = map;
  } catch (err) {
    console.error('agent_defaults', err);
    state.agentDefaults = {};
  }
}

// إعدادات الوكيل اللي نافذة الترس والقايمة بيعرضوها: المحفوظ الأول، والفاضي
// بيتملا من الافتراضي المدمج — نفس سلوك نسخة البايثون والأندرويد. البحث
// بالتطابق التام، وبعد التطبيع، وبعدين «نور البخاري» بأي صيغة.
function agentSettingsOf(name) {
  const all = agentSettingsAll();
  const key = String(name || '').trim();
  const isObj = (v) => v && typeof v === 'object' && !Array.isArray(v);
  let saved = isObj(all[key]) ? all[key] : null;
  const nk = normWords(key);
  if (!saved) {
    for (const k of Object.keys(all)) {
      if (isObj(all[k]) && normWords(k) === nk) { saved = all[k]; break; }
    }
  }
  const noor = normWords('نور البخاري');
  if (!saved && nk.indexOf(noor) >= 0) {
    for (const k of Object.keys(all)) {
      if (isObj(all[k]) && normWords(k).indexOf(noor) >= 0) { saved = all[k]; break; }
    }
  }
  const st = Object.assign({}, saved || {});
  const d = agentDefaultsAll()[key] || {};
  if (String(st.code_letter || '').trim().length < 2 && d.code) st.code_letter = d.code;
  const phones = Array.isArray(st.phones)
    ? st.phones.map((p) => String(p === undefined || p === null ? '' : p).trim()).filter((p) => p !== '')
    : [];
  if (!phones.length && Array.isArray(d.phones) && d.phones.length) st.phones = d.phones.slice();
  if (!String(st.default_coop || '').trim() && d.coop) st.default_coop = d.coop;
  return st;
}

// أكواد الوكلاء من الكور (نفس الدالة اللي مولّد الأكواد بيستخدمها)
async function loadAgentCodes(names) {
  if (demo || !tauri || !names.length) return;
  try {
    const list = await tauri.invoke('agent_codes', { names, options: state.options });
    const map = {};
    (list || []).forEach((it) => {
      if (it && it.name) map[it.name] = String(it.code || '');
    });
    state.agentCodes = map;
  } catch (err) {
    console.error('agent_codes', err);
  }
}

function agentCodeOf(name) {
  if (state.agentCodes[name]) return state.agentCodes[name];
  const st = agentSettingsAll()[name] || {};
  const letter = String(st.code_letter || '').trim().toUpperCase();
  return letter || 'XX';
}

function agentSub(name) {
  const st = agentSettingsOf(name);
  const phones = Array.isArray(st.phones) ? st.phones.join('، ') : '';
  const coop = String(st.default_coop || '');
  let out = 'الكود: ' + agentCodeOf(name);
  if (phones) out += '  |  ' + phones;
  if (coop) out += '  |  ' + coop;
  return out;
}

function groupBand(text) {
  const band = document.createElement('div');
  band.className = 'group-band';
  band.textContent = text;
  return band;
}

// صف واحد في تبويب القوائم: اسم + كود الوكيل + إعدادات + حذف.
// (الدالة دي كانت اتشالت بالغلط في 0.1.29 والنداءات فضلت، فكان التبويب بيفضل فاضي.)
function agentRow(name, kind) {
  const row = document.createElement('div');
  row.className = 'agent-row';
  const isAgent = kind === 'dhabaih' || kind === 'adahi';
  if (isAgent) {
    const gear = document.createElement('button');
    gear.className = 'icon-btn';
    gear.title = 'إعدادات الوكيل';
    gear.textContent = '⚙';
    gear.addEventListener('click', () => openAgentDialog(name, kind));
    row.appendChild(gear);
  }
  const who = document.createElement('div');
  who.className = 'who';
  const nm = document.createElement('span');
  nm.className = 'nm';
  nm.textContent = name;
  who.appendChild(nm);
  if (isAgent) {
    const sub = document.createElement('span');
    sub.className = 'sub';
    sub.textContent = agentSub(name);
    who.appendChild(sub);
  }
  row.appendChild(who);
  const acts = document.createElement('div');
  acts.className = 'acts';
  const del = document.createElement('button');
  del.className = 'icon-btn danger';
  del.title = 'حذف';
  del.textContent = '🗑';
  del.addEventListener('click', () => removeFromList(name, kind));
  acts.appendChild(del);
  row.appendChild(acts);
  return row;
}

async function renderLists() {
  const kind = state.listsKind;
  document.querySelectorAll('#lists-kinds .pill').forEach((b) => {
    b.classList.toggle('active', b.dataset.listKind === kind);
  });
  el('btn-lists-add').textContent = LIST_KINDS[kind].add;
  const body = el('lists-body');
  if (kind === 'agents') {
    const dhabaih = optionList(KEY_DHABAIH);
    const adahi = optionList(KEY_ADAHI);
    await loadAgentCodes([...dhabaih, ...adahi]);
    body.innerHTML = '';
    if (dhabaih.length) body.appendChild(groupBand('وكلاء الذبائح'));
    dhabaih.forEach((name) => body.appendChild(agentRow(name, 'dhabaih')));
    if (adahi.length) body.appendChild(groupBand('وكلاء الأضاحي'));
    adahi.forEach((name) => body.appendChild(agentRow(name, 'adahi')));
    if (!dhabaih.length && !adahi.length) {
      body.innerHTML = '<div class="empty small">' + LIST_KINDS.agents.empty + '</div>';
    }
    return;
  }
  const key = kind === 'coops' ? KEY_COOPS : KEY_INTENTIONS;
  const items = optionList(key);
  body.innerHTML = '';
  items.forEach((name) => body.appendChild(agentRow(name, kind)));
  if (!items.length) {
    body.innerHTML = '<div class="empty small">' + LIST_KINDS[kind].empty + '</div>';
  }
}

// الاسم اللي المستخدم شاله بنفسه بيتسجل في removed_defaults، عشان الدمج مع
// القوايم الافتراضية في الكور ما يرجّعهوش تاني.
function markRemoved(key, name, removed) {
  state.options = state.options || {};
  const all = state.options.removed_defaults;
  const map = all && typeof all === 'object' && !Array.isArray(all) ? all : {};
  const list = Array.isArray(map[key]) ? map[key].map(String) : [];
  let next = list.filter((x) => x !== name);
  if (removed && !next.includes(name)) next = next.concat([name]);
  if (next.length) map[key] = next;
  else delete map[key];
  state.options.removed_defaults = map;
}

async function removeFromList(name, kind) {
  listsSnapshot();
  if (kind === 'dhabaih') {
    markRemoved(KEY_DHABAIH, name, true);
    setOptionList(KEY_DHABAIH, optionList(KEY_DHABAIH).filter((x) => x !== name));
  } else if (kind === 'adahi') {
    markRemoved(KEY_ADAHI, name, true);
    setOptionList(KEY_ADAHI, optionList(KEY_ADAHI).filter((x) => x !== name));
  } else {
    const key = kind === 'coops' ? KEY_COOPS : KEY_INTENTIONS;
    markRemoved(key, name, true);
    setOptionList(key, optionList(key).filter((x) => x !== name));
  }
  await persistOptions();
  await renderLists();
  fillOptionsJson(true);
}

// حوار نص بسيط جوه التطبيق (بدل prompt اللي مش شغال في Tauri)
function askText(title, withKind) {
  return new Promise((resolve) => {
    const box = el('add-dlg');
    el('add-dlg-title').textContent = title;
    const input = el('add-dlg-input');
    input.value = '';
    el('add-dlg-kind-wrap').hidden = !withKind;
    let kind = 'dhabaih';
    const kindPills = document.querySelectorAll('#add-dlg-kind .pill');
    kindPills.forEach((b) => b.classList.toggle('active', b.dataset.addKind === 'dhabaih'));
    const ok = el('add-dlg-ok');
    const cancel = el('add-dlg-cancel');
    const onKind = (e) => {
      const b = e.target.closest('[data-add-kind]');
      if (!b) return;
      kind = b.dataset.addKind;
      kindPills.forEach((x) => x.classList.toggle('active', x === b));
    };
    const done = (value) => {
      box.hidden = true;
      ok.removeEventListener('click', onOk);
      cancel.removeEventListener('click', onCancel);
      el('add-dlg-kind').removeEventListener('click', onKind);
      input.removeEventListener('keydown', onKey);
      resolve(value);
    };
    const onOk = () => {
      const v = input.value.trim();
      if (!v) { input.focus(); return; }
      done({ value: v, kind });
    };
    const onCancel = () => done(null);
    const onKey = (e) => {
      if (e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); onOk(); }
      else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); onCancel(); }
    };
    ok.addEventListener('click', onOk);
    cancel.addEventListener('click', onCancel);
    el('add-dlg-kind').addEventListener('click', onKind);
    input.addEventListener('keydown', onKey);
    box.hidden = false;
    input.focus();
  });
}

async function addToList() {
  const kind = state.listsKind;
  const title = kind === 'agents' ? 'إضافة وكيل' : (kind === 'coops' ? 'إضافة متعاون' : 'إضافة نية');
  const res = await askText(title, kind === 'agents');
  if (!res) return;
  const name = res.value;
  listsSnapshot();
  if (kind === 'agents') {
    const key = res.kind === 'adahi' ? KEY_ADAHI : KEY_DHABAIH;
    const other = res.kind === 'adahi' ? KEY_DHABAIH : KEY_ADAHI;
    setOptionList(other, optionList(other).filter((x) => x !== name));
    markRemoved(key, name, false);
    const list = optionList(key);
    if (!list.includes(name)) list.push(name);
    setOptionList(key, list);
  } else {
    const key = kind === 'coops' ? KEY_COOPS : KEY_INTENTIONS;
    markRemoved(key, name, false);
    const list = optionList(key);
    if (!list.includes(name)) list.push(name);
    setOptionList(key, list);
  }
  await persistOptions();
  await renderLists();
  fillOptionsJson(true);
}


// ---------- حوار إعدادات الوكيل ----------
function setDlgLogoLabel() {
  const lbl = el('agent-dlg-logo');
  if (dlgLogo) {
    const parts = dlgLogo.split(/[\\/]/);
    lbl.textContent = 'اللوجو: ' + parts[parts.length - 1];
    lbl.title = dlgLogo;
  } else {
    lbl.textContent = 'لوجو الوكيل: الافتراضي';
    lbl.title = '';
  }
  el('agent-dlg-clear').disabled = !dlgLogo;
}

function openAgentDialog(name, kind) {
  dlgAgent = name;
  dlgKind = kind;
  dlgKind0 = kind;
  const st = agentSettingsOf(name);
  dlgLogo = String(st.logo_path || '');
  el('agent-dlg-title').textContent = 'إعدادات الوكيل: ' + name;
  document.querySelectorAll('#agent-dlg-kind .pill').forEach((b) => {
    b.classList.toggle('active', b.dataset.agentKind === kind);
  });
  const coopSel = el('agent-dlg-coop');
  const coops = optionList(KEY_COOPS).slice();
  const cur = String(st.default_coop || '');
  if (cur && !coops.includes(cur)) coops.push(cur);
  coopSel.innerHTML = '<option value="">بدون</option>' + coops
    .map((c) => '<option value="' + escapeHtml(c) + '">' + escapeHtml(c) + '</option>')
    .join('');
  coopSel.value = cur;
  el('agent-dlg-use-custom').checked = st.use_custom === true;
  el('agent-dlg-phones').value = Array.isArray(st.phones) ? st.phones.join('، ') : '';
  el('agent-dlg-code').value = String(st.code_letter || '');
  setDlgLogoLabel();
  el('agent-dlg').hidden = false;
}

function closeAgentDialog() {
  el('agent-dlg').hidden = true;
  dlgAgent = null;
}

async function onAgentLogoPicked(e) {
  const file = e.target.files && e.target.files[0];
  e.target.value = '';
  if (!file || !dlgAgent) return;
  if (demo) return toast('اختيار الصورة يعمل داخل التطبيق على ويندوز.', true);
  try {
    const buf = new Uint8Array(await file.arrayBuffer());
    const path = await tauri.invoke('save_agent_logo', {
      name: dlgAgent, filename: file.name, bytes: Array.from(buf),
    });
    dlgLogo = String(path || '');
    setDlgLogoLabel();
  } catch (err) {
    toast('تعذر حفظ الصورة: ' + err, true);
  }
}

async function saveAgentDialog() {
  if (!dlgAgent) return;
  const name = dlgAgent;
  listsSnapshot();
  const settings = agentSettingsAll();
  const useCustom = el('agent-dlg-use-custom').checked;
  settings[name] = {
    ...(settings[name] || {}),
    use_custom: useCustom,
    org_name: useCustom ? name : '',
    phones: el('agent-dlg-phones').value
      .split(/[،,]/)
      .map((p) => p.trim())
      .filter((p) => p !== ''),
    default_coop: el('agent-dlg-coop').value,
    logo_path: dlgLogo,
    code_letter: el('agent-dlg-code').value.trim().toUpperCase(),
  };
  state.options = state.options || {};
  state.options.agent_settings = settings;
  // نقل الوكيل بين قايمتي الذبائح والأضاحي لو النوع اتغير
  if (dlgKind !== dlgKind0) {
    const from = dlgKind0 === 'dhabaih' ? KEY_DHABAIH : KEY_ADAHI;
    const to = dlgKind === 'dhabaih' ? KEY_DHABAIH : KEY_ADAHI;
    setOptionList(from, optionList(from).filter((x) => x !== name));
    const list = optionList(to);
    if (!list.includes(name)) list.push(name);
    setOptionList(to, list);
  }
  closeAgentDialog();
  await persistOptions();
  await renderLists();
  fillOptionsJson(true);
  toast('تم حفظ إعدادات الوكيل.');
}

function wireSettings() {
  document.querySelectorAll('#settings-tabs .pill').forEach((b) => {
    b.addEventListener('click', () => setSettingsTab(b.dataset.setTab));
  });
  document.querySelectorAll('#lists-kinds .pill').forEach((b) => {
    b.addEventListener('click', () => {
      state.listsKind = b.dataset.listKind;
      renderLists();
    });
  });
  el('btn-lists-add').addEventListener('click', addToList);
  el('options-json').addEventListener('input', () => { optsDirty = true; });
  document.querySelectorAll('#agent-dlg-kind .pill').forEach((b) => {
    b.addEventListener('click', () => {
      dlgKind = b.dataset.agentKind;
      document.querySelectorAll('#agent-dlg-kind .pill').forEach((x) => {
        x.classList.toggle('active', x === b);
      });
    });
  });
  el('agent-dlg-cancel').addEventListener('click', closeAgentDialog);
  el('agent-dlg-save').addEventListener('click', saveAgentDialog);
  el('agent-dlg-pick').addEventListener('click', () => el('agent-dlg-file').click());
  el('agent-dlg-clear').addEventListener('click', () => { dlgLogo = ''; setDlgLogoLabel(); });
  el('agent-dlg-file').addEventListener('change', onAgentLogoPicked);
  el('agent-dlg').addEventListener('click', (e) => {
    if (e.target === el('agent-dlg')) closeAgentDialog();
  });
}

// ---------- تهيئة: لصق نص وتحليله ----------
function setupParse() {
  const text = el('setup-text').value;
  if (!text.trim()) return toast('الصق النص الأول.', true);
  if (demo) {
    state.parsed = [];
    renderSetupPreview();
    toast('وضع المعاينة: التحليل يعمل داخل التطبيق على ويندوز.', true);
    return;
  }
  tauri.invoke('parse_whatsapp_text', { text }).then((list) => {
    state.parsed = list;
    renderSetupPreview();
    toast('تم تحليل ' + list.length + ' سجل.');
  }).catch((err) => toast('تعذر التحليل: ' + err, true));
}

function renderSetupPreview() {
  const box = el('setup-preview');
  const list = state.parsed;
  el('setup-parsed-count').textContent = list.length ? list.length + ' سجل جاهز للحفظ' : '';
  if (!list.length) {
    box.innerHTML = '<div class="empty small">ستظهر النتيجة هنا بعد التحليل.</div>';
    return;
  }
  box.innerHTML = list.map((rec) => {
    const lines = cardLines(rec);
    return '<div class="mini-card">' + lines.map((l) =>
      '<div class="paper-line ' + l.cls + '">' + escapeHtml(l.text) + '</div>').join('') + '</div>';
  }).join('');
}

async function setupSave() {
  if (!state.parsed.length) return toast('لا توجد سجلات تحتاج إلى حفظ.', true);
  if (demo) return toast('الحفظ يعمل داخل التطبيق على ويندوز.', true);
  let saved = 0;
  for (const rec of state.parsed) {
    const copy = Object.assign({}, rec);
    delete copy.code;
    state.records = await tauri.invoke('save_record', { record: copy });
    saved += 1;
  }
  state.parsed = [];
  el('setup-text').value = '';
  setupResetTracking();
  renderSetupPreview();
  toast('تم حفظ ' + saved + ' سجل في تبويب اعتماد.');
  setView('approve');
}

async function setupLoadFile(file) {
  const text = await file.text();
  el('setup-text').value = text;
  setupResetTracking();
  setupParse();
}

// ---------- اعتماد ----------
// مكدس تراجع واحد لكل خطوات البرنامج: إضافة سجل، اعتماد، حذف/استرجاع، تعديل،
// وأي تغيير في القوائم أو أرقام API. الرفع على الموقع مش داخل (مش رجوع سهل).
const undoStack = [];
const UNDO_MAX = 50;

function pushUndo(step) {
  undoStack.push(step);
  if (undoStack.length > UNDO_MAX) undoStack.shift();
  refreshUndoBtn();
}

function refreshUndoBtn() {
  const btn = el('btn-approve-undo');
  if (!btn) return;
  btn.disabled = undoStack.length === 0;
  const label = undoStack.length ? undoStack[undoStack.length - 1].label : '';
  btn.title = undoStack.length ? 'تراجع عن: ' + label : 'مفيش حاجة للتراجع';
  btn.setAttribute('aria-label', btn.title);
}

// الأسماء القديمة بتستدعي نفس المكدس
function approveUndoPush(step) {
  pushUndo(step);
}

function refreshApproveUndo() {
  refreshUndoBtn();
}

// خطوة واحدة للخلف: بترجع حالة السجلات اللي اتغيرت في آخر خطوة
async function undoLast() {
  const step = undoStack.pop();
  if (!step) return;
  // خطوة بتعرف ترجّع نفسها (تعديل رسالة / تغيير نوع / تعديل سجل)
  if (typeof step.undo === 'function') {
    try {
      await step.undo();
    } catch (err) {
      toast('تعذر التراجع: ' + err, true);
    }
    renderApprove();
    refreshUndoBtn();
    toast('تم التراجع عن: ' + step.label + '.');
    return;
  }
  // كروت الرسائل اللي اتعمدت في الخطوة دي بترجع للانتظار زي ما كانت
  if (step.messages && step.messages.length) {
    step.messages.slice().sort((a, b) => a.idx - b.idx).forEach((it) => {
      if (state.listen.feed.indexOf(it.msg) >= 0) return;
      const at = Math.min(it.idx, state.listen.feed.length);
      state.listen.feed.splice(at, 0, it.msg);
    });
  }
  // والسجلات اللي اتولدت من الرسايل دي بتتشال من السجل
  if (step.createdCodes && step.createdCodes.length) {
    // التراجع عن الاعتماد بيشيل السجل خالص، مش بيعلّمه محذوف — عشان مايفضلش
    // صف «محذوف» في تبويب السجل بعد ما الرسالة ترجع للانتظار.
    for (const code of step.createdCodes) {
      if (demo) {
        state.records = state.records.filter((r) => (r.code || '') !== code);
      } else {
        state.records = await tauri.invoke('purge_record', { code });
      }
    }
  }
  for (const item of (step.items || [])) {
    if (demo) {
      const rec = state.records.find((r) => (r.code || '') === item.code);
      if (rec) {
        rec.status = item.prevStatus;
        if (item.prevDeleted) rec.deleted = true; else delete rec.deleted;
      }
      continue;
    }
    if (step.kind === 'restore') {
      state.records = await tauri.invoke('delete_record', { code: item.code });
    } else if (step.kind === 'delete') {
      state.records = await tauri.invoke('restore_record', { code: item.code });
      if (item.prevStatus && item.prevStatus !== statusOf(
        state.records.find((r) => (r.code || '') === item.code) || {})) {
        state.records = await tauri.invoke('set_status', { code: item.code, status: item.prevStatus });
      }
    } else {
      state.records = await tauri.invoke('set_status', { code: item.code, status: item.prevStatus });
    }
  }
  renderApprove();
  refreshUndoBtn();
  toast('تم التراجع عن: ' + step.label + '.');
}

function renderApprove() {
  // تبويب الاعتماد: رسائل واتساب الواصلة من المجموعة بس. السجلات المحفوظة
  // مالهاش كروت هنا خالص.
  renderApproveMessages();
  const msgs = state.listen.mode === 'approve' ? state.listen.feed : [];
  el('approve-count').textContent = '';
  el('approve-messages').hidden = msgs.length === 0;
  el('approve-empty').hidden = msgs.length > 0;
  refreshApproveUndo();
}

// كل رسالة بتتحلل أول ما توصل، والكارت مابيظهرش غير لما التحليل ينجح
let listenParseChain = Promise.resolve();
function queueMessage(p) {
  listenParseChain = listenParseChain.then(() => parseAndQueue(p)).catch(() => {});
  return listenParseChain;
}

// تحليل الرسالة + أسباب الفشل لو فشلت. الأمر الجديد بيرجّع الأسباب،
// ولو النسخة المتسطبة قديمة (مفيهاش الأمر) بنرجع للتحليل العادي من غير أسباب.
async function parseReport(text) {
  try {
    const out = await tauri.invoke('parse_whatsapp_report', { text: text || '' });
    if (out && Array.isArray(out.records)) {
      return { records: out.records, reasons: Array.isArray(out.reasons) ? out.reasons : [] };
    }
  } catch (err) {
    // الأمر مش موجود في النسخة المتسطبة: بنكمل بالتحليل العادي
  }
  try {
    const list = await tauri.invoke('parse_whatsapp_text', { text: text || '' });
    return { records: list || [], reasons: [] };
  } catch (err) {
    // الاتنين وقعوا: مش معناها إن الرسالة مش سجل — بنعلّمها عشان ماتضيعش بصمت
    return { records: [], reasons: [], failed: true, error: String(err || '') };
  }
}

// ---------- سجل = كارت ----------
// الرسالة الواحدة ممكن تطلع أكتر من سجل (باتش ملزوق من غير هيدرات واتساب)،
// وكل سجل لازم يبان في كارت لوحده ويتعتمد لوحده.
let msgKeySeq = 0;
function newMsgKey(id) {
  if (id) return String(id);
  msgKeySeq += 1;
  return 'local-' + Date.now() + '-' + msgKeySeq;
}

// بصمة السجل: ثابتة مهما اتعاد تحليل الرسالة، عشان نعرف نستبعد سجل المستخدم حذفه.
function recPrint(rec) {
  const r = rec || {};
  const donors = (Array.isArray(r.donors) ? r.donors : [])
    .map((d) => String((d && d.name) || '').trim());
  return [r.category, r.animal, r.purpose, r.quantity]
    .map((x) => String(x == null ? '' : x).trim()).join('|') + '|' + donors.join('+');
}

// كل كروت الرسالة الواحدة
function messageParts(m) {
  if (!m) return [];
  if (!m.msgId) return [m];
  return (state.listen.feed || []).filter((x) => x && x.msgId === m.msgId);
}

function rememberDropped(msgId, fp) {
  if (!msgId || !fp) return;
  const box = state.listen.dropped || (state.listen.dropped = {});
  const list = box[msgId] || (box[msgId] = []);
  if (list.indexOf(fp) === -1) list.push(fp);
}

function forgetDropped(msgId, fp) {
  const box = state.listen.dropped || {};
  const list = box[msgId] || [];
  const at = list.indexOf(fp);
  if (at >= 0) list.splice(at, 1);
}

async function parseAndQueue(p) {
  const st = state.listen;
  if (demo) return;
  const text = p.text || '';
  // نفس الرسالة بترجع تتسلّم تاني (واتس اب بيعيد تسليم الرسايل اللي متأكدش
  // منها كل مرة الاتصال يقوم): بنتجاهلها لو بنفس الرقم، زي السكريبت القديم.
  if (p.id && st.feed.some((it) => it.id && it.id === p.id)) return;
  // رسالة فاضية أو غير نصية (صورة/ملف/صوت): مالهاش كارت في تبويب اعتماد
  if (!text.trim() || text.indexOf('[رسالة غير نصية') === 0) return;
  const res = await parseReport(text);
  const list = res.records || [];
  if (!list.length) {
    // مش سجل تبرع: كلام بين الناس في الجروب، أو رسالة مفيهاش سطر «عدد ونوع».
    // نفس قاعدة السكريبت القديم (home_record_from_message): البطاقة بتتعمل بس
    // لو التحليل طلّع سجل، والكور أصلاً بيرمي أي سجل من غير أسماء متبرعين.
    // فمفيش كارت ولا «فشل التحليل» هنا — النص الخام بيفضل في سجل الاستماع.
    if (!res.failed) return;
    // التحليل نفسه وقع (الأمر مش موجود أو خطأ داخلي): كارت أحمر عشان ماتضيعش
    st.feed.push({
      id: p.id || '', time: p.time, name: p.name, number: p.number, text: text, raw: text,
      failed: true, reasons: ['تعذر تحليل الرسالة' + (res.error ? ': ' + res.error : '')],
    });
    if (st.feed.length > 300) st.feed.shift();
    if (state.view === 'approve') renderApprove();
    return;
  }
  // صك أكبر من الحد الأقصى: الرسالة كلها بتتحسب فاشلة، ومش بتتقبل بصمت
  const overSook = sookOverLimit(list);
  if (overSook.length) {
    st.feed.push({ id: p.id || '', time: p.time, name: p.name, number: p.number, text: text, raw: text, failed: true, reasons: overSook });
    if (st.feed.length > 300) st.feed.shift();
    if (state.view === 'approve') renderApprove();
    return;
  }
  // سجل = كارت: كل سجل من نتيجة التحليل بياخد كارت لوحده، ونص الرسالة الأصلي
  // بيفضل على كل جزء عشان «تعديل» يعيد تحليل الرسالة كلها ويعيد تقسيمها.
  const key = newMsgKey(p.id);
  const parts = list.length;
  const dropped = (state.listen.dropped || {})[key] || [];
  list.forEach((rec, k) => {
    if (dropped.indexOf(recPrint(rec)) >= 0) return;
    // نص الجزء اللي طلّع السجل ده بس (سطر البداية وسطوره) — مش الرسالة كلها —
    // عشان «تعديل» يفتح سجل واحد. الكور بيرجّعه في rec.source.
    const src = String(rec.source || '').trim() ? String(rec.source) : p.text;
    st.feed.push({
      id: p.id || '', msgId: key, part: k, parts: parts,
      time: p.time, name: p.name, number: p.number, text: src,
      // raw = نص السجل زي ما وصل — ده اللي بيتفتح في صندوق التعديل
      raw: src, coop: rec.coop || '', rec: rec, recs: [rec],
    });
  });
  while (st.feed.length > 300) st.feed.shift();
  if (state.view === 'approve') renderApprove();
}

// رسائل واتس اب اللي بتتجمع في وضع «اعتماد» — كارت مختلف عن كارت الـ PDF
function sookValue(d) {
  const raw = String((d && d.sook) !== undefined && d.sook !== null ? d.sook : '').trim();
  return /^[0-9]+$/.test(raw) ? parseInt(raw, 10) : 0;
}

// مجموع صكوك المتبرعين في السجل أكبر من الحد: بترجع أسباب واضحة، والرسالة
// بتتحسب «فشل التحليل» ومش بتنزل كارت اعتماد. النص الأصلي بيفضل معروض عشان
// يتعدل ويتحلل تاني.
function sookOverLimit(list) {
  const out = [];
  (list || []).forEach((rec) => {
    const donors = Array.isArray(rec && rec.donors) ? rec.donors : [];
    const sum = donors.reduce((a, d) => a + sookValue(d), 0);
    if (sum > MAX_SOOK) out.push('مجموع الصكوك ' + sum + ' أكبر من الحد الأقصى ' + MAX_SOOK);
  });
  return out;
}

// ---------- نص الكارت زي الـ PDF بالحرف ----------
// نفس قواعد pdf/src/texts.rs و core/src/card.rs: المثنى والجمع، «بالاطعام»،
// «عن كلا من»/«عن»، النية، واللقب الأول.
const ANIMAL_DUALS = { 'خروف': 'خروفان', 'ماعز': 'ماعزان', 'بقرة': 'بقرتان' };
const ANIMAL_PLURALS = { 'خروف': 'خراف', 'ماعز': 'ماعز', 'بقرة': 'أبقار' };

function animalText(animal, quantity) {
  const a = String(animal || '').trim();
  const raw = parseInt(String(quantity === undefined || quantity === null ? '' : quantity).trim(), 10);
  const n = (!Number.isFinite(raw) || raw <= 0) ? 1 : raw;
  if (n <= 1) return a;
  if (n === 2) return ANIMAL_DUALS[a] || (n + ' ' + a);
  if (n <= 10) return ANIMAL_PLURALS[a] ? (n + ' ' + ANIMAL_PLURALS[a]) : (n + ' ' + a);
  return n + ' ' + a;
}

function purposeText(purpose) {
  const p = String(purpose || '').trim();
  if (!p || p === 'أضحية') return 'أضحية';
  if (p === 'عقيقة' || p === 'نذر' || p === 'صدقة') return p + ' بالإطعام';
  return p;
}

function recordTitleSentence(rec) {
  const r = rec || {};
  const over = (r.override_title || '').trim();
  if (over) return over;
  const donors = Array.isArray(r.donors) ? r.donors : [];
  const parts = [];
  parts.push(animalText((r.animal || '').trim(), r.quantity));
  parts.push(purposeText((r.purpose || '').trim()));
  const intention = (r.intention || '').trim();
  if (intention) parts.push('بنية ' + intention);
  parts.push(donors.length > 1 ? 'عن كلا من' : 'عن');
  const t1 = cardTitle1(r);
  if (t1) parts.push(t1);
  // سطر العنوان في الكارت بينتهي بنقطتين زي الـ PDF بالحرف
  const out = parts.filter((p) => p).join(' ');
  if (out && !out.endsWith(':')) return out + ':';
  return out;
}

// سطر المتبرع زي الـ PDF بالحرف: اللقب الأول (لمين مش أول متبرع)، اللقب الثاني
// «/ »، الاسم — الكارت بيعرض اللي الكور رجّعه من غير أي قاعدة زيادة
function donorText(d) {
  const name = String((d && d.name) || '').trim();
  const t2 = String((d && d.profession) || '').trim();
  return (t2 ? t2 + '/ ' : '') + name;
}

function coopLine(rec) {
  const coop = String((rec && rec.coop) || '').trim();
  return coop ? '<p class="msg-coop-line">بالتعاون مع: ' + escapeHtml(coop) + '</p>' : '';
}

// سطر المتبرع: الصك (sook)، التمييز (title2)، الاسم (name) — الفاضي بيتشال
// نوع المتبرع اللي التحليل طلعه: من حقل gender، ولو فاضي من hint بتاع ملف الأسماء
function genderOf(d) {
  // الأولوية لذاكرة الأسماء (gender_by_name.json) زي تطبيق الموبايل، وبعدها
  // النوع اللي المحلل استنتجه من الرسالة
  const h = (d && d.hint ? String(d.hint) : '').trim();
  if (h === 'أنثى' || h === 'ذكر') return h;
  const g = (d && d.gender ? String(d.gender) : '').trim();
  if (g === 'أنثى' || g === 'f') return 'أنثى';
  if (g === 'ذكر' || g === 'm') return 'ذكر';
  return '';
}

// لاحقة الترحم بعد الاسم بتتبع النوع: « - رحمه الله» / « - رحمها الله».
// بتتنادى لما النوع يتغيّر من الكارت، فالسطر بيتحدّث من غير إعادة تحليل.
const RAHMA_SFX_RE = /\s+-\s+(?:رحمه|رحمها)\s+الله\s*$/;
function refreshRahmaSuffix(d) {
  const nm = String((d && d.name) || '');
  if (!RAHMA_SFX_RE.test(nm)) return;
  const base = nm.replace(RAHMA_SFX_RE, '').trimEnd();
  const g = String(genderOf(d) || '').trim();
  d.name = base + (g === 'أنثى' ? ' - رحمها الله' : ' - رحمه الله');
}

// قبل الاعتماد: النوع اللي جه من ذاكرة الأسماء أو من الألقاب بيتثبت في السجل،
// والاسم الأول بيتسجل في ذاكرة الأسماء عشان المرة الجاية يتعرف من الاسم لوحده.
function approveDonorCopy(rec) {
  const copy = Object.assign({}, rec);
  delete copy.code;
  delete copy.hint;
  // أي سجل عليه سبب مراجعة بيتحفظ بحالة «مراجعة» (نفس قاعدة الأندرويد)،
  // والباقي «معتمد» — وفلتر «مراجعة» في تبويب السجل بيلقطه على طول.
  copy.status = (Array.isArray(copy.flags) ? copy.flags : []).length ? 'مراجعة' : 'معتمد';
  const learned = [];
  copy.donors = (Array.isArray(copy.donors) ? copy.donors : []).map((d) => {
    const g = genderOf(d) || String((d && d.gender) || '').trim();
    const out = Object.assign({}, d);
    delete out.hint;
    if (g) out.gender = g;
    if (g && String(out.name || '').trim()) learned.push([out.name, g]);
    return out;
  });
  return { copy, learned };
}

// تسجيل الأسماء اللي نوعها معروف (بيتكتب في gender_by_name.json)
function rememberLearned(list) {
  list.forEach(([name, gender]) => {
    tauri.invoke('remember_gender', { name: name, gender: gender }).catch(() => {});
  });
}

// كارت فيه متبرع من غير نوع (ذكر/أنثى) مينفعش يتعمد
function donorGenderMissing(rec) {
  const donors = Array.isArray(rec && rec.donors) ? rec.donors : [];
  return donors.some((d) => !genderOf(d));
}

// الحقول اللي بتمنع الاعتماد: التصنيف، نوع الذبيحة، الغرض، العدد، اسم كل متبرع
// ونوعه. الباقي (التعاون، الدعاء، التمييز، الصك، طباعة الدعاء) اختياري ومش
// بيمنع الاعتماد.
function recordMissingFields(rec) {
  const r = rec || {};
  const out = [];
  if (!String(r.category || '').trim()) out.push('التصنيف');
  if (!String(r.animal || '').trim()) out.push('نوع الذبيحة');
  if (!String(r.purpose || '').trim()) out.push('الغرض');
  const qty = parseInt(String(r.quantity == null ? '' : r.quantity).replace(/[^\d-]/g, ''), 10);
  if (!Number.isFinite(qty) || qty < 1) out.push('العدد');
  const donors = Array.isArray(r.donors) ? r.donors : [];
  if (!donors.length) out.push('المتبرعين');
  donors.forEach((d, i) => {
    const who = donors.length > 1 ? 'المتبرع ' + (i + 1) : 'المتبرع';
    if (!String((d && d.name) || '').trim()) out.push('اسم ' + who);
    if (!genderOf(d)) out.push('نوع ' + who);
  });
  return out;
}

// نفس الحاجة لكارت الرسالة: كل السجلات اللي جوّاها
function messageMissingFields(msg) {
  const list = (msg && msg.recs && msg.recs.length) ? msg.recs : (msg && msg.rec ? [msg.rec] : []);
  const out = [];
  list.forEach((rec, i) => {
    const miss = recordMissingFields(rec);
    if (!miss.length) return;
    const prefix = list.length > 1 ? 'السجل ' + (i + 1) + ': ' : '';
    miss.forEach((x) => out.push(prefix + x));
  });
  return out;
}

// مفتاح صغير (ذكر / أنثى) في آخر سطر المتبرع، على قد السطر
function genderToggle(d, idx) {
  const g = genderOf(d);
  const cls = (v) => (g === v ? ' on' : '');
  return '<span class="msg-gender" data-donor="' + idx + '">' +
    '<button type="button" data-g="ذكر" class="g-m' + cls('ذكر') + '">ذكر</button>' +
    '<button type="button" data-g="أنثى" class="g-f' + cls('أنثى') + '">أنثى</button>' +
    '</span>';
}

// رقم بالخط العربي الهندي (٢ بدل 2) لعرض الصك على الكارت
function arabicNumeral(n) {
  return String(n).replace(/[0-9]/g, (c) => '٠١٢٣٤٥٦٧٨٩'[Number(c)]);
}

// سطور المتبرعين: كل متبرع في سطر لوحده — «٢ صك» الرمادي، بعده اللقب «/» الاسم،
// ومفتاح النوع في آخر سطر صاحبه
function donorLines(rec) {
  // نفس المصدر: سطور المتبرع والمرافق جاهزة من الكور (card_lines)، والواجهة
  // بتضيف الصك ولون النوع ومفتاح النوع بس.
  const allDonors = Array.isArray(rec.donors) ? rec.donors : [];
  const src = Array.isArray(rec.card_lines) ? rec.card_lines : null;
  if (src && src.length) {
    return src
      .filter((l) => l && (l.kind === 'donor' || l.kind === 'companion') && String(l.text || '').trim())
      .map((l) => {
        const idx = (l.donor === null || l.donor === undefined) ? 0 : l.donor;
        const d = allDonors[idx] || {};
        const text = String(l.text || '').trim();
        if (l.kind === 'companion') {
          // سطر المرافق بياخد نوع صاحبه (لونه) زي سطر الاسم
          const gOwner = genderOf(d);
          const clsComp = gOwner === 'أنثى' ? ' is-f' : (gOwner === 'ذكر' ? ' is-m' : '');
          return { cls: ' is-companion' + clsComp, html: '<span class="msg-donor-text">' + escapeHtml(text) + '</span>' };
        }
        const n = parseInt(String((d.sook !== undefined && d.sook !== null) ? d.sook : '').trim(), 10);
        const sokText = Number.isFinite(n) && n > 0 ? arabicNumeral(n) + ' صك' : '';
        const box = sokText ? '<span class="msg-sok-plain">' + escapeHtml(sokText) + '</span>' : '';
        const g = genderOf(d);
        const cls = g === 'أنثى' ? ' is-f' : (g === 'ذكر' ? ' is-m' : '');
        return {
          cls,
          html: '<span class="msg-donor-text">' + box + escapeHtml(text) + '</span>' + genderToggle(d, idx),
        };
      })
      .filter(Boolean);
  }
  const donors = Array.isArray(rec.donors) ? rec.donors : [];
  return donors
    .map((d, idx) => {
      // الصك على الكارت: نص رمادي صغير قبل الاسم في نفس السطر — «٢ صك الحاج/ محمد».
      // من غير صك = مفيش أي إضافة خالص.
      const n = parseInt(String((d.sook !== undefined && d.sook !== null) ? d.sook : '').trim(), 10);
      const sokText = Number.isFinite(n) && n > 0 ? arabicNumeral(n) + ' صك' : '';
      const box = sokText ? '<span class="msg-sok-plain">' + escapeHtml(sokText) + '</span>' : '';
      const comp = String(d.companion || '').trim();
      const inline = donors.length > 1 && !!comp && d.companion_inline === true;
      const line = donorText(d) + (inline ? ' ' + comp : '');
      const text = box + escapeHtml(line);
      if (!text) return null;
      // كلاس النوع: بيغيّر لون الاسم وحد الصك ورقمه زي الـ PDF
      const g = genderOf(d);
      const cls = g === 'أنثى' ? ' is-f' : (g === 'ذكر' ? ' is-m' : '');
      const rows = [{
        cls,
        html: '<span class="msg-donor-text">' + text + '</span>' + genderToggle(d, idx),
      }];
      // المرافق («واولاده وزوجته» / «وأسرته») في سطر لوحده تحت الاسم، بنفس قاعدة
      // كارت الورقة (cardLines) — مش متبرع جديد، تابع لنفس المتبرع.
      if (comp && !inline) rows.push({ cls: ' is-companion', html: '<span class="msg-donor-text">' + escapeHtml(comp) + '</span>' });
      return rows;
    })
    .flat()
    .filter(Boolean);
}

// بلوك المتبرعين في الكارت: كل سطر لوحده، ومسافة صغيرة بين السطور
function donorsBlock(rec) {
  const rows = donorLines(rec);
  if (!rows.length) return '';
  return '<div class="msg-donors">' +
    rows.map((row) => '<p class="msg-donor' + row.cls + '">' + row.html + '</p>').join('') +
    '</div>';
}

// الملاحظات: سطور نص الرسالة اللي المحلل حطها في body_text
function notesLines(rec) {
  const body = rec && rec.body_text ? String(rec.body_text) : '';
  return body.split('\n').map((x) => x.trim()).filter(Boolean);
}

// أسباب المراجعة: كل قيمة المحلل خمّنها بدل ما يقراها من الرسالة بتطلع هنا —
// علامة «مراجعة» + سطر صغير لكل سبب. مش بتمنع الاعتماد.
function reviewBlock(rec) {
  const flags = (Array.isArray(rec.flags) ? rec.flags : [])
    .map((x) => String(x || '').trim())
    .filter(Boolean);
  if (!flags.length) return '';
  return '<div class="msg-review"><span class="review-badge">مراجعة</span>' +
    flags.map((f) => '<p class="review-line">' + escapeHtml(f) + '</p>').join('') +
    '</div>';
}

function notesBlock(rec) {
  const lines = notesLines(rec);
  if (!lines.length) return '';
  const rows = lines.map((l) => `<p class="msg-notes-line">${escapeHtml(l)}</p>`).join('');
  return `<div class="msg-notes"><p class="msg-notes-head">الملاحظات</p>${rows}</div>`;
}

// تاريخ ووقت الرسالة من نفس الحقل اللي جاي من المستمع (YYYY-MM-DD HH:MM:SS)
// وبيتعرض «يوم/شهر الوقت» زي 8/12 14:14
function msgStamp(value) {
  const raw = String(value || '').trim();
  if (!raw) return '';
  // 12 ساعة بساعة بصفر في الأول، من غير AM/PM
  const hour12 = (h) => {
    const n = Number(h) % 12;
    return String(n === 0 ? 12 : n).padStart(2, '0');
  };
  // ص قبل الظهر و م بعده
  const mark = (h) => (Number(h) < 12 ? ' ص' : ' م');
  const full = raw.match(/^(\d{4})-(\d{2})-(\d{2})[ T](\d{2}):(\d{2})/);
  if (full) {
    return Number(full[3]) + '/' + Number(full[2]) + '@' + hour12(full[4]) + ':' + full[5] + mark(full[4]);
  }
  const clock = raw.match(/^(\d{1,2}):(\d{2})/);
  if (clock) return hour12(clock[1]) + ':' + clock[2] + mark(clock[1]);
  return raw;
}

// توصيات الذبح زي ما تطبيق الموبايل بيعرضها في السجل
function slaughterText(rec) {
  const list = rec && Array.isArray(rec.slaughter)
    ? rec.slaughter.map((x) => String(x || '').trim()).filter(Boolean)
    : [];
  if (!list.length) return 'لا توجد توصيات ذبح';
  return 'توصيات الذبح: ' + list.join(' - ');
}

// رصف كروت الرسائل (masonry): كل كارت بارتفاع محتواه هو، وكل كارت بيروح لأقصر
// عمود، فالكارت اللي بعده بيطلع ياخد الفراغ اللي تحت الكارت الأقصر. الترتيب
// بيفضل زي ما هو (كارت يمين، اللي بعده شمال، وهكذا) — المكان بس هو اللي بيتحسب.
let msgGridWidth = -1;
function msgGridLayout() {
  const grid = el('msg-grid');
  if (!grid) return;
  const cards = [...grid.children];
  if (!cards.length) { grid.style.height = ''; msgGridWidth = -1; return; }
  const width = grid.clientWidth;
  if (!width) return;                        // الشبكة مخفية — هتترصف أول ما تظهر
  msgGridWidth = width;
  const gap = 12;
  const cols = width >= 560 ? 2 : 1;
  const colW = Math.floor((width - gap * (cols - 1)) / cols);
  const heights = new Array(cols).fill(0);
  // العرض الأول لكل كارت قبل القياس، عشان الارتفاع يتقاس على العرض الصح
  cards.forEach((card) => {
    card.style.position = 'absolute';
    card.style.width = colW + 'px';
    card.style.margin = '0';
  });
  cards.forEach((card) => {
    const h = card.offsetHeight;
    let col = 0;
    for (let i = 1; i < cols; i += 1) if (heights[i] < heights[col] - 0.5) col = i;
    card.style.top = heights[col] + 'px';
    card.style.right = (col * (colW + gap)) + 'px';
    card.style.left = 'auto';
    heights[col] += h + gap;
  });
  grid.style.height = (Math.max(...heights) - gap) + 'px';
}

function renderApproveMessages() {
  const box = el('approve-messages');
  const grid = el('msg-grid');
  const msgs = state.listen.mode === 'approve' ? state.listen.feed : [];
  box.hidden = msgs.length === 0;
  // عدد الكروت = عدد السجلات، وجنبه عدد الرسايل اللي جابتهم (رسالة واحدة ممكن
  // تطلع كذا سجل، والكارت بقى لكل سجل).
  const msgKeys = new Set(msgs.map((m) => (m && m.msgId) || m));
  el('msg-count').textContent = msgs.length
    ? arCount(msgKeys.size, 'رسالة واحدة', 'رسالتان', 'رسائل', 'رسالة') + ' · ' +
      arCount(msgs.length, 'سجل واحد', 'سجلان', 'سجلات', 'سجل')
    : '';
  grid.innerHTML = '';
  msgs.forEach((m, i) => {
    const card = document.createElement('article');
    card.className = 'msg-card' + (m.failed ? ' msg-card-failed' : '');
    // أول سطر: رقم التسلسل، بعدين الوكيل اللي التحليل طلعه، بعدين | والمتعاون
    // مفيش أي اسم من واتس اب (Pushname) على الكارت
    const rec = m.rec || {};
    const msgMiss = messageMissingFields(m);
    const agent = (rec.category || '').trim();
    // الشيب جنب اسم الوكيل في نفس السطر، على شماله بـ15 بكسل
    const chipPart = rec && rec.agent_from_batch
      ? '<span class="batch-chip">ترويسة يدوية</span>'
      : '';
    const agentPart = (agent ? '<strong>' + escapeHtml(agent) + '</strong>' : '') + chipPart;
    // سبب الفشل زي ما المحلل رجّعه (ممكن يكون أكتر من سبب)
    const why = (m.reasons || []).filter((x) => (x || '').trim());
    const whyPart = why.length
      ? '<span class="msg-why"> — ' + why.map((x) => escapeHtml(x)).join(' · ') + '</span>'
      : '';
    // تعديل نص الرسالة: نفس صندوق الكتابة اللي بيظهر لما التحليل يفشل،
    // وبقى بيشتغل على الكارت العادي كمان — الحفظ بيعيد تحليل النص.
    if (m.editing) {
      // تعديل الكارت في مكانه: الترويسة (الوكيل + «بالتعاون مع») وأسماء المتبرعين
      // والملاحظات كلها خانات قابلة للتعديل، بنفس قوايم تبويب «إضافة».
      if (!m.failed && m.rec) {
        const rec0 = m.rec;
        const donors = Array.isArray(rec0.donors) ? rec0.donors : [];
        const one = donors.length <= 1;
        const donorFields = donors.map((d, k) => {
          const label = one ? 'اسم المتبرع' : 'المتبرع ' + arabicNumeral(k + 1);
          const companion = String(d.companion || '').trim()
            ? `
          <label class="field">
            <span>المرافق</span>
            <input data-f="companion" data-i="${k}" value="${escapeHtml(d.companion || '')}" />
          </label>`
            : '';
          return `
          <label class="field">
            <span>${label}</span>
            <input data-f="donor" data-i="${k}" value="${escapeHtml(d.name || '')}" />
          </label>${companion}`;
        }).join('');
        card.innerHTML = `
          <div class="msg-head">
            <div class="msg-who"><span class="msg-serial">${i + 1}</span><span class="muted small">تعديل السجل</span></div>
            <span class="muted small msg-stamp">${escapeHtml(msgStamp(m.time))}</span>
          </div>
          <div class="field-row">
            <label class="field">
              <span>الوكيل</span>
              <input data-f="category" data-list="categories" value="${escapeHtml(rec0.category || '')}" placeholder="اسم الوكيل أو الجهة" />
            </label>
            <label class="field">
              <span>بالتعاون مع</span>
              <input data-f="coop" data-list="coops" value="${escapeHtml(rec0.coop || '')}" placeholder="اختياري" />
            </label>
          </div>
          <p class="msg-title-line">${escapeHtml(recordTitleSentence(rec0))}</p>
          ${donorFields}
          <label class="field">
            <span>الملاحظات</span>
            <textarea data-f="notes" rows="3" placeholder="أي تفاصيل إضافية…">${escapeHtml(notesLines(rec0).join('\n'))}</textarea>
          </label>
          <div class="msg-actions solo">
            <span class="msg-actions-btns">
              <button class="primary small" data-act="save">حفظ</button>
              <button class="secondary small" data-act="cancel">إلغاء</button>
            </span>
          </div>`;
        card.querySelector('[data-act="save"]').addEventListener('click', () => saveEditedCard(m, card));
        card.querySelector('[data-act="cancel"]').addEventListener('click', () => {
          m.editing = false;
          renderApprove();
        });
        grid.appendChild(card);
        return;
      }
      // رسالة فشل التحليل: مفيش سجل يتعدّل، فالتعديل على النص الخام زي الأول
      card.innerHTML = `
        <div class="msg-head">
          <div class="msg-who"><span class="msg-serial">${i + 1}</span>${agentPart}</div>
          <span class="muted small msg-stamp">${escapeHtml(msgStamp(m.time))}</span>
        </div>
        <p class="msg-fail">فشل التحليل${whyPart}</p>
        <textarea class="msg-edit" rows="7"></textarea>
        <div class="msg-actions solo">
          <span class="msg-actions-btns">
            <button class="primary small" data-act="save">حفظ</button>
            <button class="secondary small" data-act="cancel">إلغاء</button>
          </span>
        </div>`;
      const ta = card.querySelector('.msg-edit');
      ta.value = (m.draft !== undefined
        ? m.draft
        : (m.raw !== undefined ? m.raw : m.text)) || '';
      ta.addEventListener('input', () => { m.draft = ta.value; });
      card.querySelector('[data-act="save"]').addEventListener('click', () => saveEditedMessage(m));
      card.querySelector('[data-act="cancel"]').addEventListener('click', () => {
        m.editing = false;
        m.draft = undefined;
        renderApprove();
      });
      grid.appendChild(card);
      return;
    }
    if (m.failed) {
      card.innerHTML = `
        <div class="msg-head">
          <div class="msg-who"><span class="msg-serial">${i + 1}</span></div>
          <span class="muted small msg-stamp">${escapeHtml(msgStamp(m.time))}</span>
        </div>
        <p class="msg-fail">فشل التحليل${whyPart}</p>
        <p class="msg-text">${escapeHtml(m.text || '')}</p>
        <div class="msg-actions solo">
          <span class="msg-actions-btns">
            <button class="secondary small danger" data-act="edit">تعديل</button>
            <button class="secondary small danger" data-act="delete">حذف</button>
          </span>
        </div>`;
      card.querySelector('[data-act="edit"]').addEventListener('click', () => {
        m.editing = true;
        m.draft = m.text || '';
        renderApprove();
      });
      card.querySelector('[data-act="delete"]').addEventListener('click', () => deleteMessage(m));
      grid.appendChild(card);
      return;
    }
    card.innerHTML = `
      <div class="msg-head">
        <div class="msg-who"><span class="msg-serial">${i + 1}</span>${agentPart}</div>
        <span class="muted small msg-stamp">${escapeHtml(msgStamp(m.time))}</span>
      </div>
      ${coopLine(m.rec || {})}
      <p class="msg-title-line">${escapeHtml(recordTitleSentence(m.rec || {}))}</p>
      ${donorsBlock(m.rec || {})}
      ${notesBlock(m.rec || {})}
      ${reviewBlock(m.rec || {})}
      <div class="msg-actions">
        <span class="msg-slaughter">${escapeHtml(slaughterText(m.rec || {}))}</span>
        <span class="msg-actions-btns">
          <button class="primary small" data-act="approve"${msgMiss.length ? ' disabled' : ''}>اعتماد</button>
          <button class="secondary small" data-act="edit">تعديل</button>
          <button class="secondary small danger" data-act="delete">حذف</button>
        </span>
      </div>`;
    card.querySelector('[data-act="approve"]').addEventListener('click', () => approveMessage(m));
    card.querySelector('[data-act="edit"]').addEventListener('click', () => {
      m.editing = true;
      // نص الرسالة الأصلي زي ما وصل، مش النص المحلَّل اللي على الكارت
      m.draft = (m.raw !== undefined ? m.raw : m.text) || '';
      renderApprove();
    });
    card.querySelector('[data-act="delete"]').addEventListener('click', () => deleteMessage(m));
    card.querySelectorAll('.msg-gender').forEach((box) => {
      box.addEventListener('click', (e) => {
        const btn = e.target.closest('button[data-g]');
        if (!btn) return;
        e.stopPropagation();
        setDonorGender(m, Number(box.getAttribute('data-donor')), btn.getAttribute('data-g'));
      });
    });
    grid.appendChild(card);
  });
  msgGridLayout();
}

// مفتاح الاسم زي ذاكرة الأسماء في المحلل (أول كلمة، و«عبد/ابو/ام/ابي» كلمتين)
function nameKey(name) {
  const n = String(name || '')
    .normalize('NFKC')
    .replace(/\u0640/g, '')
    .replace(/[\u064B-\u065F\u0670\u06D6-\u06ED\u0300-\u036F]/g, '')
    .replace(/[أإآٱ]/g, 'ا')
    .replace(/[ىیئ]/g, 'ي')
    .replace(/ة/g, 'ه')
    .replace(/ک/g, 'ك');
  const toks = n.trim().split(/\s+/).filter(Boolean);
  if (!toks.length) return '';
  if (['عبد', 'ابو', 'ام', 'ابي'].indexOf(toks[0]) >= 0 && toks.length > 1) {
    return toks[0] + ' ' + toks[1];
  }
  return toks[0];
}

// تغيير نوع المتبرع من الكارت: بيعدّل السجل اللي هيتحفظ، وبيحدّث كل الكروت
// اللي فيها نفس الاسم، وبيحفظ الاسم في ذاكرة الأسماء (gender_by_name.json)
function setDonorGender(msg, idx, value) {
  const main = msg.rec;
  const donor = main && main.donors ? main.donors[idx] : null;
  if (!donor) return;
  const key = nameKey(donor.name);
  const snap = [];
  const titleSnap = [];
  const apply = (d, rec) => {
    snap.push([d, d.gender, d.hint, d.profession, d.name]);
    if (rec && !titleSnap.some(([r]) => r === rec)) titleSnap.push([rec, rec.title]);
    d.gender = value;
    d.hint = value;
    if (rec) rec.title = genderedTitle1(rec.title, value);
    d.profession = genderedTitle2(d.profession, value);
    refreshRahmaSuffix(d);
  };
  [msg.rec].concat(msg.recs || []).forEach((rec) => {
    if (!rec || !Array.isArray(rec.donors) || !rec.donors[idx]) return;
    apply(rec.donors[idx], rec);
  });
  state.listen.feed.forEach((other) => {
    if (!other || !other.rec || other === msg) return;
    [other.rec].concat(other.recs || []).forEach((rec) => {
      if (!rec || !Array.isArray(rec.donors)) return;
      rec.donors.forEach((d) => {
        if (key && nameKey(d.name) === key) apply(d, rec);
      });
    });
  });
  approveUndoPush({
    kind: 'gender', label: 'تغيير النوع',
    undo: () => {
      titleSnap.forEach(([r, t]) => { r.title = t; });
      snap.slice().reverse().forEach(([d, g, h, prof, n]) => { d.gender = g; d.hint = h; d.profession = prof; if (n !== undefined) d.name = n; });
    },
  });
  renderApprove();
  if (!demo) {
    // سطور العرض (ومنها المرافق بجنس صاحبه) بتتحسب في الكور — بنطلبها من جديد
    [msg.rec].concat(msg.recs || []).forEach((rec) => {
      if (!rec) return;
      tauri
        .invoke('refresh_record_lines', { record: rec })
        .then((fresh) => {
          if (fresh && Array.isArray(fresh.card_lines)) rec.card_lines = fresh.card_lines;
          renderApprove();
        })
        .catch(() => {});
    });
    tauri
      .invoke('remember_gender', { name: donor.name, gender: value })
      .catch((err) => toast('تم التغيير على البطاقة، لكن لم يُكتب في ملف الأسماء: ' + err, true));
  }
}

// لقب المتوفى بيتطابق مع النوع اللي المستخدم اختاره: «المغفور له» / «المغفور لها»
// (و«بإذن الله» اللي بعدها بتفضل زي ما هي). المثنى والجمع (لهما / لهم) بيفضلوا
// زي ما هم — التغيير بيشتغل على المفرد بس.
function genderedTitle1(title1, gender) {
  const raw = String(title1 || '').trim();
  if (!raw) return raw;
  const m = raw.match(/^(.*المغفور)\s+(له|لها)(\s+بإذن\s+الله.*)?$/);
  if (!m) return raw;
  const tail = m[3] || '';
  const word = gender === 'أنثى' ? 'لها' : 'له';
  return m[1] + ' ' + word + tail;
}

// التمييز بيتطابق مع النوع: الحاج / الحاجة. أي تمييز تاني بيفضل زي ما هو.
function genderedTitle2(title2, gender) {
  const raw = String(title2 || '').trim();
  if (raw !== 'الحاج' && raw !== 'الحاجة') return raw;
  return gender === 'أنثى' ? 'الحاجة' : 'الحاج';
}

// تغيير نوع المتبرع من كارت الاعتماد: بيعدّل السجل نفسه (وبيحفظه)،
// وبيحدّث أي سجل أو رسالة بنفس الاسم زي مفتاح الرسائل.
async function setRecordDonorGender(rec, idx, value) {
  const donor = rec && rec.donors ? rec.donors[idx] : null;
  if (!donor) return;
  const key = nameKey(donor.name);
  const snap = [];
  const titleSnap = [];
  const apply = (d, r) => {
    snap.push([d, d.gender, d.hint, d.profession, d.name]);
    if (r && !titleSnap.some(([x]) => x === r)) titleSnap.push([r, r.title]);
    d.gender = value;
    d.hint = value;
    if (r) r.title = genderedTitle1(r.title, value);
    d.profession = genderedTitle2(d.profession, value);
    refreshRahmaSuffix(d);
  };
  approveUndoPush({
    kind: 'gender', label: 'تغيير النوع',
    undo: async () => {
      titleSnap.forEach(([r, t]) => { r.title = t; });
      snap.slice().reverse().forEach(([d, g, h, prof, n]) => { d.gender = g; d.hint = h; d.profession = prof; if (n !== undefined) d.name = n; });
      if (!demo) state.records = await tauri.invoke('save_record', { record: rec });
    },
  });
  (state.records || []).forEach((r) => {
    if (!r || !Array.isArray(r.donors)) return;
    r.donors.forEach((d) => {
      if (key && nameKey(d.name) === key) apply(d, r);
    });
  });
  state.listen.feed.forEach((m) => {
    [m.rec].concat(m.recs || []).forEach((r) => {
      if (!r || !Array.isArray(r.donors)) return;
      r.donors.forEach((d) => {
        if (key && nameKey(d.name) === key) apply(d);
      });
    });
  });
  apply(donor);
  renderApprove();
  if (!demo) {
    try {
      state.records = await tauri.invoke('save_record', { record: rec });
      renderApprove();
    } catch (err) {
      toast('تم التغيير على البطاقة، لكن لم يتم الحفظ: ' + err, true);
    }
    tauri
      .invoke('remember_gender', { name: donor.name, gender: value })
      .catch((err) => toast('تم التغيير على البطاقة، لكن لم يُكتب في ملف الأسماء: ' + err, true));
  }
}

// حذف رسالة من قائمة الانتظار نهائيًا: مش بتعمل سجل ومش بترجع تاني
function deleteMessage(msg) {
  const idx = Math.max(0, state.listen.feed.indexOf(msg));
  // كارت من رسالة فيها أكتر من سجل: بنفتكر السجل ده عشان ما يرجعش لو الرسالة
  // اتحللت تاني بعد تعديل كارت تاني منها.
  const fp = msg && msg.parts > 1 && msg.rec ? recPrint(msg.rec) : '';
  if (fp) rememberDropped(msg.msgId, fp);
  state.listen.feed = state.listen.feed.filter((x) => x !== msg);
  approveUndoPush({
    kind: 'message-delete', label: 'حذف رسالة',
    items: [], messages: [{ msg, idx }],
    undo: fp ? () => {
      forgetDropped(msg.msgId, fp);
      if (state.listen.feed.indexOf(msg) < 0) {
        state.listen.feed.splice(Math.min(idx, state.listen.feed.length), 0, msg);
      }
    } : undefined,
  });
  renderApprove();
  toast('تمت إزالتها من الانتظار.');
}

// تعديل كارت = تعديل نص الرسالة الأصلية: بعد الحفظ بنعيد تحليل الرسالة كلها
// ونعيد تقسيمها لكروت (مش جزء واحد).
// نص العلم اللي الكور بيحطه للسجل اللي مافيهوش ترويسة وكيل
const NO_AGENT_FLAG = 'مفيش ترويسة وكيل في الرسالة';

async function saveEditedMessage(msg) {
  const text = (msg.draft !== undefined ? msg.draft : msg.text) || '';
  const at = Math.max(0, state.listen.feed.indexOf(msg));
  const key = msg.msgId || '';
  // التعديل بقى على سجل واحد: بنستبدل الكارت ده بس، والباقي زي ما هو.
  const snapshot = state.listen.feed.slice();
  approveUndoPush({
    kind: 'message-edit', label: 'تعديل سجل',
    undo: () => {
      snapshot.forEach((x) => { if (x) x.editing = false; });
      state.listen.feed = snapshot.slice();
    },
  });
  msg.editing = false;
  msg.draft = undefined;
  let list = [];
  let reasons = [];
  if (!demo) {
    const res = await parseReport(text);
    list = res.records || [];
    reasons = res.reasons || [];
  }
  const base = {
    id: msg.id || '', time: msg.time, name: msg.name, number: msg.number,
    text: text, raw: text,
  };
  // بنشيل الكارت ده بس ونحط اللي طلع من نصه مكانه
  const put = (items) => {
    const rest = state.listen.feed.filter((x) => x !== msg);
    rest.splice(Math.min(at, rest.length), 0, ...items);
    state.listen.feed = rest;
  };
  const overSook = sookOverLimit(list);
  if (overSook.length) {
    put([Object.assign({}, base, {
      msgId: key || newMsgKey(msg.id), part: 0, parts: 1, failed: true, reasons: overSook,
    })]);
    renderApprove();
    toast('لم يتم تحليلها: رقم الصك أكبر من الحد الأقصى (' + MAX_SOOK + ').', true);
    return;
  }
  if (list && list.length) {
    const newKey = key || newMsgKey(msg.id);
    const dropped = (state.listen.dropped || {})[newKey] || [];
    const parts = list.length;
    const items = [];
    // الترويسة (الوكيل + المتعاون) كانت في الرسالة الأصلية ومش بالضرورة في النص
    // اللي بيتعدل: نص الكارت هو جزء السجل من غير سطر الوكيل. فلو التحليل الجديد
    // طلع ترويسة فاضية، بناخدها من السجل القديم — وإلا الكارت يفضل من غير ترويسة.
    const prev = msg.rec || {};
    const keep = (value, fallback) => {
      const v = String(value === undefined || value === null ? '' : value).trim();
      return v || String(fallback === undefined || fallback === null ? '' : fallback).trim();
    };
    list.forEach((rec, k) => {
      if (dropped.indexOf(recPrint(rec)) >= 0) return;
      // الوكيل الافتراضي («ذبائح امه واحده») بيتحط لأي سجل من غير ترويسة، فمقارنة
      // الفاضي مش كفاية: بنسأل الكور هل اسم الوكيل/التعاون مكتوب في النص نفسه.
      // لو مش مكتوب، بناخدهم من السجل القديم — إلا لو المستخدم كتب ترويسة جديدة.
      if (rec.agent_name_from_text !== true) {
        rec.category = keep(prev.category, rec.category);
        // العلم بقى مش صح بعد ما الوكيل رجع من السجل القديم
        if (Array.isArray(rec.flags)) {
          rec.flags = rec.flags.filter((f) => String(f).indexOf(NO_AGENT_FLAG) !== 0);
        }
      }
      if (rec.agent_coop_from_text !== true) rec.coop = keep(prev.coop, rec.coop);
      if (!rec.title && prev.title && rec.no === prev.no) rec.title = prev.title;
      items.push(Object.assign({}, base, {
        msgId: newKey, part: k, parts: parts, coop: rec.coop || '', rec: rec, recs: [rec],
      }));
    });
    put(items);
    // نص عدّلناه وطلّع أكتر من سجل: الأول بياخد مكان الكارت والباقي كروت جديدة بعده
    toast(list.length > 1
      ? 'النص طلّع ' + list.length + ' سجلات: الكارت ده بقى أولهم والباقي كروت جديدة.'
      : 'تم التحليل. يمكنك اعتمادها الآن.');
  } else {
    put([Object.assign({}, base, {
      msgId: key || newMsgKey(msg.id), part: 0, parts: 1, failed: true, reasons: reasons,
    })]);
    toast('لم يتم تحليلها بعد. عدّل النص وحاول مرة أخرى.', true);
  }
  renderApprove();
}
// حفظ تعديل الكارت من خاناته: الترويسة والمتبرعين والملاحظات بتتكتب في السجل
// مباشرة (مفيش إعادة تحليل)، وسطور العرض بتتبني تاني من الكور.
async function saveEditedCard(msg, card) {
  const prev = msg.rec || {};
  const read = (sel) => {
    const n = card.querySelector(sel);
    return n ? String(n.value === undefined || n.value === null ? '' : n.value).trim() : '';
  };
  const rec = JSON.parse(JSON.stringify(prev));
  rec.category = read('[data-f="category"]');
  rec.coop = read('[data-f="coop"]');
  const donors = Array.isArray(rec.donors) ? rec.donors : [];
  card.querySelectorAll('[data-f="donor"]').forEach((inp) => {
    const k = Number(inp.getAttribute('data-i'));
    if (donors[k]) donors[k].name = String(inp.value || '').trim();
  });
  card.querySelectorAll('[data-f="companion"]').forEach((inp) => {
    const k = Number(inp.getAttribute('data-i'));
    if (donors[k]) donors[k].companion = String(inp.value || '').trim();
  });
  const notes = read('[data-f="notes"]');
  rec.body_text = notes;
  rec.notes = notes ? notes.split('\n').map((x) => x.trim()).filter(Boolean) : [];
  let fresh = rec;
  if (!demo) {
    try {
      fresh = await tauri.invoke('refresh_record_lines', { record: rec });
    } catch (err) {
      console.error('refresh_record_lines', err);
      fresh = rec;
    }
  }
  msg.rec = fresh;
  msg.recs = [fresh];
  msg.coop = fresh.coop || '';
  msg.editing = false;
  msg.draft = undefined;
  renderApprove();
  toast('تم تعديل السجل. يمكنك اعتماده الآن.');
}

const WEEKDAY_AR = ['الأحد', 'الاثنين', 'الثلاثاء', 'الأربعاء', 'الخميس', 'الجمعة', 'السبت'];

// اسم اليوم + التاريخ الرقمي d/m/yyyy
function whenLabel(date) {
  return WEEKDAY_AR[date.getDay()] + ' ' + date.getDate() + '/' + (date.getMonth() + 1) + '/' + date.getFullYear();
}

// سؤال تأكيد بسيط جوه التطبيق: بيرجع true لو المستخدم دوّس اعتماد
function askConfirm(text, when) {
  return new Promise((resolve) => {
    const backdrop = el('ask-backdrop');
    const ok = el('ask-ok');
    const cancel = el('ask-cancel');
    const whenEl = el('ask-when');
    if (when) {
      whenEl.textContent = when;
      whenEl.hidden = false;
    } else {
      whenEl.textContent = '';
      whenEl.hidden = true;
    }
    el('ask-text').textContent = text;
    backdrop.hidden = false;
    const done = (value) => {
      backdrop.hidden = true;
      ok.removeEventListener('click', onOk);
      cancel.removeEventListener('click', onCancel);
      resolve(value);
    };
    const onOk = () => done(true);
    const onCancel = () => done(false);
    ok.addEventListener('click', onOk);
    cancel.addEventListener('click', onCancel);
  });
}

// تطبيع للبحث في نص التوصية (بلا تشكيل ولا فروق حروف)
function normWords(text) {
  return String(text || '')
    .normalize('NFKC')
    .replace(/\u0640/g, '')
    .replace(/[\u064B-\u065F\u0670\u06D6-\u06ED\u0300-\u036F]/g, '')
    .replace(/[أإآٱ]/g, 'ا')
    .replace(/[ىیئ]/g, 'ي')
    .replace(/ة/g, 'ه')
    .replace(/\s+/g, ' ')
    .trim();
}

// أيام الأسبوع زي ما المحلل بيسجلها (0 = الأحد في جافاسكريبت)
const SLAUGHTER_DAYS = [
  ['السبت', 6],
  ['الاحد', 0],
  ['الاثنين', 1], ['الاتنين', 1],
  ['الثلاثاء', 2], ['الثلاثا', 2], ['التلات', 2],
  ['الاربعاء', 3], ['الاربعا', 3], ['الاربع', 3],
  ['الخميس', 4],
  ['الجمعه', 5], ['الجمعا', 5],
];
const SLAUGHTER_TODAY = ['اليوم', 'انهارده', 'النهارده', 'انهاردا', 'النهاردا'];
const SLAUGHTER_TOMORROW = ['بكره', 'بكرا', 'غدا', 'غد', 'الغد'];
// بعد بكره / بعد يومين = بعد يومين من يوم الرسالة
const SLAUGHTER_TWO_DAYS = ['بكره', 'بكرا', 'يومين', 'يومان', 'يوميين'];

// «بعد بكره» / «بعد يومين» (وبعد بكرا / بعد يومان)
function hasTwoDaysPhrase(toks) {
  for (let i = 0; i < toks.length - 1; i += 1) {
    if (toks[i] === 'بعد' && SLAUGHTER_TWO_DAYS.indexOf(toks[i + 1]) >= 0) return true;
  }
  return false;
}

// يوم من غير ساعة
function zeroDay(d) {
  const x = new Date(d.getTime());
  x.setHours(0, 0, 0, 0);
  return x;
}

function addDays(d, n) {
  const x = new Date(d.getTime());
  x.setDate(x.getDate() + n);
  return x;
}

// يوم الرسالة نفسه (نفس اللي في هيدر الكارت)، من غير ساعة
function msgDay(msg) {
  const raw = msg && (msg.time || (msg.rec && msg.rec.timestamp));
  const d = raw ? new Date(raw) : new Date();
  if (Number.isNaN(d.getTime())) return zeroDay(new Date());
  return zeroDay(d);
}

// تواريخ الذبح اللي بتحددها التوصية، محسوبة من يوم الرسالة مش من يوم الاعتماد
function slaughterDues(msg) {
  const recs = [msg.rec].concat(msg.recs || []).filter(Boolean);
  const items = [];
  recs.forEach((rec) => (rec.slaughter || []).forEach((x) => items.push(String(x || ''))));
  const sent = msgDay(msg);
  const dues = [];
  for (const item of items) {
    const text = normWords(item);
    if (!text) continue;
    const toks = text.split(' ');
    if (hasTwoDaysPhrase(toks)) {
      dues.push({ date: addDays(sent, 2), label: 'بعد بكره' });
      continue;
    }
    // اسم اليوم صريح فبنياه هو الأول: «غدا الأربعاء» معناها الأربعاء الجاي،
    // ولو النهارده الأربعاء تبقى النهارده (مش بكره)
    const day = SLAUGHTER_DAYS.find((pair) => toks.indexOf(pair[0]) >= 0);
    if (day) {
      const diff = (day[1] - sent.getDay() + 7) % 7;
      dues.push({ date: addDays(sent, diff), label: day[0] });
      continue;
    }
    if (toks.some((t) => SLAUGHTER_TOMORROW.indexOf(t) >= 0)) {
      dues.push({ date: addDays(sent, 1), label: 'بكره' });
      continue;
    }
    if (toks.some((t) => SLAUGHTER_TODAY.indexOf(t) >= 0)) {
      dues.push({ date: sent, label: 'اليوم' });
    }
  }
  return dues;
}

// لو فيه يوم ذبح لسه جاي (بالنسبة للنهارده) بيرجع أقرب تاريخ، وإلا null
function slaughterFutureDay(msg) {
  const today = zeroDay(new Date());
  const later = slaughterDues(msg).filter((x) => x.date.getTime() > today.getTime());
  if (!later.length) return null;
  later.sort((a, b) => a.date.getTime() - b.date.getTime());
  return later[0];
}

async function approveMessage(msg) {
  if (demo) return toast('وضع المعاينة: الاعتماد يعمل داخل التطبيق على ويندوز.', true);
  // مفيش اعتماد لرسالة فيها سجل ناقص بيانات — وبنسكت: الزرار بس بيبقى مقفول
  const miss = messageMissingFields(msg);
  if (miss.length) { renderApprove(); return; }
  // توصية الذبح فيها يوم لسه ما جاش: نسأل قبل الاعتماد
  const later = slaughterFutureDay(msg);
  if (later) {
    const go = await askConfirm('لم يحن الوقت بعد، هل تريد الاعتماد على أي حال؟', whenLabel(later.date));
    if (!go) return;
  }
  const list = (msg.recs && msg.recs.length) ? msg.recs : [];
  if (!list.length) return toast('هذه الرسالة لم تُحلَّل إلى سجل.', true);
  let saved = 0;
  const beforeCodes = new Set((state.records || []).map((r) => r.code || ''));
  const feedIdx = Math.max(0, state.listen.feed.indexOf(msg));
  try {
    for (const rec of list) {
      const prepared = approveDonorCopy(rec);
      state.records = await tauri.invoke('save_record', { record: prepared.copy });
      rememberLearned(prepared.learned);
      saved += 1;
    }
  } catch (err) {
    return toast('تعذر الحفظ: ' + err, true);
  }
  state.listen.feed = state.listen.feed.filter((x) => x !== msg);
  approveUndoPush({
    kind: 'approve', label: 'اعتماد رسالة',
    items: [], messages: [{ msg, idx: feedIdx }],
    createdCodes: (state.records || []).filter((r) => !beforeCodes.has(r.code || '')).map((r) => r.code || ''),
  });
  renderApprove();
  toast('تم اعتماد ' + saved + ' سجل، وأُضيف إلى السجل.');
}

async function approveRecord(rec) {
  const miss = recordMissingFields(rec);
  if (miss.length) {
    // مفيش شرح على الشاشة: بنعيد الرسم فزرار الاعتماد يبقى مقفول بس
    renderApprove();
    return;
  }
  approveUndoPush({
    kind: 'approve', label: 'اعتماد ' + (rec.code || 'بطاقة'),
    items: [{ code: rec.code || '', prevStatus: statusOf(rec), prevDeleted: rec.deleted === true }],
  });
  if (demo) {
    rec.status = 'معتمد';
  } else {
    state.records = await tauri.invoke('set_status', { code: rec.code, status: 'معتمد' });
  }
  renderApprove();
  toast('تم اعتماد ' + (rec.code || 'البطاقة') + '.');
}

async function dropRecord(rec) {
  approveUndoPush({
    kind: 'delete', label: 'حذف ' + (rec.code || 'بطاقة'),
    items: [{ code: rec.code || '', prevStatus: statusOf(rec), prevDeleted: rec.deleted === true }],
  });
  if (demo) {
    rec.deleted = true;
  } else {
    state.records = await tauri.invoke('delete_record', { code: rec.code });
  }
  renderApprove();
  toast('تم حذف البطاقة.');
}

// كروت الرسائل اللي لسه في الانتظار (اتحللت بس لسه مش سجلات) — دي اللي
// بتتعرض فوق في التاب قبل كروت السجلات
function pendingMessages() {
  if (state.listen.mode !== 'approve') return [];
  return state.listen.feed.filter((m) => !m.failed && ((m.recs && m.recs.length) || m.rec));
}

// «اعتماد الكل» بيعمل على الكروت اللي على الشاشة: كروت الرسائل + كروت
// «اعتماد الكل» بيعمل على كروت رسائل واتساب بس. الناقص بياناته بيتخطى.
async function approveAll() {
  const msgs = pendingMessages();
  if (!msgs.length) return toast('لا توجد بطاقات بانتظار الاعتماد.', true);
  const msgReady = msgs.filter((m) => !messageMissingFields(m).length);
  const blocked = msgs.length - msgReady.length;
  const total = msgReady.length;
  if (!total) return toast('لا توجد بطاقة جاهزة: كل البطاقات ناقصة بيانات.', true);
  const future = msgReady.filter((m) => slaughterFutureDay(m)).length;
  const notes = [];
  if (blocked) notes.push(arCount(blocked, 'بطاقة واحدة', 'بطاقتان', 'بطاقات', 'بطاقة') + ' ناقصة بيانات سيتم تخطيها');
  if (future) notes.push(arCount(future, 'رسالة واحدة', 'رسالتان', 'رسائل', 'رسالة') + ' فيها يوم ذبح لم يحن بعد');
  const question = 'اعتماد ' + arCount(total, 'رسالة واحدة', 'رسالتين', 'رسائل', 'رسالة') + '؟' +
    (notes.length ? '\n(' + notes.join('، ') + ')' : '');
  if (!(await appConfirm(question))) return;

  const step = {
    kind: 'bulk', label: 'اعتماد الكل (' + total + ')',
    items: [], createdCodes: [], messages: [],
  };
  const before = new Set((state.records || []).map((r) => r.code || ''));
  const idxOf = new Map(state.listen.feed.map((m, i) => [m, i]));

  // كروت الرسائل: كل رسالة بتتحول سجلات معتمدة وتنزل السجل
  for (const m of msgReady) {
    step.messages.push({ msg: m, idx: idxOf.has(m) ? idxOf.get(m) : 0 });
    const list = (m.recs && m.recs.length) ? m.recs : (m.rec ? [m.rec] : []);
    for (const rec of list) {
      const prepared = approveDonorCopy(rec);
      const copy = prepared.copy;
      if (demo) {
        copy.code = String(1000 + state.records.length + 1);
        copy.status = 'معتمد';
        state.records.push(copy);
      } else {
        state.records = await tauri.invoke('save_record', { record: copy });
      }
      rememberLearned(prepared.learned);
    }
    state.listen.feed = state.listen.feed.filter((x) => x !== m);
  }
  step.createdCodes = (state.records || [])
    .filter((r) => !before.has(r.code || '')).map((r) => r.code || '');

  approveUndoPush(step);
  renderApprove();
  toast(blocked
    ? 'تم اعتماد ' + arCount(total, 'رسالة واحدة', 'رسالتين', 'رسائل', 'رسالة') + '، و' + arCount(blocked, 'بطاقة واحدة', 'بطاقتان', 'بطاقات', 'بطاقة') + ' ناقصة بيانات تم تخطيها.'
    : 'تم اعتماد ' + arCount(total, 'رسالة واحدة', 'رسالتين', 'رسائل', 'رسالة') + '.');
}

// ---------- رفع ----------
// loaded = اتحمّل ملف في تبويب الرفع ولا لأ. التبويب بيفضل فاضي تمامًا
// (مفيش سجلات ولا أرقام) لحد ما «سجل اليوم» أو اختيار ملف أو نقل اختيار من تبويب السجل.
const upload = { running: false, stop: false, log: [], fileName: '', mode: 'idle', loaded: false, lastCarry: null };

// أزرار التبويب حسب العملية الشغالة (زي السكريبت: حذف بيتحول لإيقاف وهو شغال)
function uploadRefreshButtons() {
  const busy = upload.mode !== 'idle';
  if (el('btn-upload-start')) el('btn-upload-start').disabled = busy;
  if (el('btn-upload-stop')) el('btn-upload-stop').disabled = !busy;
  // زرار الحذف يفضل «حذف من الموقع» دايمًا — الإيقاف وظيفة زرار «إيقاف» بس
  if (el('btn-upload-delete')) {
    el('btn-upload-delete').disabled = busy;
  }
}

function uploadLog(text, kind) {
  upload.log.push({ text: String(text), kind: kind || '' });
  if (upload.log.length > 300) upload.log.shift();
  uploadRenderLog();
}

function uploadRenderLog() {
  // سجل الرفع بس — سجل الاستماع بقى سجل مستقل (listenLogState تحت)
  const box = el('upload-log');
  if (!box) return;
  box.innerHTML = upload.log.length
    ? upload.log.map((l) => '<div class="' + (l.kind || '') + '">' + escapeHtml(l.text) + '</div>').join('')
    : '<div class="empty small">سيظهر سجل الرفع هنا.</div>';
  box.scrollTop = box.scrollHeight;
}

// مسح السجل اللي على الشاشة بس — مش بيوقف ولا بيأثر على عملية شغالة
function uploadClearLog() {
  upload.log = [];
  uploadRenderLog();
}

// ---------- سجل الاستماع ----------
// سجل مستقل تمامًا عن سجل الرفع: بيتغذى من رسائل المجموعة الواردة بس،
// والسطر هو نص الرسالة زي ما وصل بالظبط (مفيش تنسيق ولا إضافات من عندنا).
const listenLogState = { log: [] };

function listenLogAdd(text) {
  const line = String(text == null ? '' : text);
  if (!line.trim()) return;             // رسالة فاضية (صورة من غير كلام) مش بتتسجل
  listenLogState.log.push(line);
  if (listenLogState.log.length > 300) listenLogState.log.shift();
  listenLogRender();
}

function listenLogRender() {
  const box = el('listen-log');
  if (!box) return;
  box.innerHTML = listenLogState.log.length
    ? listenLogState.log.map((l) => '<div>' + escapeHtml(l) + '</div>').join('')
    : '<div class="empty small">ستظهر رسائل المجموعة هنا.</div>';
  box.scrollTop = box.scrollHeight;
}

// مسح اللي على الشاشة بس — مش بيوقف الاستماع ومش بيلمس سجل الرفع
function listenLogClear() {
  listenLogState.log = [];
  listenLogRender();
}

function uploadLive() {
  if (!upload.loaded) return [];
  return state.records.filter((rec) => statusOf(rec) !== 'محذوف');
}

function uploadNum(code) {
  const digits = String(code).replace(/\D/g, '');
  return digits ? Number(digits) : 0;
}

// حقول المدى «من» و«إلى»: نفس شكل حقل العدد (number بأسهم فوق/تحت).
// الرقم = ترتيب السجل في قائمة الرفع، وأقصى قيمة = عدد السجلات.
// «من» مينفعش يعدي «إلى»؛ لو عداه بيترد ليه.
function uploadRangeGuard() {
  const from = el('upload-from');
  const to = el('upload-to');
  if (!from || !to) return;
  const n = uploadLive().length;
  const num = (input) => {
    const v = input.value.trim();
    if (!v) return null;
    const x = Number(v);
    return Number.isFinite(x) ? Math.trunc(x) : null;
  };
  const setVal = (input, value) => {
    if (input.value !== String(value)) input.value = String(value);
  };
  if (!n) {
    from.value = '';
    to.value = '';
    from.removeAttribute('max');
    to.removeAttribute('max');
    return;
  }
  to.max = String(n);
  let t = num(to);
  if (t !== null && (t < 1 || t > n)) {
    t = Math.min(Math.max(t, 1), n);
    setVal(to, t);
  }
  // «من»: أقصاه قيمة «إلى» (ولو «إلى» فاضي، آخر سجل)
  const fromMax = t !== null ? Math.max(1, t) : n;
  from.max = String(fromMax);
  let f = num(from);
  if (f !== null && (f < 1 || f > fromMax)) {
    f = Math.min(Math.max(f, 1), fromMax);
    setVal(from, f);
  }
}

// بعد تحميل ملف أو تحديث السجل اليومي: المدى بيرجع من 1 لآخر سجل
function uploadResetRange() {
  const n = uploadLive().length;
  el('upload-from').value = n ? '1' : '';
  el('upload-to').value = n ? String(n) : '';
  el('upload-stray').value = '';
}

function uploadStrayNumbers(text) {
  return String(text).split(/[\s,،]+/).filter(Boolean).map((x) => Number(x));
}

function renderUpload() {
  const live = uploadLive();
  el('upload-count').value = String(live.length);
  if (el('upload-pending')) el('upload-pending').textContent = String(live.filter((rec) => statusOf(rec) !== 'مرفوع').length);
  // المدى الافتراضي بيتظبط بس لو مفيش اختيار متفرق شغال
  if (!el('upload-from').value && !el('upload-to').value && !el('upload-stray').value.trim() && live.length) uploadResetRange();
  uploadRangeGuard();
  uploadRenderLog();
  siteFillForm();
  // «الملف المختار»: اسم ملف الجيسون اللي التبويب شغال عليه (فاضي قبل التحميل)
  const pathField = el('upload-file-path');
  if (pathField) pathField.value = upload.loaded ? (upload.fileName || state.recordsPath || '') : '';
  uploadSyncChecks();
  uploadRefreshButtons();
}

function uploadTargets() {
  const live = uploadLive();
  const n = live.length;
  if (!n) return [];
  const stray = el('upload-stray').value.trim();
  const invalid = (nums) => nums.filter((x) => !Number.isInteger(x) || x < 1 || x > n);
  if (stray) {
    const wanted = uploadStrayNumbers(stray);
    const bad = invalid(wanted);
    if (bad.length) {
      toast('يجب أن تكون أرقام السجلات بين 1 و ' + n + ': ' + bad.join('، '), true);
      return [];
    }
    const seen = new Set();
    return wanted.filter((x) => (seen.has(x) ? false : seen.add(x)))
      .map((x) => live[x - 1]).filter(Boolean);
  }
  const from = el('upload-from').value ? Number(el('upload-from').value) : 1;
  const to = el('upload-to').value ? Number(el('upload-to').value) : n;
  const bad = invalid([from, to]);
  if (bad.length) {
    toast('يجب أن يكون المدى بين 1 و ' + n + '.', true);
    return [];
  }
  const lo = Math.min(from, to);
  const hi = Math.max(from, to);
  return live.slice(lo - 1, hi);
}

function uploadEngine() {
  const useApi = el('use-api').checked;
  return { engine: useApi ? 'api' : 'browser', headless: el('run-background').checked, useApi };
}

function uploadSyncChecks() {
  const useApi = el('use-api').checked;
  el('run-background').disabled = useApi;
  if (useApi) el('run-background').checked = false;
}

// خانات حساب الموقع بقت في تبويب الإعدادات
function siteFillForm() {
  const opts = state.options || {};
  if (!el('site-user').value && opts.site_user) el('site-user').value = opts.site_user;
  if (!el('site-pass').value && opts.site_pass) el('site-pass').value = opts.site_pass;
}

function siteCreds() {
  const opts = state.options || {};
  return {
    user: (el('site-user').value || opts.site_user || '').trim(),
    pass: el('site-pass').value || opts.site_pass || '',
  };
}

// حالة الاتصال بالموقع: نص الحالة + زر إلغاء الاتصال
// قسم «حساب الموقع» في الإعدادات: قبل الدخول = خانات الدخول، وبعد الاتصال =
// حالة «متصل» + بيانات الحساب + زرار الخروج.
// «سجّل خروج» = خروج فعلي: البيانات المحفوظة بتفضل مكانها (الخانات تفضل مليانة)،
// بس علامة site_signed_out بتفضل محفوظة، فمفيش دخول تلقائي في الرفع لحد ما يدخل بنفسه.
let siteSignedOut = false;
function setSiteConnected(on) {
  const form = el('site-login-form');
  const box = el('site-connected');
  if (form) form.hidden = !!on;
  if (box) box.hidden = !on;
  if (el('btn-site-logout')) el('btn-site-logout').hidden = !on;
  const name = el('site-account-name');
  if (name) {
    const opts = state.options || {};
    const user = (el('site-user').value || opts.site_user || '').trim();
    name.textContent = user || '—';
  }
  if (el('site-state')) el('site-state').textContent = on ? 'متصل بالموقع.' : 'لم يتم تسجيل الدخول بعد.';
}

// عند فتح التطبيق: بنشوف الجلسة المحفوظة من غير ما نطلب دخول
async function siteSessionCheck() {
  if (demo) return;
  try {
    const r = await tauri.invoke('site_session');
    siteSignedOut = !!(r && r.signed_out);
    setSiteConnected(!!(r && r.connected));
  } catch (err) {
    setSiteConnected(false);
  }
}

// إلغاء الاتصال: بيمسح الجلسة المحفوظة
async function siteLogout() {
  if (demo) return toast('وضع المعاينة: لا يوجد اتصال بالموقع.', true);
  try {
    // بنعلّم الخروج الأول في الخيارات (البيانات نفسها بتفضل)، وبعدها بنمسح الجلسة.
    state.options = Object.assign({}, state.options || {}, { site_signed_out: true });
    await tauri.invoke('save_options', { options: state.options });
    await tauri.invoke('site_logout');
    siteSignedOut = true;
    setSiteConnected(false);
    el('upload-login-state').textContent = '';
    toast('تم تسجيل الخروج. الرفع هيطلب منك تسجيل الدخول تاني.');
  } catch (err) {
    toast('تعذر تسجيل الخروج: ' + err, true);
  }
}

async function siteLogin() {
  const { user, pass } = siteCreds();
  if (!user || !pass) return toast('اكتب اسم المستخدم وكلمة المرور أولًا.', true);
  state.options = Object.assign({}, state.options || {}, { site_user: user, site_pass: pass, site_signed_out: false });
  el('site-state').textContent = 'جارٍ الدخول…';
  if (demo) {
    el('site-state').textContent = 'وضع المعاينة: الدخول يعمل في التطبيق.';
    uploadLog('وضع المعاينة: لا يوجد اتصال بالموقع.', 'dim');
    return;
  }
  try {
    await tauri.invoke('save_options', { options: state.options });
    await tauri.invoke('site_login', { user, pass });
    siteSignedOut = false;
    setSiteConnected(true);
    uploadLog('تم الدخول للموقع.', 'ok');
  } catch (err) {
    el('site-state').textContent = 'الدخول فشل.';
    uploadLog('الدخول فشل: ' + err, 'bad');
    toast('الدخول فشل: ' + err, true);
  }
}

// حساب الموقع: اللي مكتوب في تاب الرفع الأول، وبعده اللي في الإعدادات
function uploadCreds() {
  const opts = state.options || {};
  const u = el('upload-user') ? (el('upload-user').value || '').trim() : '';
  const p = el('upload-pass') ? (el('upload-pass').value || '') : '';
  return {
    user: u || (el('site-user').value || opts.site_user || '').trim(),
    pass: p || el('site-pass').value || opts.site_pass || '',
  };
}

// مفيش تسجيل دخول: بنوقف الرفع كله وبانوري خانات الدخول في تاب الرفع
function uploadNeedLogin() {
  const box = el('upload-login');
  if (!box) return;
  box.hidden = false;
  const { user, pass } = siteCreds();
  if (!el('upload-user').value) el('upload-user').value = user || '';
  if (!el('upload-pass').value) el('upload-pass').value = pass || '';
  el('upload-login-state').textContent = 'لم يتم تسجيل الدخول بعد.';
  if (typeof box.scrollIntoView === 'function') box.scrollIntoView({ block: 'nearest' });
  el('upload-user').focus();
}

async function uploadLogin() {
  const { user, pass } = uploadCreds();
  if (!user || !pass) return toast('اكتب اسم المستخدم وكلمة المرور أولًا.', true);
  state.options = Object.assign({}, state.options || {}, { site_user: user, site_pass: pass, site_signed_out: false });
  el('upload-login-state').textContent = 'جارٍ الدخول…';
  if (demo) {
    el('upload-login-state').textContent = 'وضع المعاينة: الدخول يعمل في التطبيق.';
    return;
  }
  try {
    await tauri.invoke('save_options', { options: state.options });
    await tauri.invoke('site_login', { user, pass });
    siteSignedOut = false;
    el('upload-login-state').textContent = 'متصل بالموقع.';
    setSiteConnected(true);
    el('site-user').value = user;
    el('site-pass').value = pass;
    el('upload-login').hidden = true;
    uploadLog('تم الدخول إلى الموقع — اضغط «بدء الرفع» مرة أخرى.', 'ok');
    toast('تم الدخول. ابدأ الرفع مرة أخرى.');
  } catch (err) {
    el('upload-login-state').textContent = 'الدخول فشل: ' + err;
    uploadLog('الدخول فشل: ' + err, 'bad');
    toast('الدخول فشل: ' + err, true);
  }
}

// كلام الموقع من الرد: رسايل الفلاش (نجاح/تنبيه) لو موجودة
function uploadSiteSaid(res) {
  const det = (res && res.detail) || {};
  const err = det.errors || {};
  const flash = err.flash || {};
  const said = Object.keys(flash).map((k) => String(flash[k] || '').trim()).filter(Boolean);
  return said.join(' | ');
}

// تفاصيل رفض الموقع: اسم الحقل اللي اترفض + نص الصفحة زي ما رجع
function uploadSiteDetail(res, rec) {
  const det = (res && res.detail) || {};
  const fields = Array.isArray(det.rejected_fields) ? det.rejected_fields.filter(Boolean) : [];
  if (fields.length) uploadLog('الحقول التي رفضها الموقع: ' + fields.join(' , '), 'bad');
  const text = det.page_text ? String(det.page_text).trim() : '';
  if (text) uploadLog('نص الصفحة من الموقع: ' + text.slice(0, 200), 'dim');
}

async function uploadStart() {
  if (upload.mode !== 'idle') return;
  const list = uploadTargets();
  if (!list.length) return toast('لا توجد سجلات في المدى المختار.', true);
  const { user, pass } = uploadCreds();
  if (!user || !pass) return toast('اكتب حساب الموقع أولًا.', true);
  // بعد «تسجيل الخروج» مفيش دخول تلقائي بالبيانات المحفوظة: لازم يدخل بنفسه الأول.
  if (siteSignedOut) {
    uploadNeedLogin();
    el('upload-login-state').textContent = 'سجّل الدخول الأول، وبعدها ابدأ الرفع.';
    return toast('سجّل الدخول الأول، وبعدها ابدأ الرفع.', true);
  }
  upload.mode = 'upload';
  upload.running = true;
  upload.stop = false;
  if (!demo) { try { await tauri.invoke('site_cancel', { cancel: false }); } catch (e) { /* ignore */ } }
  uploadRefreshButtons();
  const eng = uploadEngine();
  uploadLog('=== بدء رفع ' + list.length + ' سجل ===');
  uploadLog(eng.useApi ? '(الرفع عن طريق API)' : ('(الرفع عن طريق المتصفح' + (eng.headless ? ' في الخلفية)' : ' ظاهر)')), 'dim');
  let done = 0;
  let ok = 0;
  let bad = 0;
  let stoppedAfter = 0;
  let needLogin = false;
  for (const rec of list) {
    if (upload.stop) {
      uploadLog('توقف بناءً على طلبك عند ' + done + ' من ' + list.length + '.', 'dim');
      break;
    }
    done += 1;
    // رقم السجل في اللوج = ترتيبه في الدفعة (١، ٢، ٣…). مش بنجيبه بالكود بعد
    // الرفع لأن الكود بيتغيّر لكود الموقع في نفس الدورة، فالبحث كان بيرجع ٠.
    const pos = done;
    el('upload-progress').textContent = done + ' من ' + list.length;
    try {
      if (demo) {
        await new Promise((r) => setTimeout(r, 220));
        uploadLog('معاينة: سجل ' + pos + ' (كود ' + rec.code + ') — رُفع.', 'ok');
        ok += 1;
        continue;
      }
      const res = await tauri.invoke('site_upload_one', { record: rec, user, pass, engine: eng.engine, headless: eng.headless, first: done === 1, last: done === list.length });
      if (res && res.ok) {
        // إيقاف جاله بعد ما الحفظ اتبعت: السجل اتبعت للموقع بس الكود ماتقريش.
        // بنسجّله «مرفوع» ونقول الحالة بصراحة بدل ما يبان نجاح عادي.
        if (res.stopped_after_submit) {
          const stopCode = String(rec.code || '').trim();
          state.records = await tauri.invoke('set_status', { code: stopCode, status: 'مرفوع' });
          ok += 1;
          stoppedAfter += 1;
          uploadLog('⏹ سجل ' + pos + ' (كود ' + stopCode + '): اتبعت حفظه للموقع، والإيقاف جاله قبل قراءة كود الموقع — راجع السجل على الموقع.', 'bad');
          continue;
        }
        // الموقع (في مسار المتصفح) بيولّد كوده بنفسه: بنكتبه مكان الكود المحلي
        let code = String(rec.code || '').trim();
        const siteCode = res.site_code ? String(res.site_code).trim() : '';
        if (siteCode && siteCode !== code) {
          try {
            state.records = await tauri.invoke('replace_record_code', { oldCode: code, newCode: siteCode });
            uploadLog('أصبح الكود ' + siteCode + ' كما أنشأه الموقع (كان ' + code + ').', 'dim');
            code = siteCode;
          } catch (e) {
            uploadLog('⚠️ لم يُكتب كود الموقع (' + siteCode + '): ' + e, 'bad');
          }
        } else if (!eng.useApi && !siteCode) {
          uploadLog('⚠️ تعذر تحديد كود الموقع لهذا السجل، وبقي الكود كما هو.', 'dim');
        }
        state.records = await tauri.invoke('set_status', { code, status: 'مرفوع' });
        ok += 1;
        uploadLog('تم رفع سجل ' + pos + ' (كود ' + code + ').', 'ok');
        // اسم مكرر قبل الموقع: الملف بيتكتب جانب الـexe (نفس مجلد البرنامج
        // والمستمع)، وبنقول المسار الحقيقي اللي اتكتب فيه فعلًا.
        const dupLog = res.duplicate_log ? String(res.duplicate_log) : '';
        if (dupLog) {
          uploadLog('اسم مكرر: اتسجل في ' + dupLog, 'dim');
          toast('اسم مكرر (سجل ' + pos + ') اتسجل في: ' + dupLog);
        }
        // كلام الموقع نفسه لو قال حاجة (نجاح/تنبيه) — عشان يبان في السجل
        const said = uploadSiteSaid(res);
        if (said) uploadLog('الموقع قال: ' + said, 'dim');
      } else {
        bad += 1;
        uploadLog('فشل سجل ' + pos + ' (كود ' + rec.code + '): ' + ((res && res.reason) || 'سبب غير معروف'), 'bad');
        uploadSiteDetail(res, rec);
        // الباسورد اترفض؟ نرجّع فورم الدخول في شاشة الحساب
        if (res && /كلمة المرور غير مقبولة/.test(String(res.reason || ''))) setSiteConnected(false);
        // مفيش تسجيل دخول: بنوقف الرفع كله من أول محاولة بدل ما نلف على السجلات
        if (res && res.needs_login) { needLogin = true; break; }
      }
    } catch (err) {
      bad += 1;
      uploadLog('فشل سجل ' + pos + ' (كود ' + rec.code + '): ' + err, 'bad');
    }
  }
  upload.running = false;
  upload.mode = 'idle';
  if (!eng.useApi) {
    try { await tauri.invoke('site_browser_stop'); } catch (e) { /* المتصفح ممكن يكون مقفول */ }
  }
  uploadRefreshButtons();
  if (needLogin) {
    uploadNeedLogin();
    el('upload-progress').textContent = 'متوقف: يتطلب تسجيل الدخول.';
    renderUpload();
    uploadLog('=== توقف الرفع: لا يوجد تسجيل دخول للموقع ===', 'bad');
    return toast('توقف الرفع: سجّل الدخول إلى الموقع من تبويب الرفع ثم ابدأ مرة أخرى.', true);
  }
  el('upload-progress').textContent = 'انتهى: ' + ok + ' ناجح، ' + bad + ' فاشل.' +
    (stoppedAfter ? ' (' + stoppedAfter + ' منهم إيقاف بعد الحفظ)' : '');
  renderUpload();
  uploadLog('=== تم الانتهاء: رُفع ' + ok + ' من ' + list.length + ' ===');
  toast('انتهى الرفع: ' + ok + ' ناجح، ' + bad + ' فاشل.' +
    (stoppedAfter ? ' (' + stoppedAfter + ' إيقاف بعد الحفظ — راجعهم على الموقع)' : ''), bad > 0);
}

function uploadStop() {
  if (upload.mode === 'idle') return toast('لا توجد عملية قيد التشغيل.', true);
  upload.stop = true;
  uploadLog('⏹ تم طلب الإيقاف... هيقف بعد الخطوة الحالية.', 'dim');
  if (tauri) {
    tauri.invoke('site_cancel', { cancel: true }).catch(() => {});
    tauri.invoke('site_browser_stop').catch(() => {});
  }
}

// سطر لوج لكل صف حذف: كود الموقع + أسماء المتبرعين (زي لوج الرفع).
// لو الكود مش متقري، بنكتب رقم الصف الداخلي بدله.
function uploadRowLabel(row) {
  const r = row || {};
  const code = String(r.code || '').trim();
  const names = String(r.names || '').trim();
  const head = code || ('#' + String(r.id || '?'));
  return names ? (head + ' — ' + names) : head;
}

// مفتاح مقارنة للأكواد: بيشيل علامات الاتجاه والمسافات زي norm_code في الكور
function normCodeKey(s) {
  return String(s == null ? '' : s).replace(/[\u200b-\u200f\u2066-\u2069\u061c\s]/g, '').toLowerCase();
}

// سبب فشل الحذف زي ما رجع من الموقع (مثلاً «HTTP 419») + ترجمة قصيرة للحالة
function deleteErrorText(raw) {
  const s = String(raw || '').trim();
  const m = /(\d{3})\s*$/.exec(s);
  const hints = {
    '419': 'توكن الحماية مرفوض من الموقع',
    '403': 'الحساب مش مسموح له بالحذف',
    '404': 'السجل مش موجود على الموقع',
    '405': 'الطريقة مش مقبولة',
    '500': 'خطأ في الموقع',
  };
  const hint = m ? hints[m[1]] : '';
  if (!s) return hint || 'سبب غير معروف';
  return hint ? (s + ' - ' + hint) : s;
}

// السجل اللي اتحذف من الموقع بيرجع «معتمد» في تبويب السجل (مش مرفوع)
async function uploadMarkDeleted(rows) {
  const keys = (rows || []).map((r) => normCodeKey(r && r.code)).filter(Boolean);
  if (!keys.length) return;
  let changed = false;
  for (const key of keys) {
    const rec = (state.records || []).find((r) => normCodeKey(r.code) === key);
    if (!rec) continue;
    if (statusOf(rec) !== 'مرفوع') continue;
    try {
      state.records = await tauri.invoke('set_status', { code: rec.code, status: 'معتمد' });
      changed = true;
    } catch (e) {
      uploadLog('⚠️ الحالة في تبويب السجل مااتغيرتش (' + (rec.code || '') + '): ' + e, 'bad');
    }
  }
  if (changed) renderRecords();
}

async function uploadDelete() {
  // زرار الحذف مش بيوقف العملية — الإيقاف من زرار «إيقاف»
  if (upload.mode !== 'idle') return toast('توجد عملية قيد التشغيل، انتظر انتهاءها أو أوقفها.', true);
  if (demo) return toast('وضع المعاينة: الحذف يعمل في التطبيق.', true);
  // بيحذف السجلات المختارة بس: نفس تحديد «متفرقة» أو «من/إلى».
  // مفيش تحديد (المدى كامل) = كل السجلات اللي على الموقع.
  const list = uploadTargets();
  const picked = list
    .map((r) => ({ rec: r, code: String(r.code || '').trim() }))
    .filter((t) => t.code);
  const all = !uploadRangeCodes().length;
  if (all && !(await appConfirm('لا توجد سجلات مختارة، لذا سيحذف الحذف كل السجلات الموجودة على الموقع. هل تريد المتابعة؟'))) return;
  if (!all && !(await appConfirm('حذف ' + picked.length + ' سجل مختار من الموقع؟ يقارن الحذف كود كل سجل بالكود الموجود على الموقع.'))) return;
  const eng = uploadEngine();
  const { user, pass } = siteCreds();
  if (!user || !pass) return toast('اكتب حساب الموقع أولًا.', true);
  upload.mode = 'delete';
  upload.stop = false;
  uploadRefreshButtons();
  uploadLog(all ? '=== بدء حذف كل سجلات الموقع ===' : ('=== بدء حذف ' + picked.length + ' سجل من الموقع ==='));
  uploadLog(eng.useApi ? '(الحذف عن طريق API)' : ('(الحذف عن طريق المتصفح' + (eng.headless ? ' في الخلفية)' : ' ظاهر)')), 'dim');
  let targets = picked;
  let deleted = 0;
  let failed = 0;
  let missing = 0;
  let pending = 0;
  let stopped = false;
  try {
    if (all) {
      // بنقرا قائمة سجلات الموقع الأول (قراءة بس) عشان نحذف سجل سجل وكل سطر يطلع في وقته
      uploadLog('(بنقرا قائمة سجلات الموقع الأول — قراءة بس)', 'dim');
      const rows = await tauri.invoke('site_rows', { user, pass, engine: eng.engine, headless: eng.headless });
      const siteRows = Array.isArray(rows) ? rows : [];
      targets = siteRows
        .map((r) => {
          const code = String((r && r.code) || '').trim();
          const key = normCodeKey(code);
          const rec = (state.records || []).find((x) => normCodeKey(x.code) === key);
          return { code, rec: rec || { code, names: String((r && r.names) || '') } };
        })
        .filter((t) => t.code);
      if (!targets.length) {
        uploadLog('مفيش سجلات على الموقع — مفيش حاجة تتحذف.', 'dim');
        toast('مفيش سجلات على الموقع.');
        return;
      }
      uploadLog('الموقع فيه ' + targets.length + ' سجل — بنحذفهم واحد ورا واحد.', 'dim');
    }
    // سجل ورا سجل زي الرفع: السطر بيتكتب وحالة السجل بتتغير في نفس اللحظة
    for (let i = 0; i < targets.length; i++) {
      if (upload.stop) { stopped = true; break; }
      const rec = targets[i].rec || { code: targets[i].code };
      const code = targets[i].code;
      el('upload-progress').textContent = (i + 1) + ' من ' + targets.length;
      let res;
      try {
        res = await tauri.invoke('site_delete_codes', { user, pass, engine: eng.engine, headless: eng.headless, codes: [code] });
      } catch (err) {
        failed += 1;
        uploadLog('⚠️ لم تُحذف الذبيحة (كود ' + uploadRowLabel(rec) + '): ' + err, 'bad');
        continue;
      }
      const row = (Array.isArray(res.rows) && res.rows[0]) || null;
      const failRow = (Array.isArray(res.failed_rows) && res.failed_rows[0]) || null;
      const errText = (Array.isArray(res.errors) && res.errors[0]) || '';
      if (Number(res.deleted) > 0) {
        deleted += 1;
        uploadLog('🗑 تم حذف الذبيحة (كود ' + uploadRowLabel(row || rec) + ').', 'ok');
        await uploadMarkDeleted([row || { code }]);
      } else if (Number(res.failed) > 0) {
        failed += 1;
        uploadLog('⚠️ لم تُحذف الذبيحة (كود ' + uploadRowLabel(failRow || rec) + ').', 'bad');
        if (errText) uploadLog('سبب الفشل: ' + deleteErrorText(errText), 'bad');
      } else if (Number(res.missing) > 0) {
        missing += 1;
        uploadLog('⚠️ مش موجود على الموقع: ' + uploadRowLabel(rec), 'bad');
      } else {
        failed += 1;
        uploadLog('⚠️ لم تُحذف الذبيحة (كود ' + uploadRowLabel(rec) + '): سبب غير معروف.', 'bad');
      }
      if (res.stopped) { stopped = true; break; }
    }
    if (!eng.useApi) { try { await tauri.invoke('site_browser_stop'); } catch (e) { /* ignore */ } }
    if (stopped) {
      uploadLog('توقف الحذف بعد ' + arCount(deleted, 'صف واحد', 'صفين', 'صفوف', 'صفًا') + '.', 'dim');
      el('upload-progress').textContent = 'توقف الحذف عند ' + deleted + ' من ' + targets.length + '.';
      toast('توقف الحذف بعد ' + arCount(deleted, 'صف واحد', 'صفين', 'صفوف', 'صفًا') + '.', true);
      return;
    }
    // كل سجل مستهدف لازم يبان في العد: اتحذف أو فشل أو مش موجود أو لسه
    const accounted = deleted + failed + missing + pending;
    if (accounted !== targets.length) {
      uploadLog('⚠️ ' + arCount(targets.length - accounted, 'سجل واحد مش محسوب', 'سجلين مش محسوبين', 'سجلات مش محسوبة', 'سجلًا مش محسوب') + ' في النتيجة.', 'bad');
    }
    const summary = all
      ? ('تم حذف ' + arCount(deleted, 'صف واحد', 'صفين', 'صفوف', 'صفًا') + ' من الموقع.' + (failed ? ' (' + arCount(failed, 'سجل فشل', 'سجلين فشلوا', 'سجلات فشلت', 'سجلًا فشل') + ')' : '') + (missing ? ' (' + arCount(missing, 'كود واحد غير موجود', 'كودان غير موجودين', 'أكواد غير موجودة', 'كودًا غير موجود') + ')' : ''))
      : ('تم حذف ' + deleted + ' من ' + arCount(targets.length, 'سجل واحد', 'سجلين', 'سجلات', 'سجلًا') + '.' + (failed ? ' (' + arCount(failed, 'سجل فشل', 'سجلين فشلوا', 'سجلات فشلت', 'سجلًا فشل') + ')' : '') + (missing ? ' (' + arCount(missing, 'كود واحد غير موجود', 'كودان غير موجودين', 'أكواد غير موجودة', 'كودًا غير موجود') + ')' : ''));
    uploadLog(summary, 'ok');
    el('upload-progress').textContent = all
      ? ('تم حذف ' + deleted + ' من الموقع.')
      : ('تم حذف ' + deleted + ' من ' + targets.length + '.');
    toast(all
      ? ('تم حذف ' + arCount(deleted, 'صف واحد', 'صفين', 'صفوف', 'صفًا') + ' من الموقع.')
      : ('تم حذف ' + deleted + ' من ' + arCount(targets.length, 'سجل واحد', 'سجلين', 'سجلات', 'سجلًا') + '.' + (missing ? ' (' + arCount(missing, 'كود واحد غير موجود', 'كودان غير موجودين', 'أكواد غير موجودة', 'كودًا غير موجود') + ')' : '')));
  } catch (err) {
    uploadLog('الحذف فشل: ' + err, 'bad');
    toast('الحذف فشل: ' + err, true);
  } finally {
    upload.mode = 'idle';
    upload.stop = false;
    uploadRefreshButtons();
    renderRecords();
    renderUpload();
  }
}

// أكواد السجلات اللي في المدى المختار (من/إلى أو المتفرقة).
// مفيش اختيار خالص = فاضية، وده معناه كل اليوم زي الأول.
function uploadRangeCodes() {
  const codes = () => uploadTargets().map((rec) => String(rec.code || '').trim()).filter(Boolean);
  if (el('upload-stray').value.trim()) return codes();
  const live = uploadLive();
  const n = live.length;
  const from = el('upload-from').value ? Number(el('upload-from').value) : 1;
  const to = el('upload-to').value ? Number(el('upload-to').value) : n;
  // المدى كامل (من 1 لآخر سجل) = كل اليوم، زي سلوك الزر القديم
  if (from === 1 && to === n) return [];
  return codes();
}

// «تحميل PDF»: بنجيب ملف الطباعة بتاع الموقع نفسه (صفحة المعاينة) ونحفظه
async function uploadDownloadPdf() {
  if (upload.mode !== 'idle') return toast('توجد عملية قيد التشغيل، انتظر انتهاءها أو أوقفها.', true);
  if (demo) {
    uploadLog('وضع المعاينة: تحميل PDF يعمل في التطبيق.', 'dim');
    return toast('وضع المعاينة: تحميل PDF يعمل في التطبيق.', true);
  }
  const { user, pass } = uploadCreds();
  if (!user || !pass) return toast('اكتب حساب الموقع أولًا.', true);
  upload.mode = 'print';
  uploadRefreshButtons();
  const eng = uploadEngine();
  uploadLog('=== بدء تحميل ملف الطباعة من الموقع ===');
  uploadLog('(ستفتح صفحة الذبائح في المتصفح — وسترى المعاينة بنفسك)', 'dim');
  try {
    const codes = uploadRangeCodes();
    uploadLog(codes.length
      ? '(سيتم تعليم صفوف المدى المختار فقط على الموقع: ' + codes.length + ')'
      : '(لا يوجد مدى: سيتم تعليم «تحديد الكل» لذبائح اليوم على الموقع)', 'dim');
    const res = await tauri.invoke('site_print_download', { user, pass, headless: eng.headless, codes });
    uploadLog('✅ تم حفظ الملف: ' + res.path + ' (' + res.count + ' ذبيحة)', 'ok');
    toast('تم حفظ ملف الطباعة.');
  } catch (err) {
    uploadLog('تحميل ملف الطباعة فشل: ' + err, 'bad');
    toast('تحميل ملف الطباعة فشل: ' + err, true);
  } finally {
    upload.mode = 'idle';
    uploadRefreshButtons();
  }
}

// «إنشاء PDF»: بيبني ملف PDF من السجلات المختارة (من/إلى أو المتفرقة)
async function uploadCreatePdf() {
  if (upload.mode !== 'idle') return toast('توجد عملية قيد التشغيل، انتظر انتهاءها أو أوقفها.', true);
  const list = uploadTargets();
  if (!list.length) return toast('لا توجد سجلات في المدى المختار.', true);
  if (demo) {
    uploadLog('وضع المعاينة: إنشاء PDF يعمل في التطبيق.', 'dim');
    return toast('وضع المعاينة: إنشاء PDF يعمل في التطبيق.', true);
  }
  upload.mode = 'pdf';
  upload.stop = false;
  if (!demo) { try { await tauri.invoke('site_cancel', { cancel: false }); } catch (e) { /* ignore */ } }
  uploadRefreshButtons();
  uploadLog('=== بدء إنشاء PDF (' + list.length + ' سجل) ===');
  try {
    const path = await tauri.invoke('print_pdf', { records: list });
    uploadLog('✅ تم إنشاء ملف PDF: ' + path, 'ok');
    toast('تم إنشاء ملف PDF.');
  } catch (err) {
    uploadLog('إنشاء PDF فشل: ' + err, 'bad');
    toast('إنشاء PDF فشل: ' + err, true);
  } finally {
    upload.mode = 'idle';
    uploadRefreshButtons();
  }
}

async function uploadChooseFile() {
  el('upload-file').click();
}

async function uploadFilePicked(file) {
  upload.fileName = file.name;
  upload.loaded = true;
  el('upload-file-path').value = file.name;
  const text = await file.text();
  if (demo) {
    uploadLog('معاينة: الملف ' + file.name + ' اتقرأ (' + text.length + ' حرف).', 'dim');
    return;
  }
  try {
    const res = await tauri.invoke('import_records', { text });
    state.records = res.records;
    renderUpload();
    uploadResetRange();
    uploadRangeGuard();
    uploadLog('استوردت ' + res.added + ' سجل من ' + file.name + ' — المدى اتظبط من 1 لـ ' + uploadLive().length + '.', 'ok');
  } catch (err) {
    uploadLog('الاستيراد فشل: ' + err, 'bad');
    toast('الاستيراد فشل: ' + err, true);
  }
}

async function uploadToday() {
  // «سجل اليوم» = ملف السجلات اللي التطبيق بيكتب فيه، فبينكتب مساره في خانة الملف.
  // ده الوقت الوحيد (مع اختيار ملف أو نقل اختيار من تبويب السجل) اللي بيتحمّل فيه التبويب.
  upload.fileName = '';
  upload.loaded = true;
  if (demo) {
    el('upload-file-path').value = '(وضع المعاينة) records.json';
    uploadLog('معاينة: سجل اليوم يحتوي على ' + arCount(uploadLive().length, 'سجل واحد', 'سجلين', 'سجلات', 'سجلًا') + '.', 'dim');
    renderUpload();
    return;
  }
  state.records = await tauri.invoke('list_records');
  try {
    const info = await tauri.invoke('app_info');
    if (info && info.records_path) {
      state.recordsPath = info.records_path;
      el('upload-file-path').value = info.records_path;
    }
  } catch (err) {
    // المسار للعرض بس — مش حرج
  }
  renderUpload();
  uploadResetRange();
  uploadRangeGuard();
  uploadLog('سجل اليوم: ' + uploadLive().length + ' سجل — المدى من 1 لـ ' + uploadLive().length + '.', 'dim');
}

// ---------- استماع ----------
let listenBound = false;

function listenStatusText(st) {
  if (st.status === 'connected' || st.status === 'listening') return 'متصل';
  if (st.status === 'connecting') return 'جارٍ تجهيز الاتصال…';
  if (st.status === 'logged_out') return 'مسجّل خروج';
  return 'غير متصل';
}

// ---------- وكيل الباتش (تبويب الاستماع) ----------
// الاختيار بيتحفظ في نفس ملف الخيارات (batch_agent / batch_coop) وبيوصل للكور
// مع التحليل، فالسجل اللي مالهوش ترويسة بياخدها كأنها مكتوبة في الرسالة.
function agentDefaultCoop(name) {
  const st = agentSettingsAll()[name] || {};
  return String(st.default_coop || '').trim();
}

// اختيار «بالتعاون مع» اليدوي: null = مفيش اختيار (افتراضي الوكيل)،
// "" = المستخدم اختار «— من غير —» بنفسه، وأي نص = اختياره.
let batchCoopOverride = null;

function batchAgentName() {
  return String((state.options || {}).batch_agent || '');
}

function batchCoopValue() {
  if (batchCoopOverride !== null) return batchCoopOverride;
  const agent = batchAgentName();
  return agent ? agentDefaultCoop(agent) : '';
}

function renderBatchAgentSelect() {
  const sel = el('listen-batch-agent');
  if (!sel) return;
  const opts = state.options || {};
  const opt = (n) => '<option value="' + escapeHtml(n) + '">' + escapeHtml(n) + '</option>';
  const dhabaih = optionList(KEY_DHABAIH);
  const adahi = optionList(KEY_ADAHI);
  let html = '<option value="">— من غير وكيل —</option>';
  if (dhabaih.length) html += '<optgroup label="وكلاء الذبائح">' + dhabaih.map(opt).join('') + '</optgroup>';
  if (adahi.length) html += '<optgroup label="وكلاء الأضاحي">' + adahi.map(opt).join('') + '</optgroup>';
  sel.innerHTML = html;
  const agent = String(opts.batch_agent || '');
  sel.value = agent;
  if (sel.value !== agent) sel.value = '';
  const coopSel = el('listen-batch-coop');
  if (!coopSel) return;
  coopSel.innerHTML = '<option value="">— من غير —</option>' + optionList(KEY_COOPS).map(opt).join('');
  const coop = batchCoopValue();
  coopSel.value = coop;
  if (coopSel.value !== coop) coopSel.value = '';
  buildBatchAgentCombo();
}

// قائمة «اختر وكيل»: قائمة مخصصة بدل قائمة المتصفح — 12 وكيل على الأكثر والباقي
// بيتسكرول. الـ<select> الحقيقي بيفضل في الصفحة (مخفي) وكل الكود القديم بيقرا
// منه ويكتب فيه زي ما هو، فمفيش أي منطق اتغيّر.
const AGENT_COMBO_MAX = 12;    // أقصى عدد وكلاء ظاهرين قبل السكرول
const AGENT_COMBO_ROW = 36;    // ارتفاع سطر الوكيل (px) — لازم يطابق CSS
const AGENT_COMBO_GRP = 24;    // ارتفاع عنوان المجموعة (px) — لازم يطابق CSS

function buildBatchAgentCombo() {
  const sel = el('listen-batch-agent');
  const panel = el('panel-batch-agent');
  if (!sel || !panel) return;
  panel.innerHTML = '';
  let groups = 0;
  const addItem = (value, text) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'combo-item' + (sel.value === value ? ' sel' : '');
    b.dataset.value = value;
    b.setAttribute('role', 'option');
    b.textContent = text;
    panel.appendChild(b);
  };
  for (const child of Array.from(sel.children)) {
    if (child.tagName === 'OPTGROUP') {
      groups += 1;
      const h = document.createElement('div');
      h.className = 'combo-group';
      h.textContent = child.label || '';
      panel.appendChild(h);
      for (const o of Array.from(child.children)) addItem(o.value, o.textContent);
    } else if (child.tagName === 'OPTION') {
      addItem(child.value, child.textContent);
    }
  }
  // سقف القائمة: 12 وكيل + عناوين المجموعات + 8px حشو (عشان ما يبانش سطر مقطوع)
  const cap = AGENT_COMBO_MAX * AGENT_COMBO_ROW + groups * AGENT_COMBO_GRP + 8;
  panel.dataset.cap = String(cap);
  panel.style.maxHeight = cap + 'px';
  syncBatchAgentLabel();
}

function syncBatchAgentLabel() {
  const sel = el('listen-batch-agent');
  const lbl = el('batch-agent-label');
  if (!sel || !lbl) return;
  const picked = sel.selectedOptions && sel.selectedOptions[0];
  lbl.textContent = picked ? picked.textContent : '— من غير وكيل —';
  const panel = el('panel-batch-agent');
  if (panel) {
    for (const b of panel.querySelectorAll('.combo-item')) {
      b.classList.toggle('sel', b.dataset.value === sel.value);
    }
  }
}

function closeBatchAgentCombo() {
  const panel = el('panel-batch-agent');
  const btn = el('btn-batch-agent');
  if (panel) panel.hidden = true;
  if (btn) btn.setAttribute('aria-expanded', 'false');
}

async function saveBatchChoice(agent, coop) {
  state.options = state.options || {};
  state.options.batch_agent = agent;
  // موجود في الخيارات = اختيار المستخدم بنفسه (حتى لو فاضي = بدون تعاون).
  // مش موجود = الكور ياخد افتراضي الوكيل.
  if (coop === null) delete state.options.batch_coop;
  else state.options.batch_coop = coop;
  batchCoopOverride = coop;
  renderBatchAgentSelect();
  if (!demo) await tauri.invoke('save_options', { options: state.options });
}

function renderListenGroups() {
  const sel = el('listen-group-select');
  const current = sel.value;
  const groups = state.listen.groups || [];
  sel.innerHTML = '<option value="">— اختر مجموعة —</option>' + groups.map((g) =>
    '<option value="' + escapeHtml(g.id) + '">' + escapeHtml(g.name) + '</option>').join('');
  if (current) sel.value = current;
  if (!sel.value) {
    const saved = savedGroup();
    if (saved) {
      const pick = groups.find((g) => g.id === saved.id) || groups.find((g) => g.name && g.name === saved.name);
      if (pick) sel.value = pick.id;
    }
  }
  renderListen();
}

// طابع وقت بشكل ملف تصدير واتس اب: 2026-12-09 17:04:45 -> 2026-12-09, 5:04:45 PM
function exportStamp(t) {
  const s = String(t || '').trim();
  const m = s.match(/^(\d{4}-\d{2}-\d{2})[ T](\d{2}):(\d{2}):(\d{2})$/);
  if (!m) return s;
  const h24 = Number(m[2]);
  const h12 = h24 % 12 === 0 ? 12 : h24 % 12;
  return m[1] + ', ' + h12 + ':' + m[3] + ':' + m[4] + ' ' + (h24 >= 12 ? 'PM' : 'AM');
}

// وضع «تهيئة» + الاستماع شغال: كل رسالة واردة بتتحط في كارت «النص» في تبويب تهيئة
// لحظة وصولها بنفس شكل سطر ملف التصدير: [التاريخ, الوقت] المرسل: النص
// (النص زي ما هو، من غير أي فاصل أو سطر زيادة بين الرسايل)
function listenAppendToSetup(m) {
  const box = el('setup-text');
  if (!box) return;
  const raw = String((m && m.text) != null ? m.text : '');
  if (!raw.trim()) return;
  setupResync();                       // نزامن مكان السطور مع أي تعديل يدوي قبل الإضافة
  const who = String((m && (m.name || m.number)) || '').trim();
  const line = '[' + exportStamp(m && m.time) + '] ' + (who ? who + ': ' : '') + raw;
  const cur = String(box.value || '').replace(/\s+$/, '');
  const start = cur ? cur.length + 1 : 0;
  box.value = cur ? cur + '\n' + line : line;
  const st = state.listen;
  if (!Array.isArray(st.setupLines)) st.setupLines = [];
  // بنفتكر مكان السطر (بدايته وطوله) مربوط بالـ id بتاع الرسالة، مش نصه
  st.setupLines.push({ id: String((m && m.id) || ''), start: start, len: line.length });
  if (st.setupLines.length > 500) st.setupLines.shift();
  st.setupLast = box.value;
}

// تعديل المستخدم بإيده في الخانة بيغيّر أطوال النص، فبنزحزح مكان كل سطر
// على الأساس أول/آخر حرف اتغيّر — كده التتبّع بالـ id والمكان، مش بالنص
function setupResync() {
  const st = state.listen;
  const box = el('setup-text');
  if (!box) return;
  const next = String(box.value || '');
  const prev = typeof st.setupLast === 'string' ? st.setupLast : next;
  st.setupLast = next;
  if (!Array.isArray(st.setupLines) || !st.setupLines.length || prev === next) return;
  const minLen = Math.min(prev.length, next.length);
  let p = 0;
  while (p < minLen && prev[p] === next[p]) p += 1;
  let tail = 0;
  while (tail < minLen - p && prev[prev.length - 1 - tail] === next[next.length - 1 - tail]) tail += 1;
  const oldEnd = prev.length - tail;
  const delta = next.length - prev.length;
  const insLen = (next.length - tail) - p;
  // الإضافة/الحذف بالظبط عند أول السطر بتحرّكه، وعند آخر السطر بتتحسب جوّاه
  const mapStart = (x) => (x < p ? x : (x >= oldEnd ? x + delta : p));
  const mapEnd = (x) => (x < p ? x : (x >= oldEnd ? x + delta : p + insLen));
  st.setupLines = st.setupLines.map((e) => {
    const at = mapStart(e.start);
    return { id: e.id, start: at, len: Math.max(0, mapEnd(e.start + e.len) - at) };
  });
}

// ردّ على رسالة في الجروب نصه «حذف»: بنشيل بلوكها من كارت النص في تبويب «تهيئة»
// بالمكان المسجّل بتاعها (حتى لو المستخدم عدّل نصها بإيده).
function setupDropLine(id) {
  const key = String(id || '');
  const box = el('setup-text');
  const st = state.listen;
  if (!key || !box || !Array.isArray(st.setupLines)) return false;
  setupResync();
  let idx = -1;
  for (let i = st.setupLines.length - 1; i >= 0; i--) {
    if (st.setupLines[i].id === key) { idx = i; break; }
  }
  if (idx === -1) return false;
  const entry = st.setupLines[idx];
  st.setupLines.splice(idx, 1);
  const value = String(box.value || '');
  let start = Math.max(0, Math.min(entry.start, value.length));
  let end = Math.max(start, Math.min(entry.start + entry.len, value.length));
  if (start > 0 && value[start - 1] === '\n') start -= 1;
  else if (value[end] === '\n') end += 1;
  box.value = value.slice(0, start) + value.slice(end);
  const cut = end - start;
  st.setupLines = st.setupLines.map((e) => (e.start > end ? { id: e.id, start: e.start - cut, len: e.len } : e));
  st.setupLast = box.value;
  return true;
}

// تصفير تتبّع سطور الاستماع (مسح الخانة أو تحميل ملف أو حفظ السجلات)
function setupResetTracking() {
  const st = state.listen;
  st.setupLines = [];
  const box = el('setup-text');
  st.setupLast = box ? String(box.value || '') : '';
}

// نفس سلوك سكريبت البايثون: الرسالة المترد عليها بتتشال من البرنامج (من قايمة
// الاستماع/كروت الاعتماد اللي لسه ماتعمدتش) وبيتسجل إنها اتستبعدت.
function listenRemoveMessage(id) {
  const key = String(id || '');
  if (!key) return false;
  const st = state.listen;
  const hit = st.feed.filter((m) => m && String(m.id || '') === key).length;
  if (hit) {
    st.feed = st.feed.filter((m) => !(m && String(m.id || '') === key));
    if (state.view === 'approve') renderApprove();
  }
  const lineGone = setupDropLine(key);
  st.excluded.push({ id: key, at: new Date().toISOString(), feed: hit, line: lineGone });
  if (hit || lineGone) toast('تمت إزالة رسالة بأمر «حذف».');
  return hit > 0 || lineGone;
}

// فتح تبويب «استماع»: بنشغّل المستمع بهدوء مرة واحدة في عمر التطبيق، ونقرا منه
// حالة الجلسة. سارية = الشاشة الكاملة على «متوقف»، مش سارية = شاشة الكود.
async function listenQuietCheck() {
  const st = state.listen;
  if (demo || st.checked || st.running) return;
  if (st.supported === false) return;
  if (!st.installed) return;
  st.checked = true;
  // مش عارفين الجلسة: بنوري «بيتصل…» على شاشة الكود لحد ما المستمع يرد
  if (!st.linked) { st.status = 'connecting'; st.awaitQr = true; renderListen(); }
  try {
    await tauri.invoke('listen_connect');
  } catch (err) {
    st.awaitQr = false;
    st.status = 'offline';
    renderListen();
  }
}

async function refreshListenerState() {
  if (demo) {
    state.listen.installed = true;
    return;
  }
  try {
    const info = await tauri.invoke('listener_state');
    state.listen.installed = !!info.installed;
    state.listen.supported = info.supported !== false;
    if (info.file_name) state.listen.fileName = info.file_name;
  } catch (err) {
    console.error(err);
  }
  renderListen();
}

async function installListener(path) {
  if (!path) return;
  if (demo) return toast('وضع المعاينة: التثبيت يعمل داخل التطبيق على ويندوز.', true);
  try {
    await tauri.invoke('install_listener', { path });
    state.listen.installed = true;
    renderListen();
    toast('تم تثبيت مكوّن الاستماع.');
  } catch (err) {
    toast('تعذر تثبيت المستمع: ' + err, true);
  }
}

// المجموعة المختارة بتتحفظ في ملف الخيارات (lists.json، مفتاح listen_group) وبتبقى هي الافتراضية
function savedGroup() {
  const g = state.options && state.options.listen_group;
  if (!g || typeof g !== 'object') return null;
  const id = String(g.id || '');
  return id ? { id, name: String(g.name || '') } : null;
}

async function rememberGroup(id, name) {
  const st = state.listen;
  st.groupId = id || '';
  st.groupName = name || '';
  if (demo) return;
  const options = Object.assign({}, state.options || {}, {
    listen_group: id ? { id: id, name: name || '' } : null,
  });
  state.options = options;
  try {
    await tauri.invoke('save_options', { options });
  } catch (err) {
    console.error(err);
  }
}

// بعد الاتصال: بنختار المجموعة المحفوظة في القايمة وبس — مفيش بدء استماع تلقائي.
// الاتصال لوحده مش إذن بالاستماع: الاستماع بيبدأ بضغطة «بدء الاستماع» بس
// (قبل كده كان بيبعت المجموعة للمستمع لوحده، فيبدأ يسمع والشيب يقول
// «جاري الاستماع» من غير ما حد يدوس بدء).
function resumeSavedGroup() {
  const st = state.listen;
  const saved = savedGroup();
  if (!saved) return;
  st.groupId = saved.id;
  st.groupName = saved.name;
  const sel = el('listen-group-select');
  if (sel && !sel.value) {
    const pick = (st.groups || []).find((g) => g.id === saved.id)
      || (st.groups || []).find((g) => g.name && g.name === saved.name);
    if (pick) sel.value = pick.id;
  }
  renderListen();
}

// بدء الاستماع فعليًا: بنبعت المجموعة للمستمع، والشيب بيبقى «جاري الاستماع» فورًا
// من غير ما نستنى رده (ولو رفض بيرجع زي ما كان).
async function listenStartNow(group) {
  const st = state.listen;
  const g = String(group || '').trim();
  if (!g) { toast('اختر المجموعة أولًا.', true); return false; }
  const before = st.status;
  st.status = 'listening';
  st.pendingStart = true;
  st.stopped = false;
  st.paused = false;
  st.mode = 'approve';                 // الوضع بيفضل على «اعتماد»
  renderListen();
  try {
    await tauri.invoke('listen_set_group', { group: g });
    st.groupSent = true;
    const picked = (st.groups || []).find((x) => x.id === g);
    await rememberGroup(g, picked ? picked.name : '');
    renderListen();
    toast('المستمع يعمل على المجموعة.');
    return true;
  } catch (err) {
    st.pendingStart = false;
    st.status = before;
    st.groupSent = false;
    renderListen();
    toast('تعذر بدء الاستماع: ' + err, true);
    return false;
  }
}

function renderListen() {
  renderBatchAgentSelect();
  const st = state.listen;
  // لينكس: مكوّن الاستماع مبني لويندوز بس — بنخفي شاشة الكود/الزرار كلها ونعرض شرح بس
  const supported = st.supported !== false;
  const unsupportedBox = el('listen-unsupported');
  if (unsupportedBox) unsupportedBox.hidden = supported;
  if (!supported) {
    el('listen-offline').hidden = true;
    el('listen-online').hidden = true;
    el('listen-install').hidden = true;
    return;
  }
  // صندوق التثبيت: اسم الملف الصح للنظام (donor_listener على لينكس، .exe على ويندوز)
  const drop = el('listen-drop');
  if (drop) drop.textContent = 'اسحب ملف ' + st.fileName + ' هنا';
  const installHint = el('listen-install-hint');
  if (installHint) {
    installHint.textContent =
      'مكوّن الاستماع غير مثبَّت على الجهاز. نزّل ملف ' + st.fileName +
      ' وحطه جنب التطبيق أو في مجلد بياناته، أو اسحبه هنا مرة واحدة.';
  }
  const online = st.status === 'connected' || st.status === 'listening';
  const listening = st.status === 'listening';
  const stopped = !!st.stopped;
  // قاعدة الظهور: الشاشة الكاملة (الشيب + المجموعة + الأزرار + السجل) مالهاش لازمة
  // قبل الربط. مش مربوط (أو المكوّن مش متثبت) = شاشة الكود بس. مربوط = الشاشة الكاملة.
  const linked = !!st.linked && !st.loggedOut && !st.qr;
  const qrMode = !st.installed || !linked;
  el('listen-offline').hidden = !qrMode;
  el('listen-online').hidden = qrMode;
  el('listen-install').hidden = st.installed;
  // مفيش مربع كود فاضي: المربع بيظهر بس لما يبقى فيه كود فعلي
  const hasQr = !!st.qr;
  // كود الربط بالرقم: بياخد مكان الكود وخانة الرقم لحد ما يتم الربط أو يرجع للـ QR
  const pairCode = st.pairCode || '';
  const pairing = !!pairCode;
  el('listen-qr-box').hidden = !hasQr || pairing;
  const qr = el('listen-qr');
  if (hasQr) { qr.src = st.qr; qr.hidden = false; } else { qr.hidden = true; qr.removeAttribute('src'); }
  // خانة الرقم بتظهر مع الكود بس (يعني بعد ما الاتصال يجهز ويبقى فيه QR فعلي)
  const showPairForm = hasQr && !pairing && st.installed;
  el('listen-pair-or').hidden = !showPairForm;
  el('listen-pair-form').hidden = !showPairForm;
  el('listen-pair-note').hidden = !showPairForm;
  const pairBtn = el('btn-listen-pair');
  if (pairBtn) pairBtn.disabled = !!st.pairBusy;
  el('listen-pair-code').hidden = !pairing;
  if (pairing) {
    el('listen-pair-value').textContent = pairCode;
    const meta = el('listen-pair-meta');
    meta.textContent = 'الكود صالح لدقيقتين تقريبًا';
    if (st.pairPhone) {
      meta.appendChild(document.createTextNode(' · الرقم '));
      const num = document.createElement('b');
      num.dir = 'ltr';
      num.textContent = '+' + st.pairPhone;
      meta.appendChild(num);
    }
  }
  const connectBtn = el('btn-listen-connect');
  const connecting = st.status === 'connecting';
  // بنجهّز كود جديد (بعد تسجيل الخروج أو أول ما التبويب يفتح): مفيش زرار خالص،
  // بنقول للمستخدم إننا بنجهّز الكود لحد ما الكود يوصل.
  const awaitingQr = !!st.awaitQr && !hasQr && !pairing;
  if (connectBtn) {
    // زرار البدء بيختفي بعد ما الاتصال يقوم (الكود ظهر) أو بنبقى بنربط برقم
    connectBtn.hidden = !st.installed || hasQr || pairing || awaitingQr;
    connectBtn.disabled = connecting;
    connectBtn.textContent = connecting ? 'جارٍ تجهيز الاتصال…' : 'ربط واتساب';
  }
  // زرار «كود جديد»: بيظهر مع الكود بس (مش وهو بيجهّز كود، ومش في الربط بالرقم)
  const qrRefreshBtn = el('btn-listen-qr-refresh');
  if (qrRefreshBtn) {
    qrRefreshBtn.hidden = !hasQr || pairing || awaitingQr;
    qrRefreshBtn.disabled = !!st.qrRefreshing;
  }
  const offChip = el('listen-offline-status');
  // «غير متصل» مع الكود (حالة تسجيل الخروج)، و«بيتصل…» بس وهو لسه بيجهّز
  if (offChip) {
    // إحنا بنجهّز كود جديد: الشيب يقول «بيتصل…» مش «غير متصل» (مفيش شاشة فاضية في النص)
    offChip.textContent = awaitingQr
      ? 'جارٍ الاتصال…'
      : (pairing ? 'بانتظار الكود' : (connecting && !hasQr ? 'جارٍ الاتصال…' : 'غير متصل'));
  }
  const hint = el('listen-logout-hint');
  if (hint) hint.hidden = hasQr || !st.installed || awaitingQr;
  const prep = el('listen-prep');
  if (prep) prep.hidden = !(awaitingQr && st.installed);
  const sel = el('listen-group-select');
  // المجموعة بتتقفل طول ما الاستماع شغال أو متوقف مؤقتًا، وبترجع تتفتح لما
  // الاستماع يقف خالص (idle/stopped) — عشان المستخدم ما يغيّرش الجروب في النص.
  sel.disabled = !(st.groups || []).length || listening || !!st.paused;
  // نص زر البدء بيتغيّر بحسب الحالة: قبل الربط «ربط واتساب»، وبعده «بدء الاستماع»
  // «شغال» = بيسمع فعلًا، أو لسه بيبدأ (ضغط المستخدم دلوقتي) — الزر بيفضل مليان ومقفول
  const startBtn = el('btn-listen-start');
  const active = listening || !!st.pendingStart;
  // شغال بيسمع أو متوقف مؤقتًا: تسجيل الخروج ومفتاح اعتماد/تهيئة مقفولين،
  // والوضع بيفضل على «اعتماد»
  const locked = listening || !!st.paused;
  const signoutBtn = el('btn-listen-signout');
  if (signoutBtn) signoutBtn.disabled = locked;
  startBtn.textContent = linked ? 'بدء الاستماع' : 'ربط واتساب';
  startBtn.classList.toggle('listening', active);
  // قبل الربط مش محتاج مجموعة (ضغطته بتبدأ الربط)، وبعد الربط لازم يختار مجموعة
  startBtn.disabled = active || (linked && !sel.value);
  startBtn.setAttribute('aria-busy', active ? 'true' : 'false');
  el('btn-listen-pause').disabled = !listening;
  el('btn-listen-logout').disabled = !st.running && !online;
  const chip = el('listen-status');
  if (chip) {
    const connecting = st.status === 'connecting';
    // «متوقف» أحمر في الحالتين: بعد ما الكود يتمسح (مربوط وواقف)، وبعد «إيقاف نهائي».
    // أخضر = بيسمع أو متصل، أصفر = لسه بيتصل / مش مربوط.
    chip.textContent = listening
      ? 'جارٍ الاستماع'
      : (connecting ? 'جارٍ الاتصال…'
        : (st.paused ? 'متوقف مؤقتًا' : (stopped ? 'متوقف' : (linked ? 'متصل' : 'غير متصل'))));
    // نفس شكل الشيب في كل الحالات، اللي بيتغيّر اللون: أخضر بيسمع/متصل،
    // برتقالي لسه بيتصل أو متوقف مؤقتًا، أحمر متوقف نهائي.
    const chipKind = listening || (!connecting && !st.paused && !stopped && linked)
      ? 'approved'
      : (st.paused ? 'paused' : (stopped ? 'deleted' : 'review'));
    chip.className = 'status ' + chipKind;
  }
  // سجل الاستماع: نفس سجل الرفع، وبيفضل ظاهر وقت الإيقاف المؤقت زي ما هو
  const listenLog = el('listen-log-wrap');
  if (listenLog) listenLog.hidden = !(listening || st.paused);
  if (locked && st.mode !== 'approve') st.mode = 'approve';
  // توجل «اعتماد / تهيئة»: القيمة = اسم التبويب النشط، والزرار بتاع التبويب
  // النشط enabled (شغال) والتاني disabled (واقف)
  const activeMode = state.view === 'setup' ? 'clean' : 'approve';
  if (st.mode !== activeMode) st.mode = activeMode;
  document.querySelectorAll('#listen-modes .pill').forEach((b) => {
    b.classList.toggle('active', b.dataset.mode === st.mode);
    b.disabled = b.dataset.mode !== activeMode;
  });
}

function listenPayload(p) {
  const st = state.listen;
  if (!p || !p.ev) return;
  if (p.ev === 'qr') {
    // كود جديد = مفيش جلسة سارية، فبنرجع لشاشة الكود
    st.qr = p.png ? 'data:image/png;base64,' + p.png : '';
    st.awaitQr = false;                   // الكود وصل
    st.qrRefreshing = false;              // كود جديد وصل (ولو كان بضغطة «كود جديد»)
    st.status = 'connecting';
    st.stopped = false;
    st.paused = false;
    st.linked = false;
    st.pairCode = '';
  } else if (p.ev === 'pair_code') {
    // المستمع رجّع كود 8 خانات: بيتعرض بدل الكود، والمستخدم بيكتبه على الموبايل
    st.pairCode = p.code || '';
    if (p.phone) st.pairPhone = String(p.phone);
    st.pairBusy = false;
    st.status = 'connecting';
  } else if (p.ev === 'pair_error') {
    st.pairBusy = false;
    toast(p.message || 'تعذر الربط بالرقم', true);
  } else if (p.ev === 'status') {
    // أي حالة جاية من المستمع بتبقى هي الحقيقة، وبتلغي انتظار الضغط
    st.pendingStart = false;
    st.stopped = false;
    st.paused = false;
    // الدخول بيتحدد بالحالة الجاية من المستمع: مسجّل دخول لحد ما يعمل logout
    if (p.state === 'connected' || p.state === 'listening' || p.state === 'paused') { st.loggedOut = false; st.awaitQr = false; }
    if (p.state === 'logged_out') st.loggedOut = true;
    if (p.state === 'connected') {
      st.linked = true;
      st.running = true;
      st.qr = '';
      st.pairCode = '';
      st.pairPhone = '';
      st.pairBusy = false;
      st.groupSent = false;
      if (!demo) tauri.invoke('listen_groups').catch(() => {});
      if (st.startAfterConnect) {
        // المستخدم داس «بدء الاستماع» والمستمع كان مقفول: نكمّل استماع على طول
        st.startAfterConnect = false;
        st.status = 'connected';
        const want = (el('listen-group-select').value || (savedGroup() || {}).id || '').trim();
        if (want) listenStartNow(want);
        else { st.status = 'offline'; st.stopped = true; }
      } else {
        // الربط تم (أو رجع بعد قطة): الشاشة الكاملة على «متوقف» أحمر، والاستماع واقف
        // لحد ما يدوس «بدء الاستماع».
        st.status = 'offline';
        st.stopped = true;
      }
    } else if (p.state === 'listening') {
      st.linked = true;
      st.status = 'listening';
      st.running = true;
      st.stopped = false;
      st.qr = '';
      st.pairCode = '';
    } else if (p.state === 'paused') {
      st.linked = true;
      st.running = true;
      st.status = 'connected';
      st.paused = true;
    } else if (p.state === 'logged_out') {
      st.linked = false;
      st.status = 'logged_out';
      st.qr = '';
      st.pairCode = '';
      st.pairPhone = '';
      st.pairBusy = false;
      st.running = false;
      st.groups = [];
      st.groupSent = false;
      renderListenGroups();
    } else if (p.state !== 'pong') {
      st.status = 'connecting';
    }
  } else if (p.ev === 'groups') {
    st.groups = p.items || [];
    renderListenGroups();
    resumeSavedGroup();
  } else if (p.ev === 'msg') {
    st.count += 1;
    // كل رسالة واردة بتتكتب في سجل الاستماع زي ما وصلت بالظبط
    listenLogAdd(p.text);
    if (st.mode === 'clean') {
      listenAppendToSetup(p);
    } else {
      queueMessage(p);
    }
  } else if (p.ev === 'delete') {
    listenRemoveMessage(p.id);
  } else if (p.ev === 'error') {
    st.awaitQr = false;                   // فشل التجهيز: نرجّع زرار المحاولة
    st.qrRefreshing = false;
    toast(p.message || 'خطأ في المستمع', true);
  } else if (p.ev === 'exit') {
    st.running = false;
    // إعادة تشغيل المستمع لطلب «كود جديد»: الخروج جاي منها، فبنفضل مستنيين
    // الكود بدل ما نرجع لشاشة «غير متصل» الفاضية
    st.awaitQr = !!st.qrRefreshing;
    st.status = 'offline';
    st.stopped = true;
    st.paused = false;
    st.qr = '';
    st.pairCode = '';
    st.pairBusy = false;
    st.groupSent = false;
    st.startAfterConnect = false;
  } else if (p.message) {
    console.log('[listener]', p.message);
  }
  renderListen();
}

function bindListenEvents() {
  if (demo || listenBound) return;
  if (!window.__TAURI__ || !window.__TAURI__.event) return;
  listenBound = true;
  window.__TAURI__.event.listen('listen://event', (e) => listenPayload(e.payload || {}));
  window.__TAURI__.event.listen('tauri://drag-drop', (e) => {
    const payload = e.payload || {};
    const paths = payload.paths || [];
    if (paths.length) installListener(paths[0]);
  });
  window.__TAURI__.event.listen('tauri://drag-enter', () => {
    const box = el('listen-drop');
    if (box) box.classList.add('over');
  });
  window.__TAURI__.event.listen('tauri://drag-leave', () => {
    const box = el('listen-drop');
    if (box) box.classList.remove('over');
  });
}


async function saveOptions() {
  let parsed;
  try {
    parsed = JSON.parse(el('options-json').value);
  } catch (e) {
    return toast('الخيارات ليست JSON صالحًا.', true);
  }
  if (parsed.listen_group === undefined) {
    const saved = savedGroup();
    if (saved) parsed.listen_group = saved;
  }
  state.options = parsed;
  if (!demo) await tauri.invoke('save_options', { options: parsed });
  renderSelects();
  optsDirty = false;
  renderLists();
  toast('تم حفظ الخيارات.');
}

// ---------- تصدير / استيراد / أرشفة ----------
async function exportRecords() {
  if (!state.records.length) return toast('لا توجد سجلات للتصدير.', true);
  if (demo) return toast('التصدير يعمل داخل التطبيق على ويندوز.');
  const path = await tauri.invoke('export_records');
  toast('تم التصدير إلى: ' + path);
}

function importRecords() {
  el('import-file').click();
}

async function doImport(file) {
  const text = await file.text();
  if (demo) {
    try {
      const parsed = JSON.parse(text);
      const list = Array.isArray(parsed) ? parsed : parsed.records || [];
      state.records = state.records.concat(list);
      toast('تم استيراد ' + list.length + ' سجل.');
    } catch (e) {
      toast('الملف ليس JSON صالحًا.', true);
    }
    renderRecords();
    return;
  }
  const result = await tauri.invoke('import_records', { text });
  state.records = result.records;
  toast('تم استيراد ' + result.added + ' سجل.');
  renderRecords();
}

async function archiveRecords() {
  if (!state.records.length) return toast('لا توجد سجلات للأرشفة.', true);
  if (!(await appConfirm('أرشفة كل السجلات ونقلها لملف الأرشيف (بما فيها السجلات المحذوفة)؟'))) return;
  if (demo) return toast('الأرشفة تعمل داخل التطبيق على ويندوز.');
  const result = await tauri.invoke('archive_records');
  state.records = result.records;
  const archived = Number(result.archived || 0);
  toast('تمت أرشفة ' + arCount(archived, 'سجل واحد', 'سجلين', 'سجلات', 'سجلًا') + ' في: ' + result.path);
  renderRecords();
}

// ---------- الطباعة ----------
// في التطبيق: بنبني PDF بكريت راست (نفس صفحة أندرويد بالظبط) ونفتحه للطباعة.
// في وضع المعاينة (من غير Tauri) بنطبع صفحة المتصفح زي الأول عشان التصميم يتشاف.
async function printCard() {
  const rec = state.view === 'add' ? formRecord() : (filteredRecords()[0] || state.records[0]);
  if (!rec) return toast('لا يوجد سجل للطباعة.', true);
  if (demo) return printCardBrowser(rec);
  try {
    const path = await tauri.invoke('print_pdf', { records: [rec] });
    toast('تم تجهيز ملف الطباعة: ' + path);
  } catch (err) {
    toast('تعذر تجهيز ملف الطباعة: ' + err, true);
  }
}

function printCardBrowser(rec) {
  const lines = cardLines(rec);
  const head = `
    <div class="paper-head">
      <span>${escapeHtml(rec.code || 'بطاقة')}</span>
      <span class="paper-date">${dateLabel(rec.timestamp)}</span>
    </div>`;
  const body = lines.map((line) => `<div class="paper-line ${line.cls}">${escapeHtml(line.text)}</div>`).join('');
  el('print-area').innerHTML = '<div class="print-card">' + head + '<div class="paper-body">' + body + '</div></div>';
  window.print();
}

// ---------- الأحداث ----------
function wireEvents() {
  document.querySelectorAll('.rail-btn').forEach((btn) => {
    btn.addEventListener('click', () => setView(btn.dataset.view));
  });

  document.querySelectorAll('thead th.sortable').forEach((th) => {
    th.addEventListener('click', () => {
      const col = th.dataset.col;
      if (state.sort.col === col) {
        state.sort.dir = state.sort.dir === 'asc' ? 'desc' : 'asc';
      } else {
        state.sort = { col, dir: 'asc' };
      }
      renderRecords();
    });
  });

  el('btn-invert').addEventListener('click', invertSelection);
  el('btn-move-upload').addEventListener('click', moveSelectedToUpload);
  el('chip-status').addEventListener('click', () => {
    const i = STATUS_CYCLE.indexOf(state.statusFilter);
    state.statusFilter = STATUS_CYCLE[(i + 1) % STATUS_CYCLE.length];
    renderRecords();
  });
  el('chip-type').addEventListener('click', () => {
    const i = TYPE_CYCLE.indexOf(state.typeFilter);
    state.typeFilter = TYPE_CYCLE[(i + 1) % TYPE_CYCLE.length];
    renderRecords();
  });
  el('filter-agent').addEventListener('change', (e) => {
    state.agentFilter = e.target.value || '';
    renderRecords();
  });
  el('filter-coop').addEventListener('change', (e) => {
    state.coopFilter = e.target.value || '';
    renderRecords();
  });
  // كروت النوع: ضغطة = عزل/إلغاء
  el('stat-cards').addEventListener('click', (e) => {
    const card = e.target.closest('.stat-card.filterable');
    if (!card) return;
    // كارت عدد السجلات: ضغطة تحدد كل المعروض، وضغطة تانية تشيل التحديد
    if (card.dataset.selectAll) { toggleSelectAll(); return; }
    const key = card.dataset.animal;
    const list = state.animalFilters || [];
    state.animalFilters = list.includes(key) ? list.filter((k) => k !== key) : list.concat([key]);
    renderRecords();
  });
  el('search').addEventListener('input', (e) => {
    state.search = e.target.value;
    renderRecords();
  });

  el('btn-export').addEventListener('click', exportRecords);
  el('btn-import').addEventListener('click', importRecords);
  el('btn-archive').addEventListener('click', archiveRecords);
  el('btn-upload-pdf').addEventListener('click', uploadCreatePdf);
  el('btn-site-login').addEventListener('click', siteLogin);
  el('btn-site-logout').addEventListener('click', siteLogout);
  el('btn-upload-login').addEventListener('click', uploadLogin);
  el('btn-upload-log-clear').addEventListener('click', uploadClearLog);
  el('use-api').addEventListener('change', uploadSyncChecks);
  el('run-background').addEventListener('change', () => {});
  uploadSyncChecks();
  el('btn-upload-start').addEventListener('click', uploadStart);
  el('btn-upload-stop').addEventListener('click', uploadStop);
  el('btn-upload-delete').addEventListener('click', uploadDelete);
  el('btn-upload-download').addEventListener('click', uploadDownloadPdf);
  el('btn-upload-today').addEventListener('click', uploadToday);
  // «من»/«إلى»: الحماية أثناء الكتابة والسهمين
  ['upload-from', 'upload-to'].forEach((id) => {
    el(id).addEventListener('input', uploadRangeGuard);
    el(id).addEventListener('change', uploadRangeGuard);
  });
  el('btn-upload-file').addEventListener('click', uploadChooseFile);
  el('upload-file').addEventListener('change', (e) => {
    const file = e.target.files[0];
    if (file) uploadFilePicked(file);
    e.target.value = '';
  });
  el('btn-copy-dir').addEventListener('click', copyDataDir);
  el('btn-approve-all').addEventListener('click', approveAll);
  el('btn-approve-undo').addEventListener('click', undoLast);
  el('setup-text').addEventListener('input', setupResync);
  el('btn-setup-parse').addEventListener('click', setupParse);
  el('btn-setup-save').addEventListener('click', setupSave);
  el('btn-setup-clear').addEventListener('click', () => {
    el('setup-text').value = '';
    state.parsed = [];
    setupResetTracking();
    renderSetupPreview();
  });
  el('btn-setup-file').addEventListener('click', () => el('setup-file').click());
  el('setup-file').addEventListener('change', (e) => {
    const file = e.target.files[0];
    if (file) setupLoadFile(file);
    e.target.value = '';
  });
  const drop = el('setup-drop');
  drop.addEventListener('dragover', (e) => { e.preventDefault(); drop.classList.add('over'); });
  drop.addEventListener('dragleave', () => drop.classList.remove('over'));
  drop.addEventListener('drop', (e) => {
    e.preventDefault();
    drop.classList.remove('over');
    const file = e.dataTransfer.files[0];
    if (file) setupLoadFile(file);
  });
  document.querySelectorAll('#listen-modes .pill').forEach((b) => {
    b.addEventListener('click', () => {
      // «تهيئة» مش مسموحة إلا من تبويب التهيئة نفسه
      if (b.dataset.mode !== 'approve' && state.view !== 'setup') return;
      state.listen.mode = b.dataset.mode;
      renderListen();
    });
  });
  // فتح/قفل قائمة «اختر وكيل» المخصصة + الاختيار منها
  const agentComboBtn = el('btn-batch-agent');
  if (agentComboBtn) {
    agentComboBtn.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      const panel = el('panel-batch-agent');
      if (!panel) return;
      const open = panel.hidden;
      panel.hidden = !open;
      agentComboBtn.setAttribute('aria-expanded', open ? 'true' : 'false');
      if (open) {
        // القائمة بتفتح لفوق لو المساحة تحت مش كفاية، وبسقف 12 وكيل
        const r = agentComboBtn.getBoundingClientRect();
        const below = window.innerHeight - r.bottom - 12;
        const above = r.top - 12;
        const cap = parseFloat(panel.dataset.cap || '0') || 432;
        const h = Math.max(160, Math.min(cap, Math.max(below, above)));
        const up = below < Math.min(cap, 220) && above > below;
        panel.style.maxHeight = h + 'px';
        panel.style.top = up ? 'auto' : 'calc(100% + 4px)';
        panel.style.bottom = up ? 'calc(100% + 4px)' : 'auto';
        const picked = panel.querySelector('.combo-item.sel');
        if (picked) picked.scrollIntoView({ block: 'nearest' });
      }
    });
  }
  const agentComboPanel = el('panel-batch-agent');
  if (agentComboPanel) {
    agentComboPanel.addEventListener('click', (e) => {
      const item = e.target.closest('.combo-item');
      if (!item) return;
      const sel = el('listen-batch-agent');
      sel.value = item.dataset.value;
      closeBatchAgentCombo();
      syncBatchAgentLabel();
      sel.dispatchEvent(new Event('change', { bubbles: true }));
    });
  }
  document.addEventListener('click', (e) => {
    const box = el('combo-batch-agent');
    if (box && !box.contains(e.target)) closeBatchAgentCombo();
  });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') closeBatchAgentCombo();
  });
  // وكيل الباتش: «بالتعاون مع» ياخد الافتراضي بتاع الوكيل المختار
  el('listen-batch-agent').addEventListener('change', (e) => {
    // وكيل جديد = «بالتعاون مع» يرجع لافتراضي الوكيل
    saveBatchChoice(e.target.value, null);
  });
  el('listen-batch-coop').addEventListener('change', (e) => {
    saveBatchChoice(el('listen-batch-agent').value, e.target.value);
  });
  el('listen-group-select').addEventListener('change', async () => {
    const sel = el('listen-group-select');
    const id = sel.value;
    if (!id) return;
    const g = (state.listen.groups || []).find((x) => x.id === id);
    await rememberGroup(id, g ? g.name : '');
    renderListen();
    if (state.listen.status === 'listening' && !demo) {
      try {
        await tauri.invoke('listen_set_group', { group: id });
        toast('تم تغيير المجموعة، وأصبحت هي الافتراضية.');
      } catch (err) {
        toast('تعذر تغيير المجموعة: ' + err, true);
      }
    }
  });
  // اختيار مجموعة من الكومبو لازم يحدّث حالة الزر فورًا (كان بيفضل مقفول
  // من غير ما المستخدم يعرف ليه)
  el('listen-group-select').addEventListener('change', () => renderListen());
  // زرار البدء في شاشة الكود (مش مسجّل دخول): ربط بس، ومفيش أي بدء تلقائي
  el('btn-listen-connect').addEventListener('click', async () => {
    const st = state.listen;
    if (demo) return toast('وضع المعاينة: الاستماع يعمل داخل التطبيق على ويندوز.', true);
    if (!st.installed) return toast('ثبّت مكوّن الاستماع أولًا.', true);
    st.stopped = false;
    st.running = true;
    st.status = 'connecting';
    st.awaitQr = true;
    renderListen();
    try {
      await tauri.invoke('listen_connect');
      toast('جارٍ تجهيز الاتصال… امسح الكود الذي سيظهر.');
    } catch (err) {
      st.running = false;
      st.awaitQr = false;
      st.status = 'offline';
      renderListen();
      toast('تعذر تشغيل المستمع: ' + err, true);
    }
  });
  // ربط بالرقم: الكود بيجي من المستمع (whatsmeow) بدل ما يتمسح
  async function startPair(phone) {
    const st = state.listen;
    if (demo) return toast('وضع المعاينة: الربط يعمل داخل التطبيق على ويندوز.', true);
    if (!st.installed) return toast('ثبّت مكوّن الاستماع أولًا.', true);
    // whatsmeow بياخد أرقام بس، بكود الدولة، ومن غير صفر في الأول
    const digits = (phone || '').replace(/\D/g, '');
    if (digits.length <= 6) return toast('اكتب الرقم مع رمز الدولة (مثال 201002105151).', true);
    if (digits.startsWith('0')) return toast('احذف الصفر من البداية واكتب رمز الدولة.', true);
    st.pairPhone = digits;
    st.pairBusy = true;
    st.stopped = false;
    st.status = 'connecting';
    renderListen();
    try {
      if (!st.running) {
        await tauri.invoke('listen_connect');
        st.running = true;
      }
      await tauri.invoke('listen_pair', { phone: digits });
    } catch (err) {
      st.pairBusy = false;
      renderListen();
      toast('تعذر الربط بالرقم: ' + err, true);
    }
  }
  el('btn-listen-pair').addEventListener('click', () => startPair(el('listen-phone').value));
  el('listen-phone').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      startPair(el('listen-phone').value);
    }
  });
  // كود جديد: نفس الرقم اللي اتكتب، من غير ما المستخدم يعيده
  el('btn-pair-new').addEventListener('click', () => startPair(state.listen.pairPhone));
  // رجوع للـ QR: بنسيب شاشة الكود، ولو الـ QR القديم انتهى المستمع بيبعت واحد جديد
  el('btn-pair-back').addEventListener('click', () => {
    state.listen.pairCode = '';
    state.listen.pairBusy = false;
    renderListen();
  });
  // «كود جديد»: المستمع بيطلع الكود مرة واحدة عند التشغيل، فبنقفله ونشغّله تاني
  // (الجلسة على القرص بتفضل زي ما هي) — أول ما يفتح بيبعت QR جديد، وبنفضل في
  // وضع «جارٍ إعداد الكود» لحد ما يوصل بدل شاشة فاضية.
  el('btn-listen-qr-refresh').addEventListener('click', async () => {
    const st = state.listen;
    if (demo) return toast('وضع المعاينة: الكود يعمل داخل التطبيق على ويندوز.', true);
    if (!st.installed || st.qrRefreshing) return;
    st.qrRefreshing = true;
    st.qr = '';
    st.pairCode = '';
    st.awaitQr = true;
    st.stopped = false;
    st.status = 'connecting';
    renderListen();
    try {
      await tauri.invoke('listen_quit');     // بيقفل المستمع بس، والجلسة بتفضل
      await tauri.invoke('listen_connect');  // وبيشغّله تاني = كود جديد
    } catch (err) {
      st.qrRefreshing = false;
      st.awaitQr = false;
      st.status = 'offline';
      renderListen();
      toast('تعذر تجهيز كود جديد: ' + err, true);
    }
  });
  el('btn-listen-start').addEventListener('click', async () => {
    const st = state.listen;
    if (demo) return toast('وضع المعاينة: الاستماع يعمل داخل التطبيق على ويندوز.', true);
    const group = (el('listen-group-select').value || (savedGroup() || {}).id || '').trim();
    // مش مربوط: الضغطة بتربط واتساب بس — مفيش مجموعة ولا استماع قبل كده
    if (!st.linked) {
      st.stopped = false;
      st.running = true;
      st.status = 'connecting';
      renderListen();
      try {
        await tauri.invoke('listen_connect');
        toast('جارٍ تجهيز الاتصال… امسح الكود الذي سيظهر.');
      } catch (err) {
        st.running = false;
        st.status = 'offline';
        st.stopped = false;
        renderListen();
        toast('تعذر تشغيل المستمع: ' + err, true);
      }
      return;
    }
    // مربوط والمستمع مقفول (بعد «إيقاف نهائي»): نشغّله ونبدأ استماع بنفس الضغطة.
    // الجلسة سارية، فمفيش كود جديد — بنستنى رسالة الاتصال وبعدها نبدأ على طول.
    if (!st.running) {
      if (!group) return toast('اختر المجموعة أولًا.', true);
      st.startAfterConnect = true;
      st.pendingStart = true;
      st.stopped = false;
      st.status = 'connecting';
      renderListen();
      try {
        await tauri.invoke('listen_connect');
        toast('جارٍ تجهيز الاتصال…');
      } catch (err) {
        st.startAfterConnect = false;
        st.pendingStart = false;
        st.status = 'offline';
        st.stopped = true;
        renderListen();
        toast('تعذر تشغيل المستمع: ' + err, true);
      }
      return;
    }
    // مربوط وشغّال: بدء عادي
    await listenStartNow(group);
  });
  el('btn-listen-pause').addEventListener('click', async () => {
    if (!demo) {
      try { await tauri.invoke('listen_pause'); } catch (err) { console.error(err); }
    }
    state.listen.pendingStart = false;
    state.listen.status = 'connected';
    state.listen.paused = true;
    renderListen();
    toast('الاستماع متوقف مؤقتًا.');
  });
  // إيقاف نهائي: بيقفل المستمع بس، والجلسة بتفضل متصلة
  el('btn-listen-logout').addEventListener('click', async () => {
    if (demo) return toast('وضع المعاينة: الإيقاف يعمل داخل التطبيق على ويندوز.', true);
    try {
      await tauri.invoke('listen_quit');
    } catch (err) {
      toast('تعذر إيقاف المستمع: ' + err, true);
      return;
    }
    // المستمع بيقف بس: الشاشة بتفضل زي ما هي (مفيش رجوع لشاشة الكود)
    state.listen.running = false;
    state.listen.status = 'offline';
    state.listen.qr = '';
    state.listen.groupSent = false;
    state.listen.stopped = true;
    // الإيقاف النهائي مش «متوقف مؤقتًا»: بنفكّ علامة الإيقاف المؤقت كمان
    state.listen.paused = false;
    renderListen();
    toast('تم إيقاف الاستماع، والجلسة ما زالت متصلة.');
  });
  // تسجيل خروج: بيخرج من واتس اب ويمسح الجلسة
  el('btn-listen-signout').addEventListener('click', async () => {
    // ممنوع تسجيل الخروج والاستماع شغال أو متوقف مؤقتًا
    if (state.listen.status === 'listening' || state.listen.paused) return;
    if (demo) return toast('وضع المعاينة: تسجيل الخروج يعمل داخل التطبيق على ويندوز.', true);
    try {
      await tauri.invoke('listen_logout');
    } catch (err) {
      toast('تعذر تسجيل الخروج: ' + err, true);
      return;
    }
    // الخروج بيوّدي على شاشة الكود على طول: بنجهّز كود جديد فورًا من غير
    // شاشة فاضية في النص ومن غير ما نستنى المستخدم يدوس زرار.
    const st = state.listen;
    st.running = false;
    st.status = 'connecting';
    st.qr = '';
    st.groupSent = false;
    st.loggedOut = true;
    st.linked = false;
    st.stopped = false;
    st.paused = false;
    st.awaitQr = true;
    renderListen();
    toast('تم تسجيل الخروج. جارٍ إعداد الكود');
    try {
      await tauri.invoke('listen_connect');
    } catch (err) {
      st.awaitQr = false;
      st.status = 'offline';
      renderListen();
      toast('تعذر تجهيز كود جديد: ' + err, true);
    }
  });

  // زرار مسح سجل الاستماع: بيمسح سجل الاستماع بس (اللي على الشاشة)، مش سجل الرفع
  const listenClear = el('btn-listen-log-clear');
  if (listenClear) listenClear.addEventListener('click', listenLogClear);
  // الحقول المقفولة (readonly) — زي خانة «الصك» وخانة مسار الملف وعدد السجلات:
  // ممنوع تحديد النص جواها بالماوس أو باللمس. كروم بيتجاهل user-select على الـinput
  // نفسه، فبنمنع بداية التحديد من أصله. الحقل نفسه بيفضل شغال (الضغط عليه بيلفّ الرقم).
  const isReadonlyField = (t) => !!t && t.tagName === 'INPUT' && t.readOnly;
  // التحديد ممكن يبدأ من الـlabel الحاوية مش من الـinput نفسه، فبنغطي الحاوية كمان
  const inReadonlyField = (t) => {
    if (!t || !t.closest) return false;
    if (isReadonlyField(t)) return true;
    const holder = t.closest('.field');
    return !!(holder && holder.querySelector('input[readonly]'));
  };
  ['mousedown', 'selectstart', 'dragstart'].forEach((ev) => {
    document.addEventListener(ev, (e) => {
      if (inReadonlyField(e.target)) e.preventDefault();
    }, true);
  });
  // ولو اتكوّن تحديد بأي طريقة (كروم بيعمله على الـlabel الحاوية)، بنمسحه
  // لحظة ما بيتكوّن — كده مفيش لمحة تحديد ولا Ctrl+C بياخد حاجة.
  document.addEventListener('selectionchange', () => {
    const sel = window.getSelection();
    if (!sel || !sel.rangeCount) return;
    const node = sel.anchorNode;
    const holder = node && (node.nodeType === 1 ? node : node.parentElement);
    if (!holder || !holder.closest) return;
    const field = holder.closest('.field');
    if (field && field.querySelector('input[readonly]')) sel.removeAllRanges();
  });

  // إعادة رصف كروت الرسائل لما عرض الشبكة يتغير (تكبير النافذة أو ظهور التبويب)
  if (window.ResizeObserver) {
    const grid = el('msg-grid');
    if (grid) {
      new ResizeObserver(() => {
        if (grid.clientWidth === msgGridWidth) return;
        msgGridLayout();
      }).observe(grid);
    }
  }

  el('import-file').addEventListener('change', (e) => {
    const file = e.target.files[0];
    if (file) doImport(file);
    e.target.value = '';
  });

  el('btn-add-donor').addEventListener('click', () => {
    el('donors-list').appendChild(donorRow({}));
    sookChanged();
  });
  document.querySelectorAll('#mode-toggle button').forEach((b) => {
    b.addEventListener('click', () => setMode(b.dataset.mode));
  });
  ['category', 'coop', 'animal'].forEach((n) => {
    el('record-form')[n].addEventListener('input', trackAdahiSession);
    el('record-form')[n].addEventListener('change', trackAdahiSession);
  });
  el('record-form').addEventListener('input', renderPreview);
  // العدد: مفيش صفر ومفيش فراغ — الأقل 1، زي شاشة الأندرويد.
  const qtyInput = el('record-form').querySelector('input[name="quantity"]');
  if (qtyInput) {
    const digitsOnly = (v) => String(v ?? '')
      .replace(/[\u0660-\u0669]/g, (d) => String(d.charCodeAt(0) - 0x0660))
      .replace(/[\u06f0-\u06f9]/g, (d) => String(d.charCodeAt(0) - 0x06f0))
      .replace(/[^\d]/g, '');
    const clampQty = (v) => {
      const n = parseInt(digitsOnly(v), 10);
      if (!Number.isFinite(n) || n < 1) return '1';
      return String(Math.min(n, 999));
    };
    const settle = () => {
      qtyInput.value = clampQty(qtyInput.value);
      renderPreview();
    };
    qtyInput.addEventListener('input', () => {
      const next = digitsOnly(qtyInput.value).slice(0, 3);
      if (next !== qtyInput.value) qtyInput.value = next;
    });
    qtyInput.addEventListener('blur', settle);
    qtyInput.addEventListener('change', settle);
    el('record-form').addEventListener('submit', settle);
  }
  el('record-form').addEventListener('submit', (e) => e.preventDefault());
  el('btn-save').addEventListener('click', saveOrPrintAdd);
  const addAnimal = el('btn-add-animal');
  if (addAnimal) addAnimal.addEventListener('click', addAnimalType);
  const del0 = el('type-del-0');
  if (del0) del0.addEventListener('click', removeFirstType);
  const purposeSel = el('purpose-select');
  if (purposeSel) purposeSel.addEventListener('change', () => { syncExtraPurposes(); renderPreview(); });
  const rowsBox = el('animal-rows');
  if (rowsBox) rowsBox.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-del]');
    if (btn) removeAnimalType(parseInt(btn.dataset.del, 10));
  });
  el('btn-clear').addEventListener('click', clearForm);
  el('btn-prev').addEventListener('click', () => navStep(-1));
  el('btn-next').addEventListener('click', () => navStep(1));
  el('btn-go').addEventListener('click', () => goToSerial(parseInt(el('nav-num').value, 10)));
  el('nav-num').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { e.preventDefault(); goToSerial(parseInt(el('nav-num').value, 10)); }
  });
  el('btn-save-options').addEventListener('click', saveOptions);
  wireSettings();

  document.addEventListener('keydown', (e) => {
    const ctrl = e.ctrlKey || e.metaKey;
    if (ctrl && e.key.toLowerCase() === 'n') { e.preventDefault(); clearForm(); setView('add'); }
    else if (ctrl && e.key.toLowerCase() === 's') { e.preventDefault(); if (state.view === 'add') saveOrPrintAdd(); }
    else if (e.key === 'Escape') {
      if (!el('agent-dlg').hidden) { closeAgentDialog(); return; }
      if (!el('add-dlg').hidden) return;
      setView('records');
    }
  });
}

async function boot() {
  await loadAll();
  renderSelects();
  wireEvents();
  applyModeDefaults();
  bindListenEvents();
  refreshListenerState();
  setView('records');
  // في وضع المعاينة بس: #add / #setup بيفتحوا الشاشة دي مباشرة (للتقاط الصور والتصميم)
  if (demo && location.hash === '#add') startEdit(DEMO_RECORDS[1]);
  else if (location.hash && location.hash.length > 1) setView(location.hash.slice(1));
  refreshInfo();
  siteSessionCheck();
  if (demo) toast('وضع المعاينة: البيانات تجريبية، والتطبيق الحقيقي يقرأ من مجلد البيانات.');
}

boot().catch((err) => {
  console.error(err);
  toast('خطأ في التحميل: ' + err, true);
});
// build: desktop rebuild trigger
