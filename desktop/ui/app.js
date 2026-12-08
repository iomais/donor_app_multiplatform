// واجهة سطح المكتب: كل المنطق في الـ core (Rust)، والملف ده بيرسم ويعرض.
// في وضع المعاينة (من غير Tauri) بيشتغل ببيانات تجريبية عشان تصميم الواجهة يتشاف.

const tauri = window.__TAURI__ && window.__TAURI__.core ? window.__TAURI__.core : null;
const demo = !tauri;

const state = {
  records: [],
  options: null,
  view: 'records',
  sort: { col: 'code', dir: 'desc' },
  statusFilter: 'الكل',
  typeFilter: 'الكل',
  search: '',
  editing: null,
  selected: new Set(),
  parsed: [],
  listen: { mode: 'approve', running: false, status: 'offline', qr: '', installed: false, count: 0, excluded: [], feed: [], groups: [] },
};

const STATUS_CYCLE = ['معتمد', 'مراجعة', 'مرفوع', 'محذوف', 'الكل'];
const TYPE_CYCLE = ['الكل', 'ذبائح', 'أضاحي'];

const DEMO_OPTIONS = {
  animals: ['خروف', 'ماعز', 'بقرة'],
  purposes: ['صدقة', 'عقيقة', 'نذر', 'أضحية', 'أخرى'],
  categories: ['مسجد الرحمة', 'دار الأيتام'],
  coops: ['مؤسسة الخير'],
  titles: ['الحاج', 'الحاجة'],
  max_sook: 7,
};

const DEMO_RECORDS = [
  {
    code: '1001', category: 'مسجد الرحمة', coop: 'مؤسسة الخير', quantity: '1',
    animal: 'خروف', purpose: 'صدقة', intention: '', title1: 'الحاج',
    donors: [{ sook: '1', title2: 'عائلة', name: 'أحمد محمود', gender: 'm' }],
    body_text: '', timestamp: '2026-12-03T09:00:00', status: 'معتمد',
  },
  {
    code: '1002', category: 'دار الأيتام', coop: '', quantity: '1',
    animal: 'بقرة', purpose: 'عقيقة', intention: '', title1: '',
    donors: [
      { sook: '2', title2: 'أسرة', name: 'محمد علي حسن', gender: 'm' },
      { sook: '3', title2: '', name: 'فاطمة عبد الله', gender: 'f' },
    ],
    body_text: 'الذبح في دار الأيتام بالمنطقة الصناعية', timestamp: '2026-12-04T10:30:00',
    status: 'مراجعة',
  },
  {
    code: '1003', category: 'مسجد الرحمة', coop: '', quantity: '3',
    animal: 'ماعز', purpose: 'نذر', intention: '', title1: 'الحاجة',
    donors: [{ sook: '', title2: '', name: 'سعيد إبراهيم', gender: 'm' }],
    body_text: '', timestamp: '2026-12-05T12:00:00', uploaded: true,
  },
  {
    code: '1004', category: 'مسجد الرحمة', coop: '', quantity: '2',
    animal: 'خروف', purpose: 'صدقة', intention: '', title1: '',
    donors: [{ sook: '', title2: '', name: 'منى سالم', gender: 'f' }],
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
  return Number.isFinite(n) ? n : 0;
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
      if (!out) out = (d.title2 || '').trim();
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

function cardLines(rec) {
  const lines = [];
  const category = (rec.category || '').trim();
  const coop = (rec.coop || '').trim();
  if (category || coop) lines.push({ text: [category, coop].filter(Boolean).join('  |  '), cls: 'head-line' });

  const qty = quantityOf(rec);
  const animal = (rec.animal || '').trim();
  const purpose = (rec.purpose || '').trim() || 'أضحية';
  const intention = (rec.intention || '').trim();
  let second = [qty, animal, purpose].filter((x) => x !== '').join(' ');
  if (intention) second += ' ' + intention;
  if (second.trim()) lines.push({ text: second.trim(), cls: '' });

  const donors = Array.isArray(rec.donors) ? rec.donors : [];
  if (donors.length) {
    const title1 = (rec.title1 || '').trim();
    lines.push({ text: 'بالإطعام عن كلٍّ من' + (title1 ? ' ' + title1 : ''), cls: '' });
    donors.forEach((d) => {
      const sook = (d.sook || '').trim();
      const title2 = (d.title2 || '').trim();
      const name = (d.name || '').trim();
      let line = sook ? sook + ': ' : '';
      if (title2) line += title2 + '/ ';
      line += name;
      if (line.trim()) lines.push({ text: line.trim(), cls: 'donor' });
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
}

async function refreshInfo() {
  if (demo) {
    el('data-dir').textContent = '(وضع المعاينة) مجلد بيانات التطبيق على ويندوز';
    el('setup-count').textContent = String(state.records.length);
    el('setup-version').textContent = '0.1.2';
    return;
  }
  const info = await tauri.invoke('app_info');
  el('data-dir').textContent = info.dir;
  el('setup-count').textContent = String(info.count);
  el('setup-version').textContent = info.version;
}

// ---------- الرسم ----------
function setView(view) {
  state.view = view;
  document.querySelectorAll('.rail-btn').forEach((b) => {
    b.classList.toggle('active', b.dataset.view === view);
  });
  ['records', 'add', 'setup', 'approve', 'upload', 'listen', 'settings'].forEach((name) => {
    el('view-' + name).hidden = name !== view;
  });
  if (view === 'records') renderRecords();
  if (view === 'add') {
    if (!el('donors-list').children.length) renderDonors();
    renderPreview();
  }
  if (view === 'setup') renderSetupPreview();
  if (view === 'approve') renderApprove();
  if (view === 'upload') renderUpload();
  if (view === 'listen') renderListen();
  if (view === 'settings') renderSetup();
}

function filteredRecords() {
  const q = state.search.trim().toLowerCase();
  return state.records.filter((rec) => {
    if (state.statusFilter !== 'الكل' && statusOf(rec) !== state.statusFilter) return false;
    const isAdahi = (rec.purpose || '').trim() === 'أضحية';
    if (state.typeFilter === 'ذبائح' && isAdahi) return false;
    if (state.typeFilter === 'أضاحي' && !isAdahi) return false;
    if (!q) return true;
    const haystack = [rec.code, peopleOf(rec), rec.category, rec.coop].join(' ').toLowerCase();
    return haystack.includes(q);
  });
}

function sortValue(rec, col) {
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

function renderRecords() {
  const rows = filteredRecords();
  const { col, dir } = state.sort;
  rows.sort((a, b) => {
    const va = sortValue(a, col);
    const vb = sortValue(b, col);
    if (typeof va === 'number' && typeof vb === 'number') return dir === 'asc' ? va - vb : vb - va;
    return dir === 'asc' ? String(va).localeCompare(String(vb), 'ar') : String(vb).localeCompare(String(va), 'ar');
  });

  const totals = totalsOf(state.records);
  el('totals').innerHTML = [
    ['🐑', 'الخراف', totals['خروف']],
    ['🐐', 'الماعز', totals['ماعز']],
    ['🐄', 'البقر', totals['بقرة']],
  ].map(([emoji, label, value]) =>
    `<span class="total">${emoji} ${label} <strong>${value}</strong></span>`).join('');

  document.querySelectorAll('thead th.sortable').forEach((th) => {
    th.classList.remove('sorted-asc', 'sorted-desc');
    if (th.dataset.col === col) th.classList.add(dir === 'asc' ? 'sorted-asc' : 'sorted-desc');
  });

  el('chip-status').textContent = 'الحالة: ' + state.statusFilter;
  el('chip-type').textContent = 'الوضع: ' + state.typeFilter;
  el('record-count').textContent = rows.length + ' سجل';
  el('records-empty').hidden = rows.length > 0;
  el('records-table').hidden = rows.length === 0;

  const body = el('records-body');
  body.innerHTML = '';
  rows.forEach((rec) => {
    const status = statusOf(rec);
    const tr = document.createElement('tr');
    tr.innerHTML = `
      <td class="code">${escapeHtml(rec.code || '—')}</td>
      <td>${escapeHtml(animalType(rec))}</td>
      <td class="num">${quantityOf(rec)}</td>
      <td class="people">${escapeHtml(peopleOf(rec))}</td>
      <td><span class="status ${statusClass(status)}">${status}</span></td>
      <td>
        <div class="row-actions">
          <button class="icon-btn" data-act="edit" title="تعديل">✎</button>
          <button class="icon-btn danger" data-act="delete" title="حذف">🗑</button>
        </div>
      </td>`;
    tr.addEventListener('dblclick', () => startEdit(rec));
    tr.querySelector('[data-act="edit"]').addEventListener('click', (e) => { e.stopPropagation(); startEdit(rec); });
    tr.querySelector('[data-act="delete"]').addEventListener('click', async (e) => {
      e.stopPropagation();
      if (!confirm('تحويل السجل ' + (rec.code || '') + ' إلى محذوف؟')) return;
      if (demo) {
        rec.deleted = true;
      } else {
        state.records = await tauri.invoke('delete_record', { code: rec.code });
      }
      renderRecords();
      toast('تم تحويل السجل إلى محذوف.');
    });
    body.appendChild(tr);
  });
}

function escapeHtml(text) {
  return String(text).replace(/[&<>"']/g, (ch) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  }[ch]));
}

// ---------- النموذج ----------
function donorRow(donor = {}) {
  const row = document.createElement('div');
  row.className = 'donor-row';
  row.innerHTML = `
    <label class="field tiny"><span>الصك</span><input data-f="sook" value="${escapeHtml(donor.sook || '')}" inputmode="numeric" /></label>
    <label class="field"><span>اللقب</span><input data-f="title2" value="${escapeHtml(donor.title2 || '')}" /></label>
    <label class="field"><span>الاسم</span><input data-f="name" value="${escapeHtml(donor.name || '')}" /></label>
    <label class="field tiny"><span>النوع</span>
      <select data-f="gender">
        <option value="m"${donor.gender === 'f' ? '' : ' selected'}>ذكر</option>
        <option value="f"${donor.gender === 'f' ? ' selected' : ''}>أنثى</option>
      </select>
    </label>
    <button type="button" class="icon-btn danger" title="حذف المتبرع">✕</button>`;
  row.querySelector('button').addEventListener('click', () => {
    if (el('donors-list').children.length === 1) {
      toast('لازم متبرع واحد على الأقل.', true);
      return;
    }
    row.remove();
    renderPreview();
  });
  row.addEventListener('input', renderPreview);
  return row;
}

function renderDonors(donors) {
  const list = el('donors-list');
  list.innerHTML = '';
  const rows = Array.isArray(donors) && donors.length ? donors : [{}];
  rows.forEach((d) => list.appendChild(donorRow(d)));
}

function renderSelects() {
  const options = state.options || DEMO_OPTIONS;
  const animalSelect = el('animal-select');
  const purposeSelect = el('purpose-select');
  animalSelect.innerHTML = options.animals.map((a) => `<option>${a}</option>`).join('');
  purposeSelect.innerHTML = options.purposes.map((p) => `<option>${p}</option>`).join('');
  const fill = (id, values) => {
    el(id).innerHTML = values.map((v) => `<option value="${escapeHtml(v)}">`).join('');
  };
  fill('categories', options.categories || []);
  fill('coops', options.coops || []);
  fill('titles', options.titles || []);
}

function formRecord() {
  const form = el('record-form');
  const donors = [...el('donors-list').children].map((row) => ({
    sook: row.querySelector('[data-f="sook"]').value.trim(),
    title2: row.querySelector('[data-f="title2"]').value.trim(),
    name: row.querySelector('[data-f="name"]').value.trim(),
    gender: row.querySelector('[data-f="gender"]').value,
  }));
  const rec = {
    category: form.category.value.trim(),
    coop: form.coop.value.trim(),
    quantity: form.quantity.value.trim() || '1',
    animal: form.animal.value,
    purpose: form.purpose.value,
    intention: form.intention.value.trim(),
    title1: form.title1.value.trim(),
    donors,
    body_text: form.body_text.value.trim(),
    timestamp: state.editing ? state.editing.timestamp : new Date().toISOString().slice(0, 19),
  };
  if (state.editing && state.editing.code) rec.code = state.editing.code;
  return rec;
}

function renderPreview() {
  const rec = formRecord();
  const lines = cardLines(rec);
  const box = el('card-preview');
  const head = `
    <div class="paper-head">
      <span>${rec.code ? escapeHtml(rec.code) : 'بطاقة جديدة'}</span>
      <span class="paper-date">${dateLabel(rec.timestamp)}</span>
    </div>`;
  const body = lines.length
    ? lines.map((line) => `<div class="paper-line ${line.cls}">${escapeHtml(line.text)}</div>`).join('')
    : '<div class="paper-empty">اكتب بيانات الذبيحة في النموذج، والمعاينة هتتحدّث هنا.</div>';
  box.innerHTML = head + '<div class="paper-body">' + body + '</div>';
}

function startEdit(rec) {
  state.editing = rec;
  const form = el('record-form');
  form.category.value = rec.category || '';
  form.coop.value = rec.coop || '';
  form.quantity.value = rec.quantity || '1';
  form.animal.value = rec.animal || (state.options?.animals?.[0] ?? 'خروف');
  form.purpose.value = rec.purpose || (state.options?.purposes?.[0] ?? 'صدقة');
  form.intention.value = rec.intention || '';
  form.title1.value = rec.title1 || '';
  form.body_text.value = rec.body_text || '';
  renderDonors(rec.donors);
  el('add-title').textContent = 'تعديل السجل ' + (rec.code || '');
  setView('add');
  renderPreview();
}

function clearForm() {
  state.editing = null;
  el('record-form').reset();
  el('add-title').textContent = 'إضافة ذبيحة';
  renderDonors([]);
  renderPreview();
}

async function saveRecord() {
  const rec = formRecord();
  if (!rec.category) return toast('يرجى اختيار أو كتابة الوكيل.', true);
  const qty = quantityOf(rec);
  if (!(qty >= 1 && qty <= 999)) return toast('العدد لازم يكون رقمًا صحيحًا من 1 إلى 999.', true);
  if (!rec.donors.some((d) => d.name || d.title2)) return toast('يرجى إدخال اسم أو لقب لمتبرع واحد على الأقل.', true);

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
  toast(rec.code ? 'تم تحديث السجل ' + rec.code + '.' : 'تم حفظ السجل الجديد.');
  clearForm();
  setView('records');
}

// ---------- الإعدادات ----------
function renderSetup() {
  refreshInfo();
  el('options-json').value = JSON.stringify(state.options || DEMO_OPTIONS, null, 2);
}

// ---------- تهيئة: لصق نص وتحليله ----------
function pendingRecords() {
  return state.records.filter((rec) => statusOf(rec) === 'مراجعة');
}

function setupParse() {
  const text = el('setup-text').value;
  if (!text.trim()) return toast('الصق النص الأول.', true);
  if (demo) {
    state.parsed = [];
    renderSetupPreview();
    toast('وضع المعاينة: التحليل بيشتغل داخل التطبيق على ويندوز.', true);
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
    box.innerHTML = '<div class="empty small">النتيجة هتظهر هنا بعد التحليل.</div>';
    return;
  }
  box.innerHTML = list.map((rec) => {
    const lines = cardLines(rec);
    return '<div class="mini-card">' + lines.map((l) =>
      '<div class="paper-line ' + l.cls + '">' + escapeHtml(l.text) + '</div>').join('') + '</div>';
  }).join('');
}

async function setupSave() {
  if (!state.parsed.length) return toast('مفيش سجلات محتاجة حفظ.', true);
  if (demo) return toast('الحفظ بيشتغل داخل التطبيق على ويندوز.', true);
  let saved = 0;
  for (const rec of state.parsed) {
    const copy = Object.assign({}, rec);
    delete copy.code;
    state.records = await tauri.invoke('save_record', { record: copy });
    saved += 1;
  }
  state.parsed = [];
  el('setup-text').value = '';
  renderSetupPreview();
  toast('تم حفظ ' + saved + ' سجل في تبويب اعتماد.');
  setView('approve');
}

async function setupLoadFile(file) {
  const text = await file.text();
  el('setup-text').value = text;
  setupParse();
}

// ---------- اعتماد ----------
function renderApprove() {
  const list = pendingRecords();
  const grid = el('approve-grid');
  el('approve-count').textContent = list.length ? list.length + ' بطاقة' : '';
  el('approve-empty').hidden = list.length > 0;
  grid.innerHTML = '';
  list.forEach((rec) => {
    const card = document.createElement('article');
    card.className = 'approve-card';
    const lines = cardLines(rec);
    card.innerHTML = `
      <div class="approve-head">
        <span class="approve-code">${escapeHtml(rec.code || 'بدون كود')}</span>
        <span class="paper-date">${dateLabel(rec.timestamp)}</span>
      </div>
      <div class="approve-body">${lines.map((l) =>
        `<div class="paper-line ${l.cls}">${escapeHtml(l.text)}</div>`).join('')}</div>
      <div class="approve-actions">
        <button class="primary small" data-act="approve">اعتماد</button>
        <button class="secondary small" data-act="drop">حذف</button>
      </div>`;
    card.querySelector('[data-act="approve"]').addEventListener('click', () => approveRecord(rec));
    card.querySelector('[data-act="drop"]').addEventListener('click', () => dropRecord(rec));
    grid.appendChild(card);
  });
}

async function approveRecord(rec) {
  if (demo) {
    rec.status = 'معتمد';
  } else {
    state.records = await tauri.invoke('set_status', { code: rec.code, status: 'معتمد' });
  }
  renderApprove();
  toast('تم اعتماد ' + (rec.code || 'البطاقة') + '.');
}

async function dropRecord(rec) {
  if (demo) {
    rec.deleted = true;
  } else {
    state.records = await tauri.invoke('delete_record', { code: rec.code });
  }
  renderApprove();
  toast('تم حذف البطاقة.');
}

async function approveAll() {
  const list = pendingRecords();
  if (!list.length) return toast('مفيش بطاقات بانتظار الاعتماد.', true);
  if (!confirm('اعتماد ' + list.length + ' بطاقة؟')) return;
  for (const rec of list) {
    if (demo) rec.status = 'معتمد';
    else state.records = await tauri.invoke('set_status', { code: rec.code, status: 'معتمد' });
  }
  renderApprove();
  toast('تم اعتماد ' + list.length + ' بطاقة.');
}

// ---------- رفع ----------
function renderUpload() {
  const live = state.records.filter((rec) => statusOf(rec) !== 'محذوف');
  el('upload-count').textContent = String(live.length);
  el('upload-pending').textContent = String(live.filter((rec) => statusOf(rec) !== 'مرفوع').length);
}

// ---------- استماع ----------
let listenBound = false;

function listenStatusText(st) {
  if (st.status === 'connected' || st.status === 'listening') return 'متصل';
  if (st.status === 'connecting') return 'بيجهّز الاتصال…';
  if (st.status === 'logged_out') return 'مسجّل خروج';
  return 'غير متصل';
}

function renderListenGroups() {
  const sel = el('listen-group-select');
  const current = sel.value;
  const groups = state.listen.groups || [];
  sel.innerHTML = '<option value="">— اختر مجموعة —</option>' + groups.map((g) =>
    '<option value="' + escapeHtml(g.id) + '">' + escapeHtml(g.name) + '</option>').join('');
  if (current) sel.value = current;
}

function renderListenFeed() {
  const box = el('listen-feed');
  const items = state.listen.feed;
  el('listen-feed-count').textContent = items.length ? items.length + ' رسالة' : '';
  el('btn-listen-to-setup').disabled = items.length === 0;
  el('btn-listen-clear').disabled = items.length === 0;
  if (!items.length) {
    box.innerHTML = '<div class="empty small">مفيش رسائل لسه.</div>';
    return;
  }
  box.innerHTML = items.map((m) =>
    '<div class="feed-item"><div class="feed-head"><strong>' + escapeHtml(m.name || m.number || '') +
    '</strong><span class="muted small">' + escapeHtml(m.time || '') + '</span></div>' +
    '<div class="feed-text">' + escapeHtml(m.text || '') + '</div></div>').join('');
}

function listenAppendToSetup(m) {
  const box = el('setup-text');
  if (!box) return;
  const line = '[' + (m.time || '') + '] ' + (m.name || m.number || '') + ': ' + (m.text || '');
  box.value = box.value ? box.value + '\n' + line : line;
}

async function refreshListenerState() {
  if (demo) {
    state.listen.installed = true;
    return;
  }
  try {
    const info = await tauri.invoke('listener_state');
    state.listen.installed = !!info.installed;
  } catch (err) {
    console.error(err);
  }
  renderListen();
}

async function installListener(path) {
  if (!path) return;
  if (demo) return toast('وضع المعاينة: التثبيت بيشتغل داخل التطبيق على ويندوز.', true);
  try {
    await tauri.invoke('install_listener', { path });
    state.listen.installed = true;
    renderListen();
    toast('اتثبت مكوّن الاستماع.');
  } catch (err) {
    toast('تعذر تثبيت المستمع: ' + err, true);
  }
}

function renderListen() {
  const st = state.listen;
  const online = st.status === 'connected' || st.status === 'listening';
  const listening = st.status === 'listening';
  el('listen-install').hidden = demo || st.installed;
  el('btn-listen-start').disabled = !demo && !st.installed;
  el('listen-state').textContent = listenStatusText(st);
  el('listen-state').className = 'status ' + (online ? 'approved' : 'review');
  el('listen-count').textContent = String(st.count);
  el('listen-excluded-count').textContent = String(st.excluded.length);
  // الترتيب: الربط الأول، وبعد ما يتصل تظهر المجموعات ويتفعّل زر الاستماع
  el('btn-listen-start').textContent = !online
    ? 'ربط واتس اب'
    : (listening ? 'استئناف الاستماع' : 'بدء الاستماع');
  el('listen-groups-box').hidden = !online;
  el('listen-group-select').disabled = !online || !(st.groups || []).length;
  el('listen-group').disabled = !online;
  el('btn-listen-pause').disabled = !listening;
  el('btn-listen-logout').disabled = !st.running;
  el('btn-listen-restore').disabled = st.excluded.length === 0;
  const qr = el('listen-qr');
  if (st.qr) { qr.src = st.qr; qr.hidden = false; } else { qr.hidden = true; }
  el('listen-qr-note').textContent = st.qr
    ? 'امسح الكود من واتس اب على الموبايل: الإعدادات ← الأجهزة المرتبطة ← ربط جهاز.'
    : (online ? 'متصل — مش محتاج كود تاني.' : 'اضغط «ربط واتس اب» وامسح الكود اللي هيظهر.');
  document.querySelectorAll('#listen-modes .pill').forEach((b) => {
    b.classList.toggle('active', b.dataset.mode === st.mode);
  });
  el('listen-mode-note').textContent = st.mode === 'approve'
    ? 'الوضع: اعتماد — الرسائل بتتجمع هنا، وزرار «إرسال الرسائل إلى تهيئة» بيبعتها للتحليل.'
    : 'الوضع: تهيئة — كل رسالة بتتضاف تلقائيًا كنص خام في تبويب تهيئة.';
  const box = el('listen-excluded');
  box.innerHTML = st.excluded.length
    ? st.excluded.map((t) => '<div class="excluded-item">' + escapeHtml(t) + '</div>').join('')
    : '<div class="empty small">لا توجد رسائل مستبعدة.</div>';
  renderListenFeed();
}

function listenPayload(p) {
  const st = state.listen;
  if (!p || !p.ev) return;
  if (p.ev === 'qr') {
    st.qr = p.png ? 'data:image/png;base64,' + p.png : '';
    st.status = 'connecting';
  } else if (p.ev === 'status') {
    if (p.state === 'connected') {
      st.status = 'connected';
      st.qr = '';
      if (!demo) tauri.invoke('listen_groups').catch(() => {});
    } else if (p.state === 'listening') {
      st.status = 'listening';
      st.running = true;
      st.qr = '';
    } else if (p.state === 'paused') {
      st.status = 'connected';
    } else if (p.state === 'logged_out') {
      st.status = 'logged_out';
      st.qr = '';
      st.running = false;
      st.groups = [];
      renderListenGroups();
    } else if (p.state !== 'pong') {
      st.status = 'connecting';
    }
  } else if (p.ev === 'groups') {
    st.groups = p.items || [];
    renderListenGroups();
  } else if (p.ev === 'msg') {
    st.count += 1;
    st.feed.unshift({ time: p.time, name: p.name, number: p.number, text: p.text });
    if (st.feed.length > 300) st.feed.length = 300;
    if (st.mode === 'clean') listenAppendToSetup(p);
  } else if (p.ev === 'delete') {
    st.excluded.push('طلب حذف للرسالة: ' + (p.id || ''));
  } else if (p.ev === 'error') {
    toast(p.message || 'خطأ في المستمع', true);
  } else if (p.ev === 'exit') {
    st.running = false;
    st.status = 'offline';
    st.qr = '';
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
  state.options = parsed;
  if (!demo) await tauri.invoke('save_options', { options: parsed });
  renderSelects();
  toast('تم حفظ الخيارات.');
}

// ---------- تصدير / استيراد / أرشفة ----------
async function exportRecords() {
  if (!state.records.length) return toast('لا توجد سجلات للتصدير.', true);
  if (demo) return toast('التصدير بيشتغل داخل التطبيق على ويندوز.');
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
  if (!confirm('أرشفة كل السجلات غير المحذوفة ونقلها لملف الأرشيف؟')) return;
  if (demo) return toast('الأرشفة بتشتغل داخل التطبيق على ويندوز.');
  const result = await tauri.invoke('archive_records');
  state.records = result.records;
  toast('تمت الأرشفة في: ' + result.path);
  renderRecords();
}

// ---------- الطباعة ----------
function printCard() {
  const rec = state.view === 'add' ? formRecord() : (filteredRecords()[0] || state.records[0]);
  if (!rec) return toast('لا يوجد سجل للطباعة.', true);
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
  el('search').addEventListener('input', (e) => {
    state.search = e.target.value;
    renderRecords();
  });

  el('btn-export').addEventListener('click', exportRecords);
  el('btn-import').addEventListener('click', importRecords);
  el('btn-archive').addEventListener('click', archiveRecords);
  el('btn-upload-export').addEventListener('click', exportRecords);
  el('btn-upload-import').addEventListener('click', importRecords);
  el('btn-upload-archive').addEventListener('click', archiveRecords);
  el('btn-upload-pdf').addEventListener('click', printCard);
  el('btn-approve-all').addEventListener('click', approveAll);
  el('btn-setup-parse').addEventListener('click', setupParse);
  el('btn-setup-save').addEventListener('click', setupSave);
  el('btn-setup-clear').addEventListener('click', () => {
    el('setup-text').value = '';
    state.parsed = [];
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
      state.listen.mode = b.dataset.mode;
      renderListen();
    });
  });
  el('btn-listen-start').addEventListener('click', async () => {
    const st = state.listen;
    const online = st.status === 'connected' || st.status === 'listening';
    if (demo) return toast('وضع المعاينة: الاستماع بيشتغل داخل التطبيق على ويندوز.', true);
    // الخطوة الأولى: الربط. مفيش مجموعة لسه لأن القائمة بتيجي بعد الاتصال.
    if (!online) {
      st.running = true;
      st.status = 'connecting';
      renderListen();
      try {
        await tauri.invoke('listen_connect');
        toast('بيجهّز الاتصال… امسح الكود اللي هيظهر.');
      } catch (err) {
        st.running = false;
        st.status = 'offline';
        renderListen();
        toast('تعذر تشغيل المستمع: ' + err, true);
      }
      return;
    }
    // الخطوة التانية: اختيار المجموعة بعد ما بقى في اتصال
    const group = (el('listen-group-select').value || el('listen-group').value || '').trim();
    if (!group) return toast('اختار المجموعة الأول.', true);
    try {
      await tauri.invoke('listen_set_group', { group });
      st.status = 'listening';
      renderListen();
      toast('المستمع شغال على المجموعة.');
    } catch (err) {
      toast('تعذر بدء الاستماع: ' + err, true);
    }
  });
  el('btn-listen-pause').addEventListener('click', async () => {
    if (!demo) {
      try { await tauri.invoke('listen_pause'); } catch (err) { console.error(err); }
    }
    state.listen.status = 'connected';
    renderListen();
    toast('الاستماع متوقف مؤقتًا.');
  });
  el('btn-listen-logout').addEventListener('click', async () => {
    if (!demo) {
      try { await tauri.invoke('listen_logout'); } catch (err) { console.error(err); }
    }
    state.listen.running = false;
    state.listen.status = 'logged_out';
    state.listen.qr = '';
    renderListen();
    toast('تم تسجيل الخروج. المرة الجاية هيظهر كود جديد.');
  });
  el('btn-listen-restore').addEventListener('click', () => {
    state.listen.excluded = [];
    renderListen();
    toast('تم استرجاع الرسائل المستبعدة.');
  });
  el('btn-listen-to-setup').addEventListener('click', () => {
    const lines = state.listen.feed.slice().reverse().map((m) =>
      '[' + (m.time || '') + '] ' + (m.name || m.number || '') + ': ' + (m.text || ''));
    if (!lines.length) return;
    const box = el('setup-text');
    box.value = (box.value ? box.value + '\n' : '') + lines.join('\n');
    setView('setup');
    toast('اتحطت في تهيئة. اضغط «تحليل النص».');
  });
  el('btn-listen-clear').addEventListener('click', () => {
    state.listen.feed = [];
    renderListen();
  });

  el('import-file').addEventListener('change', (e) => {
    const file = e.target.files[0];
    if (file) doImport(file);
    e.target.value = '';
  });

  el('btn-add-donor').addEventListener('click', () => {
    el('donors-list').appendChild(donorRow({}));
    renderPreview();
  });
  el('record-form').addEventListener('input', renderPreview);
  el('record-form').addEventListener('submit', (e) => e.preventDefault());
  el('btn-save').addEventListener('click', saveRecord);
  el('btn-clear').addEventListener('click', clearForm);
  el('btn-save-options').addEventListener('click', saveOptions);
  el('btn-print').addEventListener('click', printCard);

  document.addEventListener('keydown', (e) => {
    const ctrl = e.ctrlKey || e.metaKey;
    if (ctrl && e.key.toLowerCase() === 'p') { e.preventDefault(); printCard(); }
    else if (ctrl && e.key.toLowerCase() === 'n') { e.preventDefault(); clearForm(); setView('add'); }
    else if (ctrl && e.key.toLowerCase() === 's') { e.preventDefault(); if (state.view === 'add') saveRecord(); }
    else if (e.key === 'Escape') { setView('records'); }
  });
}

async function boot() {
  await loadAll();
  renderSelects();
  wireEvents();
  bindListenEvents();
  refreshListenerState();
  setView('records');
  // في وضع المعاينة بس: #add / #setup بيفتحوا الشاشة دي مباشرة (للتقاط الصور والتصميم)
  if (demo && location.hash === '#add') startEdit(DEMO_RECORDS[1]);
  else if (location.hash && location.hash.length > 1) setView(location.hash.slice(1));
  refreshInfo();
  if (demo) toast('وضع المعاينة: البيانات تجريبية، والتطبيق الحقيقي بيقرا من مجلد البيانات.');
}

boot().catch((err) => {
  console.error(err);
  toast('خطأ في التحميل: ' + err, true);
});
