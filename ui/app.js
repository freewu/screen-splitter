(() => {
  'use strict';

  const $ = (id) => document.getElementById(id);
  const tauri = window.__TAURI__;
  const invoke = tauri && tauri.core ? tauri.core.invoke : null;
  const errText = (e) => (typeof e === 'string' ? e : (e && e.message) || String(e));

  const TYPE_LABELS = [
    ['grid', '网格'],
    ['columns', '纵向列'],
    ['rows', '横向行'],
    ['main-left', '主左'],
    ['main-right', '主右'],
    ['main-top', '主上'],
    ['main-bottom', '主下'],
  ];
  const NEEDS_RATIO = new Set(['main-left', 'main-right', 'main-top', 'main-bottom']);

  const state = {
    version: '',
    platform: '',
    monitors: [],
    snapOnDrag: true,
    defaultLayout: null,
    permission: 'ok',
    notice: '',
    canDragSnap: true,
    showGuides: true,
    selectedMonitor: null,
  };

  let toastTimer = null;
  function toast(msg, kind) {
    const t = $('toast');
    t.textContent = msg;
    t.className = 'toast show' + (kind ? ' ' + kind : '');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { t.className = 'toast'; }, 2600);
  }

  function el(tag, className, text) {
    const n = document.createElement(tag);
    if (className) n.className = className;
    if (text !== undefined && text !== null) n.textContent = text;
    return n;
  }

  function currentMonitor() {
    if (!state.monitors.length) return null;
    return state.monitors.find((m) => m.id === state.selectedMonitor) || state.monitors[0];
  }

  // ---------- rendering ----------

  function renderAll() {
    renderBanners();
    renderTabs();
    buildTypeButtons();
    syncControls();
    renderPreview();
  }

  function renderBanners() {
    const notice = $('notice');
    if (state.notice) {
      notice.textContent = state.notice;
      notice.classList.remove('hidden');
    } else {
      notice.classList.add('hidden');
    }
    const perm = $('permission');
    if (state.permission === 'needs-accessibility') {
      perm.classList.remove('hidden');
    } else {
      perm.classList.add('hidden');
    }
    $('snapToggleWrap').classList.toggle('hidden', !state.canDragSnap);
  }

  function renderTabs() {
    const wrap = $('monitorTabs');
    wrap.textContent = '';
    state.monitors.forEach((m, i) => {
      const btn = el('button', 'tab' + (m.id === state.selectedMonitor ? ' active' : ''));
      btn.type = 'button';
      const label = '屏幕 ' + (i + 1) + ' · ' + m.bounds.w + '×' + m.bounds.h + ' · ' + m.layout.count + '块';
      btn.appendChild(document.createTextNode(label));
      if (m.primary) {
        btn.appendChild(el('span', 'primary-tag', '主屏'));
      }
      btn.addEventListener('click', () => {
        if (state.selectedMonitor === m.id) return;
        state.selectedMonitor = m.id;
        syncControls();
        renderTabs();
        renderPreview();
      });
      wrap.appendChild(btn);
    });
  }

  function buildTypeButtons() {
    const wrap = $('typeButtons');
    if (wrap.childElementCount) return;
    TYPE_LABELS.forEach(([type, label]) => {
      const b = el('button', 'seg-btn', label);
      b.type = 'button';
      b.dataset.type = type;
      b.addEventListener('click', () => {
        const m = currentMonitor();
        if (!m || m.layout.type === type) return;
        m.layout.type = type;
        syncControls();
        scheduleLayout(false);
      });
      wrap.appendChild(b);
    });
  }

  function syncControls() {
    const m = currentMonitor();
    const typeBtns = $('typeButtons').querySelectorAll('.seg-btn');
    if (!m) {
      $('countRange').disabled = true;
      $('ratioRange').disabled = true;
      $('applyAllBtn').disabled = true;
      return;
    }
    $('countRange').disabled = false;
    $('ratioRange').disabled = false;
    $('applyAllBtn').disabled = false;
    const l = m.layout;
    typeBtns.forEach((b) => b.classList.toggle('active', b.dataset.type === l.type));
    $('countRange').value = String(l.count);
    $('countValue').textContent = String(l.count);
    const pct = Math.round((l.ratio || 0.6) * 100);
    $('ratioRange').value = String(pct);
    $('ratioValue').textContent = pct + '%';
    $('ratioControl').classList.toggle('hidden', !NEEDS_RATIO.has(l.type));
  }

  function renderPreview() {
    const layer = $('zonesLayer');
    const preview = $('preview');
    const empty = $('previewEmpty');
    layer.textContent = '';
    const m = currentMonitor();
    if (!m) {
      $('previewMeta').textContent = '';
      preview.style.aspectRatio = '16 / 9';
      empty.textContent = state.notice || '未检测到屏幕';
      empty.classList.remove('hidden');
      return;
    }
    empty.classList.add('hidden');
    preview.style.aspectRatio = m.rect.w + ' / ' + m.rect.h;
    const idx = state.monitors.findIndex((x) => x.id === m.id) + 1;
    $('previewMeta').textContent =
      '屏幕 ' + idx + ' · ' + m.rect.w + '×' + m.rect.h + ' · ' + m.zones.length + ' 块';
    const totalW = m.rect.w || 1;
    const totalH = m.rect.h || 1;
    m.zones.forEach((z) => {
      const r = z.rect;
      const zone = el('div', 'zone');
      zone.style.left = ((r.x - m.rect.x) / totalW) * 100 + '%';
      zone.style.top = ((r.y - m.rect.y) / totalH) * 100 + '%';
      zone.style.width = (r.w / totalW) * 100 + '%';
      zone.style.height = (r.h / totalH) * 100 + '%';
      zone.appendChild(el('span', 'zone-index', String(z.index + 1)));
      layer.appendChild(zone);
    });
  }

  // ---------- actions ----------

  let layoutTimer = null;
  let layoutSeq = 0;

  function scheduleLayout(immediate) {
    clearTimeout(layoutTimer);
    layoutTimer = setTimeout(() => { void commitLayout(); }, immediate ? 0 : 110);
  }

  async function commitLayout() {
    const m = currentMonitor();
    if (!m) return;
    const seq = ++layoutSeq;
    try {
      const res = await invoke('set_layout', {
        monitorId: m.id,
        layout: { type: m.layout.type, count: m.layout.count, ratio: m.layout.ratio },
      });
      if (seq !== layoutSeq) return;
      const cur = state.monitors.find((x) => x.id === m.id);
      if (cur && res) {
        cur.layout = res.layout;
        cur.zones = res.zones;
      }
      renderTabs();
      syncControls();
      renderPreview();
    } catch (e) {
      toast(errText(e), 'error');
      void reloadState();
    }
  }

  async function applyAll() {
    const m = currentMonitor();
    if (!m) return;
    const btn = $('applyAllBtn');
    btn.disabled = true;
    try {
      const res = await invoke('apply_all', {
        layout: { type: m.layout.type, count: m.layout.count, ratio: m.layout.ratio },
      });
      if (res.monitors) state.monitors = res.monitors;
      if (res.defaultLayout) state.defaultLayout = res.defaultLayout;
      if (!state.monitors.some((x) => x.id === state.selectedMonitor)) {
        state.selectedMonitor = state.monitors.length ? state.monitors[0].id : null;
      }
      renderTabs();
      syncControls();
      renderPreview();
      toast('已应用到全部屏幕', 'ok');
    } catch (e) {
      toast(errText(e), 'error');
    } finally {
      btn.disabled = false;
    }
  }

  async function reloadState() {
    try {
      const st = await invoke('get_state');
      state.version = st.version || '';
      state.platform = st.platform || '';
      state.monitors = st.monitors || [];
      state.snapOnDrag = !!st.snapOnDrag;
      state.defaultLayout = st.defaultLayout || null;
      state.permission = st.permission || 'ok';
      state.notice = st.notice || '';
      state.canDragSnap = st.canDragSnap !== false;
      state.showGuides = st.showGuides !== false;
      if (!state.monitors.some((m) => m.id === state.selectedMonitor)) {
        state.selectedMonitor = state.monitors.length ? state.monitors[0].id : null;
      }
      $('snapToggle').checked = state.snapOnDrag;
      $('guidesToggle').checked = state.showGuides;
      $('snapToggle').disabled = !state.canDragSnap;
      $('version').textContent = state.version ? 'v' + state.version + ' · ' + state.platform : state.platform;
      renderAll();
    } catch (e) {
      toast(errText(e), 'error');
      $('notice').textContent = errText(e);
      $('notice').classList.remove('hidden');
    }
  }

  // ---------- events ----------

  $('countRange').addEventListener('input', (ev) => {
    const m = currentMonitor();
    if (!m) return;
    const v = Math.max(2, Math.min(16, parseInt(ev.target.value, 10) || 4));
    m.layout.count = v;
    $('countValue').textContent = String(v);
    scheduleLayout(false);
  });
  $('ratioRange').addEventListener('input', (ev) => {
    const m = currentMonitor();
    if (!m) return;
    const pct = Math.max(20, Math.min(80, parseInt(ev.target.value, 10) || 60));
    m.layout.ratio = pct / 100;
    $('ratioValue').textContent = pct + '%';
    scheduleLayout(false);
  });
  $('applyAllBtn').addEventListener('click', () => { void applyAll(); });

  $('guidesToggle').addEventListener('change', async (ev) => {
    const enabled = !!ev.target.checked;
    try {
      await invoke('set_show_guides', { enabled });
      state.showGuides = enabled;
      toast(enabled ? '已在屏幕上显示分屏虚线' : '已隐藏屏幕分屏虚线', 'ok');
    } catch (e) {
      ev.target.checked = !enabled;
      toast(errText(e), 'error');
    }
  });
  $('snapToggle').addEventListener('change', async (ev) => {
    const enabled = !!ev.target.checked;
    try {
      await invoke('set_snap_on_drag', { enabled });
      state.snapOnDrag = enabled;
      toast(enabled ? '已开启拖动窗口自动吸附' : '已关闭拖动窗口自动吸附', 'ok');
    } catch (e) {
      ev.target.checked = !enabled;
      toast(errText(e), 'error');
    }
  });

  let permPollTimer = null;
  $('grantBtn').addEventListener('click', async () => {
    try {
      await invoke('request_permission');
      toast('请在系统设置中开启辅助功能权限，授权后将自动刷新');
      if (permPollTimer) clearInterval(permPollTimer);
      let tries = 0;
      permPollTimer = setInterval(async () => {
        tries += 1;
        if (tries > 80) {
          clearInterval(permPollTimer);
          permPollTimer = null;
          return;
        }
        try {
          const st = await invoke('get_state');
          const prev = state.permission;
          state.permission = st.permission || 'ok';
          renderBanners();
          if (prev !== 'ok' && state.permission === 'ok') {
            clearInterval(permPollTimer);
            permPollTimer = null;
            toast('辅助功能权限已生效', 'ok');
            void reloadState();
          }
        } catch (e) { /* keep polling */ }
      }, 1500);
    } catch (e) {
      toast(errText(e), 'error');
    }
  });

  let lastRefresh = 0;
  function refreshOnShow() {
    const now = Date.now();
    if (now - lastRefresh > 1200) {
      lastRefresh = now;
      void reloadState();
    }
  }
  window.addEventListener('focus', refreshOnShow);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') refreshOnShow();
  });

  if (!invoke) {
    $('notice').textContent = '未检测到 Tauri 运行时，请通过桌面应用启动。';
    $('notice').classList.remove('hidden');
  } else {
    void reloadState();
  }
})();
