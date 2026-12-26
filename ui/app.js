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
  const TYPE_NAMES = Object.fromEntries(TYPE_LABELS);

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
    loaded: false,
  };

  let toastTimer = null;
  function toast(msg, kind) {
    const t = $('toast');
    t.textContent = msg;
    t.className = 'toast show' + (kind ? ' ' + kind : '');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { t.className = 'toast'; }, 2600);
  }

  let loadingTimer = null;
  let loadingVisible = true;
  let loadingPending = false;

  function setLoading(visible, text) {
    loadingVisible = visible;
    const overlay = $('loading');
    if (!overlay) return;
    if (text) $('loadingText').textContent = text;
    overlay.classList.toggle('hidden', !visible);
    document.body.classList.toggle('is-loading', visible);
    overlay.setAttribute('aria-busy', visible ? 'true' : 'false');
  }

  // 首次进入立即展示；后续刷新延迟 140ms 再展示，避免快速请求时闪烁。
  function beginLoading(initial) {
    loadingPending = true;
    clearTimeout(loadingTimer);
    loadingTimer = null;
    if (initial || loadingVisible) {
      setLoading(true, '正在读取屏幕信息…');
      return;
    }
    loadingTimer = setTimeout(() => {
      if (!loadingPending) return;
      setLoading(true, '正在读取屏幕信息…');
    }, 140);
  }

  function endLoading() {
    loadingPending = false;
    clearTimeout(loadingTimer);
    loadingTimer = null;
    setLoading(false);
  }

  function el(tag, className, text) {
    const n = document.createElement(tag);
    if (className) n.className = className;
    if (text !== undefined && text !== null) n.textContent = text;
    return n;
  }

  function primaryMonitor() {
    return state.monitors.find((m) => m.primary) || state.monitors[0] || null;
  }

  function currentMonitor() {
    if (!state.monitors.length) return null;
    return state.monitors.find((m) => m.id === state.selectedMonitor) || primaryMonitor();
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
      const active = m.id === state.selectedMonitor;
      const btn = el('button', 'tab' + (active ? ' active' : ''));
      btn.type = 'button';
      btn.dataset.monitor = m.id;
      btn.title = (m.name ? m.name + ' · ' : '') +
        m.bounds.w + '×' + m.bounds.h + ' · ' + (TYPE_NAMES[m.layout.type] || m.layout.type) + ' ' + m.layout.count + ' 块';

      const title = el('span', 'tab-title');
      title.appendChild(document.createTextNode('屏幕 ' + (i + 1)));
      if (m.primary) title.appendChild(el('span', 'primary-tag', '主屏'));
      const summary = m.enabled === false
        ? '已关闭分屏'
        : (TYPE_NAMES[m.layout.type] || m.layout.type) + ' ' + m.layout.count + ' 块' +
          (m.show_guides === false ? ' · 无虚线' : '');
      const sub = el('span', 'tab-sub', m.bounds.w + '×' + m.bounds.h + ' · ' + summary);
      btn.classList.toggle('off', m.enabled === false);
      btn.appendChild(title);
      btn.appendChild(sub);

      btn.addEventListener('click', () => {
        if (state.selectedMonitor === m.id) return;
        // 切换前先把上一屏幕尚未提交的修改落盘，避免丢失或串到新屏幕。
        flushPendingCommit();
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
      $('monitorEnabled').checked = false;
      $('monitorEnabled').disabled = true;
      $('monitorGuides').checked = false;
      $('monitorGuides').disabled = true;
      $('controls').classList.add('disabled');
      $('countRange').disabled = true;
      $('ratioRange').disabled = true;
      $('applyAllBtn').disabled = true;
      typeBtns.forEach((b) => (b.disabled = true));
      return;
    }
    const enabled = m.enabled !== false;
    $('monitorEnabled').checked = enabled;
    $('monitorEnabled').disabled = false;
    $('monitorGuides').checked = m.show_guides !== false;
    $('monitorGuides').disabled = !enabled;
    $('monitorGuides').closest('.switch').classList.toggle('disabled', !enabled);
    $('controls').classList.toggle('disabled', !enabled);
    typeBtns.forEach((b) => (b.disabled = !enabled));
    $('countRange').disabled = !enabled;
    $('ratioRange').disabled = !enabled;
    $('applyAllBtn').disabled = !enabled;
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
    if (m.enabled === false) {
      $('previewMeta').textContent = '屏幕 ' + idx + ' · ' + m.rect.w + '×' + m.rect.h + ' · 已关闭分屏';
      empty.textContent = '此屏幕已关闭分屏，可在左侧开启「此屏幕使用分屏」';
      empty.classList.remove('hidden');
      return;
    }
    $('previewMeta').textContent =
      '屏幕 ' + idx + ' · ' + m.rect.w + '×' + m.rect.h + ' · ' + m.zones.length + ' 块' +
      (m.show_guides === false ? ' · 虚线已关' : '');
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
  let pendingCommit = null;

  function scheduleLayout(immediate) {
    const m = currentMonitor();
    if (!m) return;
    pendingCommit = {
      monitorId: m.id,
      layout: { type: m.layout.type, count: m.layout.count, ratio: m.layout.ratio },
    };
    clearTimeout(layoutTimer);
    layoutTimer = setTimeout(() => {
      const p = pendingCommit;
      pendingCommit = null;
      if (p) void commitLayout(p);
    }, immediate ? 0 : 110);
  }

  function flushPendingCommit() {
    clearTimeout(layoutTimer);
    layoutTimer = null;
    const p = pendingCommit;
    pendingCommit = null;
    if (p) void commitLayout(p);
  }

  async function commitLayout(payload) {
    try {
      const res = await invoke('set_layout', {
        monitorId: payload.monitorId,
        layout: payload.layout,
      });
      const cur = state.monitors.find((x) => x.id === payload.monitorId);
      if (cur && res) {
        cur.layout = res.layout;
        cur.zones = res.zones;
      }
      renderTabs();
      // 只有该屏幕仍是当前标签页时才刷新左侧控件与右侧预览。
      if (state.selectedMonitor === payload.monitorId) {
        syncControls();
        renderPreview();
      }
    } catch (e) {
      toast(errText(e), 'error');
      void reloadState();
    }
  }

  async function applyAll() {
    const m = currentMonitor();
    if (!m) return;
    clearTimeout(layoutTimer);
    pendingCommit = null;
    const btn = $('applyAllBtn');
    btn.disabled = true;
    try {
      const res = await invoke('apply_all', {
        layout: { type: m.layout.type, count: m.layout.count, ratio: m.layout.ratio },
      });
      if (res.monitors) state.monitors = res.monitors;
      if (res.defaultLayout) state.defaultLayout = res.defaultLayout;
      if (!state.monitors.some((x) => x.id === state.selectedMonitor)) {
        const pm = primaryMonitor();
        state.selectedMonitor = pm ? pm.id : null;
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

  function applyMonitors(list) {
    if (!Array.isArray(list)) return;
    state.monitors = list;
    if (!state.monitors.some((x) => x.id === state.selectedMonitor)) {
      const pm = primaryMonitor();
      state.selectedMonitor = pm ? pm.id : null;
    }
    renderTabs();
    syncControls();
    renderPreview();
  }

  async function reloadState(initial) {
    beginLoading(!!initial || !state.loaded);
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
        // 默认展示主屏幕。
        const pm = primaryMonitor();
        state.selectedMonitor = pm ? pm.id : null;
      }
      $('snapToggle').checked = state.snapOnDrag;
      $('guidesToggle').checked = state.showGuides;
      $('snapToggle').disabled = !state.canDragSnap;
      $('version').textContent = state.version ? 'v' + state.version + ' · ' + state.platform : state.platform;
      state.loaded = true;
      renderAll();
      endLoading();
    } catch (e) {
      state.loaded = true;
      endLoading();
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

  $('monitorEnabled').addEventListener('change', async (ev) => {
    const m = currentMonitor();
    if (!m) return;
    const enabled = !!ev.target.checked;
    try {
      const list = await invoke('set_monitor_enabled', { monitorId: m.id, enabled });
      applyMonitors(list);
      toast(enabled ? '已开启此屏幕分屏' : '已关闭此屏幕分屏', 'ok');
    } catch (e) {
      ev.target.checked = !enabled;
      toast(errText(e), 'error');
    }
  });
  $('monitorGuides').addEventListener('change', async (ev) => {
    const m = currentMonitor();
    if (!m) return;
    const enabled = !!ev.target.checked;
    try {
      const list = await invoke('set_monitor_guides', { monitorId: m.id, enabled });
      applyMonitors(list);
      toast(enabled ? '已在此屏幕显示分屏虚线' : '已隐藏此屏幕分屏虚线', 'ok');
    } catch (e) {
      ev.target.checked = !enabled;
      toast(errText(e), 'error');
    }
  });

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
      flushPendingCommit();
      void reloadState();
    }
  }
  window.addEventListener('focus', refreshOnShow);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') refreshOnShow();
  });

  if (!invoke) {
    setLoading(false);
    $('notice').textContent = '未检测到 Tauri 运行时，请通过桌面应用启动。';
    $('notice').classList.remove('hidden');
  } else {
    void reloadState(true);
  }
})();
