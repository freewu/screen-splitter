(() => {
  'use strict';

  const $ = (id) => document.getElementById(id);
  const params = new URLSearchParams(location.search);
  let token = params.get('t') || sessionStorage.getItem('ss_token') || '';
  if (params.get('t')) sessionStorage.setItem('ss_token', token);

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
    windows: [],
    snapOnDrag: true,
    defaultLayout: null,
    permission: 'ok',
    notice: '',
    canDragSnap: true,
    selectedMonitor: null,
    selectedWindow: null,
    assignments: new Map(), // "monitorId::zoneIndex" -> window snapshot
    query: '',
  };

  let toastTimer = null;
  function toast(msg, kind) {
    const t = $('toast');
    t.textContent = msg;
    t.className = 'toast show' + (kind ? ' ' + kind : '');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { t.className = 'toast'; }, 2600);
  }

  async function api(path, opts = {}) {
    const headers = { 'X-Auth-Token': token };
    if (opts.body !== undefined) headers['Content-Type'] = 'application/json';
    let res;
    try {
      res = await fetch(path, {
        method: opts.method || 'GET',
        headers,
        body: opts.body !== undefined ? JSON.stringify(opts.body) : undefined,
      });
    } catch (e) {
      throw new Error('无法连接本地服务，请从托盘图标重新打开设置');
    }
    let data = null;
    try { data = await res.json(); } catch (e) { /* ignore */ }
    if (!res.ok) {
      throw new Error((data && data.error) || '请求失败 (' + res.status + ')');
    }
    return data || {};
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

  function assignmentKey(monitorId, zoneIndex) {
    return monitorId + '::' + zoneIndex;
  }

  function pruneAssignments() {
    const ids = new Set(state.windows.map((w) => w.id));
    for (const [key, val] of state.assignments) {
      if (!ids.has(val.id)) state.assignments.delete(key);
    }
    if (state.selectedWindow && !ids.has(state.selectedWindow)) {
      state.selectedWindow = null;
    }
  }

  function clearMonitorAssignments(monitorId) {
    for (const key of Array.from(state.assignments.keys())) {
      if (key.startsWith(monitorId + '::')) state.assignments.delete(key);
    }
  }

  // ---------- rendering ----------

  function renderAll() {
    renderBanners();
    renderTabs();
    buildTypeButtons();
    syncControls();
    renderPreview();
    renderWindows();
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
    const snapWrap = $('snapToggleWrap');
    if (!state.canDragSnap) {
      snapWrap.classList.add('hidden');
    } else {
      snapWrap.classList.remove('hidden');
    }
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
        if (!m) return;
        if (m.layout.type === type) return;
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
      preview.style.aspectRatio = '16 / 9';
      empty.textContent = state.notice || '未检测到屏幕';
      empty.classList.remove('hidden');
      return;
    }
    empty.classList.add('hidden');
    preview.style.aspectRatio = m.rect.w + ' / ' + m.rect.h;
    const totalW = m.rect.w || 1;
    const totalH = m.rect.h || 1;
    m.zones.forEach((z) => {
      const r = z.rect;
      const zone = el('div', 'zone');
      zone.dataset.index = String(z.index);
      zone.style.left = ((r.x - m.rect.x) / totalW) * 100 + '%';
      zone.style.top = ((r.y - m.rect.y) / totalH) * 100 + '%';
      zone.style.width = (r.w / totalW) * 100 + '%';
      zone.style.height = (r.h / totalH) * 100 + '%';
      if (state.selectedWindow) zone.classList.add('selected-target');

      zone.appendChild(el('span', 'zone-index', String(z.index + 1)));

      const assignment = state.assignments.get(assignmentKey(m.id, z.index));
      if (assignment) {
        const chip = el('div', 'zone-chip');
        if (assignment.icon) {
          const img = el('img');
          img.src = assignment.icon;
          img.alt = '';
          chip.appendChild(img);
        } else {
          const fb = el('div', 'fallback', (assignment.app || '?').slice(0, 1).toUpperCase());
          fb.style.display = 'flex';
          fb.style.alignItems = 'center';
          fb.style.justifyContent = 'center';
          fb.style.background = '#1c3159';
          fb.style.fontSize = '10px';
          fb.style.fontWeight = '700';
          chip.appendChild(fb);
        }
        const name = el('span', 'name', assignment.app || assignment.title || '窗口');
        name.title = (assignment.app ? assignment.app + ' — ' : '') + (assignment.title || '');
        chip.appendChild(name);
        const clear = el('button', 'clear', '×');
        clear.type = 'button';
        clear.title = '清除标记（不会移动窗口）';
        clear.addEventListener('click', (ev) => {
          ev.stopPropagation();
          state.assignments.delete(assignmentKey(m.id, z.index));
          renderPreview();
        });
        chip.appendChild(clear);
        zone.appendChild(chip);
      } else {
        zone.appendChild(el('span', 'zone-empty-label', '+'));
      }

      zone.addEventListener('dragover', (ev) => {
        if (!ev.dataTransfer) return;
        ev.preventDefault();
        ev.dataTransfer.dropEffect = 'copy';
        zone.classList.add('drag-over');
      });
      zone.addEventListener('dragleave', () => zone.classList.remove('drag-over'));
      zone.addEventListener('drop', (ev) => {
        ev.preventDefault();
        zone.classList.remove('drag-over');
        let winId = '';
        try { winId = ev.dataTransfer.getData('text/plain'); } catch (e) { /* ignore */ }
        if (!winId) winId = state.selectedWindow || '';
        if (!winId) {
          toast('请先拖动右侧的程序到分屏区域', 'error');
          return;
        }
        snapWindow(winId, z.index);
      });
      zone.addEventListener('click', () => {
        if (state.selectedWindow) {
          snapWindow(state.selectedWindow, z.index);
        } else {
          toast('请先选中或拖动右侧的程序');
        }
      });
      layer.appendChild(zone);
    });
  }

  function filteredWindows() {
    const q = state.query.trim().toLowerCase();
    if (!q) return state.windows;
    return state.windows.filter((w) => {
      return (w.app || '').toLowerCase().includes(q) || (w.title || '').toLowerCase().includes(q);
    });
  }

  function renderWindows() {
    const list = $('windowsList');
    list.textContent = '';
    const wins = filteredWindows();
    $('windowCount').textContent = String(state.windows.length);
    $('windowsEmpty').classList.toggle('hidden', wins.length > 0);
    wins.forEach((w) => {
      const card = el('div', 'win-card' + (w.id === state.selectedWindow ? ' selected' : ''));
      card.draggable = true;
      card.dataset.id = w.id;
      if (w.icon) {
        const img = el('img', 'win-icon');
        img.src = w.icon;
        img.alt = '';
        card.appendChild(img);
      } else {
        const fb = el('div', 'win-icon fallback', (w.app || '?').slice(0, 1).toUpperCase());
        card.appendChild(fb);
      }
      const meta = el('div', 'win-meta');
      const appRow = el('div', 'win-app');
      appRow.appendChild(el('span', '', w.app || '未知程序'));
      if (w.minimized) appRow.appendChild(el('span', 'min-tag', '已最小化'));
      meta.appendChild(appRow);
      const title = el('div', 'win-title', w.title || '');
      title.title = w.title || '';
      meta.appendChild(title);
      card.appendChild(meta);
      card.appendChild(el('div', 'win-grip', '⋮⋮'));

      card.addEventListener('click', () => {
        state.selectedWindow = state.selectedWindow === w.id ? null : w.id;
        renderWindows();
        renderPreview();
      });
      card.addEventListener('dragstart', (ev) => {
        state.selectedWindow = w.id;
        card.classList.add('dragging');
        try {
          ev.dataTransfer.effectAllowed = 'copy';
          ev.dataTransfer.setData('text/plain', w.id);
        } catch (e) { /* ignore */ }
        renderPreview();
      });
      card.addEventListener('dragend', () => {
        card.classList.remove('dragging');
        document.querySelectorAll('.zone.drag-over').forEach((z) => z.classList.remove('drag-over'));
      });
      list.appendChild(card);
    });

    let hint = '未选中程序';
    if (state.selectedWindow) {
      const w = state.windows.find((x) => x.id === state.selectedWindow);
      if (w) hint = '已选中：' + (w.app || '') + ' · ' + (w.title || '') + '（点击分屏即可放置）';
    }
    const selectedHint = $('selectedHint');
    selectedHint.textContent = hint;
    selectedHint.title = hint;
    selectedHint.style.whiteSpace = 'nowrap';
    selectedHint.style.overflow = 'hidden';
    selectedHint.style.textOverflow = 'ellipsis';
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
    const payload = {
      monitorId: m.id,
      layout: { type: m.layout.type, count: m.layout.count, ratio: m.layout.ratio },
    };
    try {
      const res = await api('/api/layout', { method: 'POST', body: payload });
      if (seq !== layoutSeq) return;
      const cur = state.monitors.find((x) => x.id === m.id);
      if (cur && res.monitor) {
        const changed = cur.layout.type !== res.monitor.layout.type ||
          cur.layout.count !== res.monitor.layout.count ||
          Math.abs((cur.layout.ratio || 0) - (res.monitor.layout.ratio || 0)) > 0.0001;
        cur.layout = res.monitor.layout;
        cur.zones = res.monitor.zones;
        if (changed) clearMonitorAssignments(cur.id);
      }
      renderTabs();
      renderPreview();
    } catch (e) {
      toast(e.message, 'error');
      void reloadState();
    }
  }

  async function applyAll() {
    const m = currentMonitor();
    if (!m) return;
    const btn = $('applyAllBtn');
    btn.disabled = true;
    try {
      const res = await api('/api/layout/apply-all', {
        method: 'POST',
        body: { layout: { type: m.layout.type, count: m.layout.count, ratio: m.layout.ratio } },
      });
      if (res.monitors) state.monitors = res.monitors;
      if (res.defaultLayout) state.defaultLayout = res.defaultLayout;
      state.assignments.clear();
      if (!state.monitors.some((x) => x.id === state.selectedMonitor)) {
        state.selectedMonitor = state.monitors.length ? state.monitors[0].id : null;
      }
      renderTabs();
      syncControls();
      renderPreview();
      toast('已应用到全部屏幕', 'ok');
    } catch (e) {
      toast(e.message, 'error');
    } finally {
      btn.disabled = false;
    }
  }

  async function snapWindow(windowId, zoneIndex) {
    const m = currentMonitor();
    if (!m) return;
    const w = state.windows.find((x) => x.id === windowId);
    try {
      await api('/api/snap', {
        method: 'POST',
        body: { windowId, monitorId: m.id, zoneIndex },
      });
      if (w) {
        state.assignments.set(assignmentKey(m.id, zoneIndex), {
          id: w.id, app: w.app, title: w.title, icon: w.icon,
        });
      }
      renderPreview();
      toast(((w && w.app) || '窗口') + ' 已占满分屏 ' + (zoneIndex + 1), 'ok');
    } catch (e) {
      toast(e.message, 'error');
    }
  }

  async function refreshWindows(silent) {
    try {
      const res = await api('/api/windows');
      const prevPerm = state.permission;
      state.windows = res.windows || [];
      state.permission = res.permission || 'ok';
      pruneAssignments();
      renderBanners();
      renderWindows();
      renderPreview();
      if (prevPerm !== 'ok' && state.permission === 'ok') {
        void reloadState();
      }
      if (!silent) toast('窗口列表已刷新');
    } catch (e) {
      if (!silent) toast(e.message, 'error');
    }
  }

  async function reloadState() {
    try {
      const st = await api('/api/state');
      state.version = st.version || '';
      state.platform = st.platform || '';
      state.monitors = st.monitors || [];
      state.windows = st.windows || [];
      state.snapOnDrag = !!st.snapOnDrag;
      state.defaultLayout = st.defaultLayout || null;
      state.permission = st.permission || 'ok';
      state.notice = st.notice || '';
      state.canDragSnap = st.canDragSnap !== false;
      if (!state.monitors.some((m) => m.id === state.selectedMonitor)) {
        state.selectedMonitor = state.monitors.length ? state.monitors[0].id : null;
      }
      $('snapToggle').checked = state.snapOnDrag;
      $('snapToggle').disabled = !state.canDragSnap;
      $('version').textContent = state.version ? 'v' + state.version + ' · ' + state.platform : state.platform;
      pruneAssignments();
      renderAll();
    } catch (e) {
      toast(e.message, 'error');
      $('notice').textContent = e.message;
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
  $('refreshBtn').addEventListener('click', () => { void refreshWindows(false); });
  $('refreshBtn2').addEventListener('click', () => { void refreshWindows(false); });
  $('searchInput').addEventListener('input', (ev) => {
    state.query = ev.target.value || '';
    renderWindows();
  });
  $('snapToggle').addEventListener('change', async (ev) => {
    const enabled = !!ev.target.checked;
    try {
      await api('/api/settings', { method: 'POST', body: { snapOnDrag: enabled } });
      state.snapOnDrag = enabled;
      toast(enabled ? '已开启拖动窗口自动吸附' : '已关闭拖动窗口自动吸附', 'ok');
    } catch (e) {
      ev.target.checked = !enabled;
      toast(e.message, 'error');
    }
  });

  let permPollTimer = null;
  $('grantBtn').addEventListener('click', async () => {
    try {
      await api('/api/permission/request', { method: 'POST', body: {} });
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
          const res = await api('/api/windows');
          state.windows = res.windows || [];
          state.permission = res.permission || 'ok';
          pruneAssignments();
          renderBanners();
          renderWindows();
          if (state.permission === 'ok') {
            clearInterval(permPollTimer);
            permPollTimer = null;
            toast('辅助功能权限已生效', 'ok');
            void reloadState();
          }
        } catch (e) { /* keep polling */ }
      }, 1500);
    } catch (e) {
      toast(e.message, 'error');
    }
  });

  let lastRefresh = 0;
  window.addEventListener('focus', () => {
    const now = Date.now();
    if (now - lastRefresh > 1200) {
      lastRefresh = now;
      void refreshWindows(true);
    }
  });
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') {
      const now = Date.now();
      if (now - lastRefresh > 1200) {
        lastRefresh = now;
        void refreshWindows(true);
      }
    }
  });

  if (!token) {
    $('notice').textContent = '缺少访问令牌，请从系统托盘图标重新打开设置面板。';
    $('notice').classList.remove('hidden');
  } else {
    void reloadState();
  }
})();
