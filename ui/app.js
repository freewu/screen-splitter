(() => {
  'use strict';

  const $ = (id) => document.getElementById(id);
  const tauri = window.__TAURI__;
  const invoke = tauri && tauri.core ? tauri.core.invoke : null;
  const errText = (e) => (typeof e === 'string' ? e : (e && e.message) || String(e));

  const TYPE_KEYS = ['grid', 'columns', 'rows', 'main-left', 'main-right', 'main-top', 'main-bottom'];
  const GRID_FILLS = ['top-more', 'bottom-more'];
  const NEEDS_RATIO = new Set(['main-left', 'main-right', 'main-top', 'main-bottom']);
  const LANGUAGES = ['zh-CN', 'zh-TW', 'en', 'ja', 'es'];

  const I18N = {
    'zh-CN': {
      appName: '分屏助手',
      docTitle: '分屏助手 · Screen Splitter',
      guidesToggle: '屏幕显示分屏虚线',
      guidesToggleTitle: '在屏幕上以虚线显示各分屏区域（鼠标可穿透）',
      snapToggle: '拖动窗口自动吸附',
      snapToggleTitle: '在桌面上拖动窗口到分屏区域时自动吸附',
      autoStartToggle: '开机自动启动',
      autoStartTitle: '登录系统后自动在后台启动分屏助手',
      permissionText: '需要「辅助功能」权限才能移动其它应用的窗口，请先授权。',
      grant: '去授权',
      settingsTitle: '分屏设置',
      previewTitle: '分屏预览',
      enableSplit: '开启分屏',
      enableSplitTitle: '关闭后该屏幕不参与分屏，也不会吸附窗口',
      showGuidesMonitor: '显示虚线',
      showGuidesMonitorTitle: '控制当前屏幕是否在桌面上显示分屏虚线',
      guideColor: '虚线颜色',
      layoutMode: '分屏方式',
      gridFill: '网格排布',
      gridFillTopMore: '上多下少',
      gridFillBottomMore: '上少下多',
      gridFillTitle: '网格模式下分屏数量无法平均分行时，选择上方更多还是下方更多',
      countPrefix: '分屏数量',
      countSuffix: '块',
      mainRatioPrefix: '主区域比例',
      applyAll: '应用到全部屏幕',
      settingsHint: '调整左侧分屏方式、数量与比例，右侧实时预览当前屏幕的分屏区域。',
      previewHint: '在桌面上拖动任意窗口到分屏区域松手，即可自动<strong>吸附并占满</strong>该区域；分屏区域会以虚线显示在屏幕上。',
      loadingText: '正在读取屏幕信息…',
      loadingSub: '正在检测显示器并生成分屏区域',
      languageLabel: '界面语言',
      themeLabel: '界面主题',
      themeDark: '深色',
      themeLight: '浅色',
      switchToLight: '切换到浅色',
      switchToDark: '切换到深色',
      type_grid: '网格',
      type_columns: '纵向列',
      type_rows: '横向行',
      type_main_left: '主左',
      type_main_right: '主右',
      type_main_top: '主上',
      type_main_bottom: '主下',
      screenLabel: '屏幕 {n}',
      primaryTag: '主屏',
      closedSplit: '已关闭分屏',
      noGuidesShort: '无虚线',
      summaryZones: '{kind} {count} 块',
      previewMeta: '屏幕 {idx} · {w}×{h} · {count} 块',
      previewMetaNoGuides: '屏幕 {idx} · {w}×{h} · {count} 块 · 虚线已关',
      previewMetaClosed: '屏幕 {idx} · {w}×{h} · 已关闭分屏',
      previewEmptyNoMonitor: '未检测到屏幕',
      previewEmptyDisabled: '此屏幕已关闭分屏，可在左侧打开「开启分屏」',
      toastAppliedAll: '已应用到全部屏幕',
      toastMonitorOn: '已开启分屏',
      toastMonitorOff: '已关闭分屏',
      toastGuidesOn: '已显示虚线',
      toastGuidesOff: '已隐藏虚线',
      toastGlobalGuidesOn: '已在屏幕上显示分屏虚线',
      toastGlobalGuidesOff: '已隐藏屏幕分屏虚线',
      toastSnapOn: '已开启拖动窗口自动吸附',
      toastSnapOff: '已关闭拖动窗口自动吸附',
      toastAutoStartOn: '已开启开机自动启动',
      toastAutoStartOff: '已关闭开机自动启动',
      toastPermissionRequest: '请在系统设置中开启辅助功能权限，授权后将自动刷新',
      toastPermissionGranted: '辅助功能权限已生效',
      noInvoke: '未检测到 Tauri 运行时，请通过桌面应用启动。',
    },
    'zh-TW': {
      appName: '分屏助手',
      docTitle: '分屏助手 · Screen Splitter',
      guidesToggle: '螢幕顯示分割虛線',
      guidesToggleTitle: '在螢幕上以虛線顯示各分割區域（滑鼠可穿透）',
      snapToggle: '拖曳視窗自動吸附',
      snapToggleTitle: '在桌面上拖曳視窗到分割區域時自動吸附',
      autoStartToggle: '開機自動啟動',
      autoStartTitle: '登入系統後自動在背景啟動分屏助手',
      permissionText: '需要「輔助功能」權限才能移動其他應用程式的視窗，請先授權。',
      grant: '去授權',
      settingsTitle: '分割設定',
      previewTitle: '分割預覽',
      enableSplit: '開啟分割',
      enableSplitTitle: '關閉後該螢幕不參與分割，也不會吸附視窗',
      showGuidesMonitor: '顯示虛線',
      showGuidesMonitorTitle: '控制目前螢幕是否在桌面上顯示分割虛線',
      guideColor: '虛線顏色',
      layoutMode: '分割方式',
      gridFill: '網格排列',
      gridFillTopMore: '上多下少',
      gridFillBottomMore: '上少下多',
      gridFillTitle: '網格模式下分屏數量無法平均分行時，選擇上方較多還是下方較多',
      countPrefix: '分割數量',
      countSuffix: '塊',
      mainRatioPrefix: '主區域比例',
      applyAll: '套用到全部螢幕',
      settingsHint: '調整左側分割方式、數量與比例，右側即時預覽目前螢幕的分割區域。',
      previewHint: '在桌面上拖曳任意視窗到分割區域放手，即可自動<strong>吸附並佔滿</strong>該區域；分割區域會以虛線顯示在螢幕上。',
      loadingText: '正在讀取螢幕資訊…',
      loadingSub: '正在偵測顯示器並產生分割區域',
      languageLabel: '介面語言',
      themeLabel: '介面主題',
      themeDark: '深色',
      themeLight: '淺色',
      switchToLight: '切換到淺色',
      switchToDark: '切換到深色',
      type_grid: '網格',
      type_columns: '縱向列',
      type_rows: '橫向行',
      type_main_left: '主左',
      type_main_right: '主右',
      type_main_top: '主上',
      type_main_bottom: '主下',
      screenLabel: '螢幕 {n}',
      primaryTag: '主螢幕',
      closedSplit: '已關閉分割',
      noGuidesShort: '無虛線',
      summaryZones: '{kind} {count} 塊',
      previewMeta: '螢幕 {idx} · {w}×{h} · {count} 塊',
      previewMetaNoGuides: '螢幕 {idx} · {w}×{h} · {count} 塊 · 虛線已關',
      previewMetaClosed: '螢幕 {idx} · {w}×{h} · 已關閉分割',
      previewEmptyNoMonitor: '未偵測到螢幕',
      previewEmptyDisabled: '此螢幕已關閉分割，可在左側開啟「開啟分割」',
      toastAppliedAll: '已套用到全部螢幕',
      toastMonitorOn: '已開啟分割',
      toastMonitorOff: '已關閉分割',
      toastGuidesOn: '已顯示虛線',
      toastGuidesOff: '已隱藏虛線',
      toastGlobalGuidesOn: '已在螢幕上顯示分割虛線',
      toastGlobalGuidesOff: '已隱藏螢幕分割虛線',
      toastSnapOn: '已開啟拖曳視窗自動吸附',
      toastSnapOff: '已關閉拖曳視窗自動吸附',
      toastAutoStartOn: '已開啟開機自動啟動',
      toastAutoStartOff: '已關閉開機自動啟動',
      toastPermissionRequest: '請在系統設定中開啟輔助功能權限，授權後將自動重新整理',
      toastPermissionGranted: '輔助功能權限已生效',
      noInvoke: '未偵測到 Tauri 執行環境，請透過桌面應用程式啟動。',
    },
    en: {
      appName: 'Screen Splitter',
      docTitle: 'Screen Splitter',
      guidesToggle: 'Show split guides',
      guidesToggleTitle: 'Show split zones as dashed outlines on screen (click-through)',
      snapToggle: 'Snap dragged windows',
      snapToggleTitle: 'Automatically snap a window when dragged onto a split zone',
      autoStartToggle: 'Launch at login',
      autoStartTitle: 'Start Screen Splitter in the background after you sign in',
      permissionText: 'Accessibility permission is required to move other apps’ windows. Please grant it first.',
      grant: 'Grant access',
      settingsTitle: 'Split settings',
      previewTitle: 'Split preview',
      enableSplit: 'Enable split',
      enableSplitTitle: 'When off, this monitor does not split or snap windows',
      showGuidesMonitor: 'Show guides',
      showGuidesMonitorTitle: 'Show dashed split guides on this monitor',
      guideColor: 'Guide color',
      layoutMode: 'Layout',
      gridFill: 'Grid rows',
      gridFillTopMore: 'More on top',
      gridFillBottomMore: 'More on bottom',
      gridFillTitle: 'When grid rows cannot be balanced, choose whether the larger rows go on top or at the bottom',
      countPrefix: 'Zones',
      countSuffix: '',
      mainRatioPrefix: 'Main area ratio',
      applyAll: 'Apply to all monitors',
      settingsHint: 'Adjust the layout, count, and ratio on the left; preview the current monitor on the right.',
      previewHint: 'Drag any window onto a split zone and release to <strong>snap and fill</strong> it automatically; zones are shown as dashed guides on screen.',
      loadingText: 'Reading display info…',
      loadingSub: 'Detecting monitors and generating split zones',
      languageLabel: 'Interface language',
      themeLabel: 'Interface theme',
      themeDark: 'Dark',
      themeLight: 'Light',
      switchToLight: 'Switch to light mode',
      switchToDark: 'Switch to dark mode',
      type_grid: 'Grid',
      type_columns: 'Columns',
      type_rows: 'Rows',
      type_main_left: 'Main left',
      type_main_right: 'Main right',
      type_main_top: 'Main top',
      type_main_bottom: 'Main bottom',
      screenLabel: 'Monitor {n}',
      primaryTag: 'Primary',
      closedSplit: 'Split off',
      noGuidesShort: 'No guides',
      summaryZones: '{kind} {count} zones',
      previewMeta: 'Monitor {idx} · {w}×{h} · {count} zones',
      previewMetaNoGuides: 'Monitor {idx} · {w}×{h} · {count} zones · guides off',
      previewMetaClosed: 'Monitor {idx} · {w}×{h} · split off',
      previewEmptyNoMonitor: 'No monitors detected',
      previewEmptyDisabled: 'Split is off for this monitor. Turn on “Enable split” on the left.',
      toastAppliedAll: 'Applied to all monitors',
      toastMonitorOn: 'Split enabled',
      toastMonitorOff: 'Split disabled',
      toastGuidesOn: 'Guides shown',
      toastGuidesOff: 'Guides hidden',
      toastGlobalGuidesOn: 'Split guides shown on screen',
      toastGlobalGuidesOff: 'Split guides hidden',
      toastSnapOn: 'Drag-to-snap enabled',
      toastSnapOff: 'Drag-to-snap disabled',
      toastAutoStartOn: 'Launch at login enabled',
      toastAutoStartOff: 'Launch at login disabled',
      toastPermissionRequest: 'Enable Accessibility in System Settings; the app will refresh after permission is granted.',
      toastPermissionGranted: 'Accessibility permission is active',
      noInvoke: 'Tauri runtime not found. Please launch the desktop app.',
    },
    ja: {
      appName: '画面分割ツール',
      docTitle: '画面分割ツール · Screen Splitter',
      guidesToggle: '分割ガイドを表示',
      guidesToggleTitle: '画面上に分割領域を破線で表示（クリック透過）',
      snapToggle: 'ドラッグで自動スナップ',
      snapToggleTitle: 'ウィンドウを分割領域にドラッグして離すと自動でスナップ',
      autoStartToggle: '自動起動',
      autoStartTitle: 'ログイン後にバックグラウンドで画面分割ツールを起動します',
      permissionText: '他のアプリのウィンドウを移動するには「アクセシビリティ」権限が必要です。先に許可してください。',
      grant: '許可する',
      settingsTitle: '分割設定',
      previewTitle: '分割プレビュー',
      enableSplit: '分割を有効化',
      enableSplitTitle: 'オフにすると、このモニターでは分割せずウィンドウもスナップしません',
      showGuidesMonitor: 'ガイドを表示',
      showGuidesMonitorTitle: 'このモニターに分割ガイドを破線で表示',
      guideColor: 'ガイドの色',
      layoutMode: '分割方式',
      gridFill: 'グリッド配置',
      gridFillTopMore: '上段多め',
      gridFillBottomMore: '下段多め',
      gridFillTitle: 'グリッドで行を均等に分けられないとき、多い行を上にするか下にするかを選びます',
      countPrefix: '分割数',
      countSuffix: '個',
      mainRatioPrefix: 'メイン領域の比率',
      applyAll: 'すべてのモニターに適用',
      settingsHint: '左側で分割方式・数量・比率を調整し、右側で現在のモニターの分割領域を確認できます。',
      previewHint: '任意のウィンドウを分割領域にドラッグして離すと、自動的に<strong>スナップして領域いっぱい</strong>に配置されます。分割領域は画面上に破線で表示されます。',
      loadingText: '画面情報を読み取り中…',
      loadingSub: 'モニターを検出して分割領域を生成中',
      languageLabel: '表示言語',
      themeLabel: 'テーマ',
      themeDark: 'ダーク',
      themeLight: 'ライト',
      switchToLight: 'ライトモードに切り替え',
      switchToDark: 'ダークモードに切り替え',
      type_grid: 'グリッド',
      type_columns: '縦列',
      type_rows: '横行',
      type_main_left: 'メイン左',
      type_main_right: 'メイン右',
      type_main_top: 'メイン上',
      type_main_bottom: 'メイン下',
      screenLabel: 'モニター {n}',
      primaryTag: 'メイン',
      closedSplit: '分割オフ',
      noGuidesShort: 'ガイドなし',
      summaryZones: '{kind} {count} 個',
      previewMeta: 'モニター {idx} · {w}×{h} · {count} 個',
      previewMetaNoGuides: 'モニター {idx} · {w}×{h} · {count} 個 · ガイドオフ',
      previewMetaClosed: 'モニター {idx} · {w}×{h} · 分割オフ',
      previewEmptyNoMonitor: 'モニターが検出されません',
      previewEmptyDisabled: 'このモニターは分割がオフです。左側の「分割を有効化」をオンにしてください。',
      toastAppliedAll: 'すべてのモニターに適用しました',
      toastMonitorOn: '分割を有効にしました',
      toastMonitorOff: '分割を無効にしました',
      toastGuidesOn: 'ガイドを表示しました',
      toastGuidesOff: 'ガイドを非表示にしました',
      toastGlobalGuidesOn: '画面に分割ガイドを表示しました',
      toastGlobalGuidesOff: '画面の分割ガイドを非表示にしました',
      toastSnapOn: 'ドラッグ時の自動スナップを有効にしました',
      toastSnapOff: 'ドラッグ時の自動スナップを無効にしました',
      toastAutoStartOn: '自動起動を有効にしました',
      toastAutoStartOff: '自動起動を無効にしました',
      toastPermissionRequest: 'システム設定でアクセシビリティを有効にしてください。許可後に自動で更新されます。',
      toastPermissionGranted: 'アクセシビリティ権限が有効になりました',
      noInvoke: 'Tauri ランタイムが見つかりません。デスクトップアプリから起動してください。',
    },
    es: {
      appName: 'Divisor de pantalla',
      docTitle: 'Divisor de pantalla · Screen Splitter',
      guidesToggle: 'Mostrar guías de división',
      guidesToggleTitle: 'Mostrar las zonas de división con líneas discontinuas (atraviesa clics)',
      snapToggle: 'Ajustar al arrastrar',
      snapToggleTitle: 'Ajustar automáticamente la ventana al soltarla sobre una zona',
      autoStartToggle: 'Iniciar al arrancar',
      autoStartTitle: 'Inicia el divisor de pantalla en segundo plano al iniciar sesión',
      permissionText: 'Se requiere permiso de Accesibilidad para mover ventanas de otras apps. Concédelo primero.',
      grant: 'Conceder permiso',
      settingsTitle: 'Ajustes de división',
      previewTitle: 'Vista previa',
      enableSplit: 'Activar división',
      enableSplitTitle: 'Si está desactivado, este monitor no divide ni ajusta ventanas',
      showGuidesMonitor: 'Mostrar guías',
      showGuidesMonitorTitle: 'Mostrar las guías discontinuas de división en este monitor',
      guideColor: 'Color de guías',
      layoutMode: 'Diseño',
      gridFill: 'Filas de cuadrícula',
      gridFillTopMore: 'Más arriba',
      gridFillBottomMore: 'Más abajo',
      gridFillTitle: 'Cuando las filas de la cuadrícula no se pueden equilibrar, elige si las filas más grandes van arriba o abajo',
      countPrefix: 'Zonas',
      countSuffix: '',
      mainRatioPrefix: 'Proporción del área principal',
      applyAll: 'Aplicar a todos los monitores',
      settingsHint: 'Ajusta el diseño, la cantidad y la proporción a la izquierda; a la derecha se muestra la vista previa del monitor actual.',
      previewHint: 'Arrastra cualquier ventana sobre una zona y suéltala para <strong>ajustarla y llenarla</strong> automáticamente; las zonas se muestran como guías discontinuas en la pantalla.',
      loadingText: 'Leyendo información de pantalla…',
      loadingSub: 'Detectando monitores y generando zonas de división',
      languageLabel: 'Idioma de la interfaz',
      themeLabel: 'Tema de la interfaz',
      themeDark: 'Oscuro',
      themeLight: 'Claro',
      switchToLight: 'Cambiar a modo claro',
      switchToDark: 'Cambiar a modo oscuro',
      type_grid: 'Cuadrícula',
      type_columns: 'Columnas',
      type_rows: 'Filas',
      type_main_left: 'Principal izq.',
      type_main_right: 'Principal der.',
      type_main_top: 'Principal arriba',
      type_main_bottom: 'Principal abajo',
      screenLabel: 'Pantalla {n}',
      primaryTag: 'Principal',
      closedSplit: 'División desactivada',
      noGuidesShort: 'Sin guías',
      summaryZones: '{kind} {count} zonas',
      previewMeta: 'Pantalla {idx} · {w}×{h} · {count} zonas',
      previewMetaNoGuides: 'Pantalla {idx} · {w}×{h} · {count} zonas · guías desactivadas',
      previewMetaClosed: 'Pantalla {idx} · {w}×{h} · división desactivada',
      previewEmptyNoMonitor: 'No se detectaron monitores',
      previewEmptyDisabled: 'La división está desactivada en esta pantalla. Activa «Activar división» a la izquierda.',
      toastAppliedAll: 'Aplicado a todas las pantallas',
      toastMonitorOn: 'División activada',
      toastMonitorOff: 'División desactivada',
      toastGuidesOn: 'Guías mostradas',
      toastGuidesOff: 'Guías ocultadas',
      toastGlobalGuidesOn: 'Guías de división mostradas en pantalla',
      toastGlobalGuidesOff: 'Guías de división ocultadas',
      toastSnapOn: 'Ajuste automático al arrastrar activado',
      toastSnapOff: 'Ajuste automático al arrastrar desactivado',
      toastAutoStartOn: 'Inicio automático activado',
      toastAutoStartOff: 'Inicio automático desactivado',
      toastPermissionRequest: 'Activa Accesibilidad en Ajustes del sistema; la app se actualizará al conceder el permiso.',
      toastPermissionGranted: 'Permiso de Accesibilidad activo',
      noInvoke: 'No se encontró el entorno Tauri. Inicia la aplicación de escritorio.',
    },
  };

  function normalizeLanguage(value) {
    const raw = String(value || '').trim();
    if (LANGUAGES.includes(raw)) return raw;
    const v = raw.toLowerCase().replace('_', '-');
    if (v === 'zh-tw' || v === 'zh-hant' || v === 'zh-hk') return 'zh-TW';
    if (v.startsWith('en')) return 'en';
    if (v.startsWith('ja') || v === 'jp') return 'ja';
    if (v.startsWith('es')) return 'es';
    return 'zh-CN';
  }

  function normalizeTheme(value) {
    return value === 'light' ? 'light' : 'dark';
  }

  function dict() {
    return I18N[state.language] || I18N['zh-CN'];
  }

  function t(key, vars) {
    const template = dict()[key] !== undefined ? dict()[key] : (I18N['zh-CN'][key] || key);
    return String(template).replace(/\{(\w+)\}/g, (_, name) => (
      vars && vars[name] !== undefined ? String(vars[name]) : ''
    ));
  }

  function typeLabel(type) {
    return t('type_' + String(type || '').replace(/-/g, '_'));
  }

  function normalizeGuideColor(value) {
    let v = String(value || '').trim().toLowerCase();
    if (!v.startsWith('#')) v = '#' + v;
    if (/^#[0-9a-f]{3}$/.test(v)) {
      v = '#' + v[1] + v[1] + v[2] + v[2] + v[3] + v[3];
    }
    return /^#[0-9a-f]{6}$/.test(v) ? v : '#3b82f6';
  }

  function hexToRgb(color) {
    const v = normalizeGuideColor(color).slice(1);
    return {
      r: parseInt(v.slice(0, 2), 16),
      g: parseInt(v.slice(2, 4), 16),
      b: parseInt(v.slice(4, 6), 16),
    };
  }

  function applyGuideColorUI() {
    const m = currentMonitor();
    const color = normalizeGuideColor(m && m.guideColor !== undefined ? m.guideColor : state.guideColor);
    state.guideColor = color;
    const rgb = hexToRgb(color);
    document.documentElement.style.setProperty('--guide-rgb', rgb.r + ', ' + rgb.g + ', ' + rgb.b);
    const input = $('guideColor');
    if (input) {
      if (input.value !== color) input.value = color;
      input.disabled = !m;
    }
    const label = $('guideColorValue');
    if (label) label.textContent = color.toUpperCase();
  }

  function normalizeGuideMonitors(list) {
    if (!Array.isArray(list)) return [];
    return list.map((m) => {
      if (!m || m.guideColor === undefined) return m;
      return Object.assign({}, m, { guideColor: normalizeGuideColor(m.guideColor) });
    });
  }

  function updateTabColor(monitorId, color) {
    document.querySelectorAll('#monitorTabs .tab').forEach((btn) => {
      if (btn.dataset.monitor !== monitorId) return;
      const dot = btn.querySelector('.tab-color');
      if (dot) dot.style.background = color;
    });
  }

  const THEME_ICONS = {
    sun: '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4.2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2.5v2.4M12 19.1v2.4M2.5 12h2.4M19.1 12h2.4M5.3 5.3l1.7 1.7M17 17l1.7 1.7M18.7 5.3 17 7M7 17l-1.7 1.7" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
    moon: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20.4 14.2A8.6 8.6 0 0 1 9.8 3.6a8.6 8.6 0 1 0 10.6 10.6Z" fill="currentColor"/></svg>',
  };

  function refreshThemeToggle() {
    const btn = $('themeToggle');
    if (!btn) return;
    const toLight = normalizeTheme(state.theme) === 'dark';
    btn.innerHTML = toLight ? THEME_ICONS.sun : THEME_ICONS.moon;
    const label = t(toLight ? 'switchToLight' : 'switchToDark');
    btn.title = label;
    btn.setAttribute('aria-label', label);
  }

  function applyTranslations() {
    const d = dict();
    document.documentElement.lang = state.language;
    document.title = d.docTitle + (state.version ? ' v' + state.version : '');
    document.querySelectorAll('[data-i18n]').forEach((node) => {
      const key = node.dataset.i18n;
      if (d[key] !== undefined) node.textContent = d[key];
    });
    document.querySelectorAll('[data-i18n-html]').forEach((node) => {
      const key = node.dataset.i18nHtml;
      if (d[key] !== undefined) node.innerHTML = d[key];
    });
    document.querySelectorAll('[data-i18n-title]').forEach((node) => {
      const key = node.dataset.i18nTitle;
      if (d[key] !== undefined) node.title = d[key];
    });
    document.querySelectorAll('[data-i18n-aria-label]').forEach((node) => {
      const key = node.dataset.i18nAriaLabel;
      if (d[key] !== undefined) node.setAttribute('aria-label', d[key]);
    });
    const langSelect = $('languageSelect');
    if (langSelect) langSelect.value = state.language;
    refreshThemeToggle();
  }

  function applyTheme() {
    const theme = normalizeTheme(state.theme);
    document.documentElement.dataset.theme = theme;
    refreshThemeToggle();
  }

  const PLATFORM_ICONS = {
    windows: {
      label: 'Windows',
      svg: '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="3" width="8.2" height="8.2" rx="1.1" fill="#38bdf8"/><rect x="12.8" y="3" width="8.2" height="8.2" rx="1.1" fill="#38bdf8"/><rect x="3" y="12.8" width="8.2" height="8.2" rx="1.1" fill="#38bdf8"/><rect x="12.8" y="12.8" width="8.2" height="8.2" rx="1.1" fill="#38bdf8"/></svg>',
    },
    macos: {
      label: 'macOS',
      svg: '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="#e5edf9" d="M16.37 1.43c0 1.14-.49 2.27-1.18 3.08-.74.9-1.99 1.57-2.99 1.49-.12-1.07.43-2.2 1.11-2.94.75-.84 2.02-1.46 3.06-1.63ZM20.9 17.06c-.55 1.27-.81 1.84-1.52 2.96-.99 1.56-2.39 3.5-4.12 3.51-1.54.02-1.94-1-4.03-.99-2.09.01-2.53 1.01-4.08.99-1.73-.02-3.05-1.77-4.04-3.33-2.77-4.34-3.06-9.43-1.35-12.13 1.21-1.92 3.13-3.05 4.93-3.05 1.83 0 2.99 1 4.51 1 1.47 0 2.36-1 4.48-1 1.6 0 3.3.87 4.51 2.38-3.97 2.17-3.33 7.83.71 9.66Z"/></svg>',
    },
    linux: {
      label: 'Linux',
      svg: '<svg viewBox="0 0 32 32" aria-hidden="true"><path d="M11.5 12.5C8.8 14.2 7 18.2 7.2 21c.1 1 .9 1.5 1.7.9 1.6-1.2 3-3.7 3.8-6.6Z" fill="#111827" stroke="#8ea3c4" stroke-width="1.2" stroke-linejoin="round"/><path d="M20.5 12.5c2.7 1.7 4.5 5.7 4.3 8.5-.1 1-.9 1.5-1.7.9-1.6-1.2-3-3.7-3.8-6.6Z" fill="#111827" stroke="#8ea3c4" stroke-width="1.2" stroke-linejoin="round"/><path d="M16 3.2c-4.6 0-7.4 4-7.4 9.4 0 5.9 2.7 10.4 7.4 10.4s7.4-4.5 7.4-10.4C23.4 7.2 20.6 3.2 16 3.2Z" fill="#111827" stroke="#8ea3c4" stroke-width="1.2"/><path d="M16 9.2c-3 0-5 3.1-5 7.2 0 3.6 1.9 6 5 6s5-2.4 5-6c0-4.1-2-7.2-5-7.2Z" fill="#f8fafc"/><ellipse cx="13.2" cy="8.5" rx="1.3" ry="1.6" fill="#f8fafc"/><ellipse cx="18.8" cy="8.5" rx="1.3" ry="1.6" fill="#f8fafc"/><circle cx="13.5" cy="8.8" r=".7" fill="#0f172a"/><circle cx="18.5" cy="8.8" r=".7" fill="#0f172a"/><path d="M13.5 10.4h5l-2.5 2.2Z" fill="#f59e0b"/><path d="M9 23.5c.4-1.7 1.6-2.6 3.2-2.6h.8l-.6 2.6Z" fill="#f59e0b"/><path d="M23 23.5c-.4-1.7-1.6-2.6-3.2-2.6h-.8l.6 2.6Z" fill="#f59e0b"/></svg>',
    },
  };

  function platformIcon(platform) {
    const raw = String(platform || '').toLowerCase();
    if (raw.includes('win')) return PLATFORM_ICONS.windows;
    if (raw.includes('darwin') || raw.includes('mac')) return PLATFORM_ICONS.macos;
    if (raw.includes('linux')) return PLATFORM_ICONS.linux;
    return null;
  }

  function renderVersion() {
    const version = $('version');
    const icon = $('platformIcon');
    version.textContent = state.version ? 'v' + state.version : '';
    const meta = platformIcon(state.platform);
    if (meta) {
      icon.innerHTML = meta.svg;
      icon.setAttribute('aria-label', meta.label);
      icon.title = meta.label;
    } else {
      icon.innerHTML = '';
      icon.removeAttribute('aria-label');
      icon.removeAttribute('title');
    }
  }

  const state = {
    version: '',
    platform: '',
    language: 'zh-CN',
    theme: 'dark',
    guideColor: '#3b82f6',
    monitors: [],
    snapOnDrag: true,
    autoStart: false,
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
      setLoading(true, t('loadingText'));
      return;
    }
    loadingTimer = setTimeout(() => {
      if (!loadingPending) return;
      setLoading(true, t('loadingText'));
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
    buildGridFillButtons();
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
      const summary = m.enabled === false
        ? t('closedSplit')
        : t('summaryZones', { kind: typeLabel(m.layout.type), count: m.layout.count }) +
          (m.showGuides === false ? ' · ' + t('noGuidesShort') : '');
      btn.title = (m.name ? m.name + ' · ' : '') +
        m.bounds.w + '×' + m.bounds.h + ' · ' + summary;

      const title = el('span', 'tab-title');
      title.appendChild(document.createTextNode(t('screenLabel', { n: i + 1 })));
      if (m.primary) title.appendChild(el('span', 'primary-tag', t('primaryTag')));
      const dot = el('span', 'tab-color');
      dot.style.background = normalizeGuideColor(m.guideColor);
      dot.title = t('guideColor') + ' ' + normalizeGuideColor(m.guideColor).toUpperCase();
      title.appendChild(dot);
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
    if (!wrap.childElementCount) {
      TYPE_KEYS.forEach((type) => {
        const b = el('button', 'seg-btn', typeLabel(type));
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
    wrap.querySelectorAll('.seg-btn').forEach((b) => {
      b.textContent = typeLabel(b.dataset.type);
    });
  }

  // Mirrors layout::best_grid in the core crate so the panel knows whether a
  // grid's rows hold an uneven number of zones.
  function bestGrid(n, aspect) {
    const a = aspect > 0 ? aspect : 16 / 9;
    let bestCost = Infinity;
    let rowsN = 1;
    for (let r = 1; r <= n; r += 1) {
      const c = Math.max(Math.ceil(n / r), 1);
      const waste = r * c - n;
      const cost = Math.abs(Math.log(a * r / c)) + 0.4 * waste;
      if (cost < bestCost - 1e-9) {
        bestCost = cost;
        rowsN = r;
      }
    }
    return rowsN;
  }

  function gridRowsUneven(m) {
    const l = m && m.layout;
    if (!l || l.type !== 'grid') return false;
    const w = (m.rect && m.rect.w) || 0;
    const h = (m.rect && m.rect.h) || 1;
    const rowsN = bestGrid(l.count, w / Math.max(h, 1));
    return rowsN > 1 && l.count % rowsN !== 0;
  }

  function gridFillOf(m) {
    const fill = m && m.layout && m.layout.fill;
    return fill === 'bottom-more' ? 'bottom-more' : 'top-more';
  }

  function buildGridFillButtons() {
    const wrap = $('gridFillButtons');
    if (!wrap) return;
    if (!wrap.childElementCount) {
      GRID_FILLS.forEach((fill) => {
        const b = el('button', 'seg-btn', '');
        b.type = 'button';
        b.dataset.fill = fill;
        b.addEventListener('click', () => {
          const m = currentMonitor();
          if (!m || gridFillOf(m) === fill) return;
          m.layout.fill = fill;
          syncControls();
          scheduleLayout(false);
        });
        wrap.appendChild(b);
      });
    }
    wrap.querySelectorAll('.seg-btn').forEach((b) => {
      b.textContent = t(b.dataset.fill === 'bottom-more' ? 'gridFillBottomMore' : 'gridFillTopMore');
    });
  }

  function syncControls() {
    const m = currentMonitor();
    const typeBtns = $('typeButtons').querySelectorAll('.seg-btn');
    const fillBtns = $('gridFillButtons').querySelectorAll('.seg-btn');
    const gridFillControl = $('gridFillControl');
    if (gridFillControl) {
      gridFillControl.classList.toggle('hidden', !m || !gridRowsUneven(m));
      gridFillControl.title = t('gridFillTitle');
    }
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
      fillBtns.forEach((b) => (b.disabled = true));
      applyGuideColorUI();
      return;
    }
    const enabled = m.enabled !== false;
    $('monitorEnabled').checked = enabled;
    $('monitorEnabled').disabled = false;
    $('monitorGuides').checked = m.showGuides !== false;
    $('monitorGuides').disabled = !enabled;
    $('monitorGuides').closest('.switch').classList.toggle('disabled', !enabled);
    $('controls').classList.toggle('disabled', !enabled);
    typeBtns.forEach((b) => (b.disabled = !enabled));
    fillBtns.forEach((b) => (b.disabled = !enabled));
    $('countRange').disabled = !enabled;
    $('ratioRange').disabled = !enabled;
    $('applyAllBtn').disabled = !enabled;
    const l = m.layout;
    typeBtns.forEach((b) => b.classList.toggle('active', b.dataset.type === l.type));
    const fill = gridFillOf(m);
    fillBtns.forEach((b) => b.classList.toggle('active', b.dataset.fill === fill));
    if (gridFillControl) gridFillControl.classList.toggle('hidden', !enabled || !gridRowsUneven(m));
    $('countRange').value = String(l.count);
    $('countValue').textContent = String(l.count);
    const pct = Math.round((l.ratio || 0.6) * 100);
    $('ratioRange').value = String(pct);
    $('ratioValue').textContent = pct + '%';
    $('ratioControl').classList.toggle('hidden', !NEEDS_RATIO.has(l.type));
    applyGuideColorUI();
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
      empty.textContent = state.notice || t('previewEmptyNoMonitor');
      empty.classList.remove('hidden');
      return;
    }
    empty.classList.add('hidden');
    preview.style.aspectRatio = m.rect.w + ' / ' + m.rect.h;
    const idx = state.monitors.findIndex((x) => x.id === m.id) + 1;
    if (m.enabled === false) {
      $('previewMeta').textContent = t('previewMetaClosed', { idx, w: m.rect.w, h: m.rect.h });
      empty.textContent = t('previewEmptyDisabled');
      empty.classList.remove('hidden');
      return;
    }
    $('previewMeta').textContent = t(
      m.showGuides === false ? 'previewMetaNoGuides' : 'previewMeta',
      { idx, w: m.rect.w, h: m.rect.h, count: m.zones.length }
    );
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
      layout: {
        type: m.layout.type,
        count: m.layout.count,
        ratio: m.layout.ratio,
        fill: gridFillOf(m),
      },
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
        layout: {
          type: m.layout.type,
          count: m.layout.count,
          ratio: m.layout.ratio,
          fill: gridFillOf(m),
        },
      });
      if (res.monitors) state.monitors = normalizeGuideMonitors(res.monitors);
      if (res.defaultLayout) state.defaultLayout = res.defaultLayout;
      if (!state.monitors.some((x) => x.id === state.selectedMonitor)) {
        const pm = primaryMonitor();
        state.selectedMonitor = pm ? pm.id : null;
      }
      renderTabs();
      syncControls();
      renderPreview();
      toast(t('toastAppliedAll'), 'ok');
    } catch (e) {
      toast(errText(e), 'error');
    } finally {
      btn.disabled = false;
    }
  }

  function applyMonitors(list) {
    if (!Array.isArray(list)) return;
    state.monitors = normalizeGuideMonitors(list);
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
      state.monitors = normalizeGuideMonitors(st.monitors);
      state.snapOnDrag = !!st.snapOnDrag;
      state.defaultLayout = st.defaultLayout || null;
      state.permission = st.permission || 'ok';
      state.notice = st.notice || '';
      state.canDragSnap = st.canDragSnap !== false;
      state.showGuides = st.showGuides !== false;
      state.language = normalizeLanguage(st.language);
      state.theme = normalizeTheme(st.theme);
      if (!state.monitors.some((m) => m.id === state.selectedMonitor)) {
        // 默认展示主屏幕。
        const pm = primaryMonitor();
        state.selectedMonitor = pm ? pm.id : null;
      }
      $('snapToggle').checked = state.snapOnDrag;
      $('guidesToggle').checked = state.showGuides;
      $('snapToggle').disabled = !state.canDragSnap;
      try {
        state.autoStart = !!(await invoke('get_auto_start'));
      } catch (_) {
        state.autoStart = false;
      }
      $('autoStartToggle').checked = state.autoStart;
      renderVersion();
      applyTheme();
      applyTranslations();
      applyGuideColorUI();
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

  $('languageSelect').addEventListener('change', async (ev) => {
    const prev = state.language;
    const next = normalizeLanguage(ev.target.value);
    if (next === prev) return;
    try {
      await invoke('set_language', { language: next });
      state.language = next;
      applyTranslations();
      renderAll();
    } catch (e) {
      ev.target.value = prev;
      toast(errText(e), 'error');
    }
  });

  $('themeToggle').addEventListener('click', async () => {
    const next = state.theme === 'dark' ? 'light' : 'dark';
    try {
      await invoke('set_theme', { theme: next });
      state.theme = next;
      applyTheme();
    } catch (e) {
      toast(errText(e), 'error');
    }
  });

  const guideColorTimers = new Map();
  const guideColorPending = new Map();
  async function flushGuideColor(monitorId) {
    const timer = guideColorTimers.get(monitorId);
    if (timer) clearTimeout(timer);
    guideColorTimers.delete(monitorId);
    const color = guideColorPending.get(monitorId);
    guideColorPending.delete(monitorId);
    if (!color) return;
    try {
      const list = await invoke('set_monitor_guide_color', { monitorId, color });
      if (Array.isArray(list)) {
        const cur = state.monitors.find((x) => x.id === monitorId);
        const updated = list.find((x) => x.id === monitorId);
        if (cur && updated) cur.guideColor = normalizeGuideColor(updated.guideColor);
      }
    } catch (e) {
      toast(errText(e), 'error');
      void reloadState();
    }
  }
  function onGuideColorInput(ev, immediate) {
    const m = currentMonitor();
    if (!m) return;
    const color = normalizeGuideColor(ev.target.value);
    m.guideColor = color;
    state.guideColor = color;
    applyGuideColorUI();
    updateTabColor(m.id, color);
    const monitorId = m.id;
    guideColorPending.set(monitorId, color);
    const timer = guideColorTimers.get(monitorId);
    if (timer) clearTimeout(timer);
    if (immediate) {
      void flushGuideColor(monitorId);
    } else {
      guideColorTimers.set(monitorId, setTimeout(() => { void flushGuideColor(monitorId); }, 220));
    }
  }
  $('guideColor').addEventListener('input', (ev) => onGuideColorInput(ev, false));
  $('guideColor').addEventListener('change', (ev) => onGuideColorInput(ev, true));

  if (tauri && tauri.event && tauri.event.listen) {
    void tauri.event.listen('settings:changed', (ev) => {
      const payload = (ev && ev.payload) || {};
      let languageChanged = false;
      if (payload.language) {
        const next = normalizeLanguage(payload.language);
        if (next !== state.language) {
          state.language = next;
          languageChanged = true;
        }
      }
      if (payload.theme) {
        const next = normalizeTheme(payload.theme);
        if (next !== state.theme) {
          state.theme = next;
          applyTheme();
        }
      }
      if (languageChanged) {
        applyTranslations();
        if (state.loaded) renderAll();
      }
    });
  }

  $('countRange').addEventListener('input', (ev) => {
    const m = currentMonitor();
    if (!m) return;
    const v = Math.max(2, Math.min(16, parseInt(ev.target.value, 10) || 4));
    m.layout.count = v;
    $('countValue').textContent = String(v);
    syncControls();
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
      toast(t(enabled ? 'toastMonitorOn' : 'toastMonitorOff'), 'ok');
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
      toast(t(enabled ? 'toastGuidesOn' : 'toastGuidesOff'), 'ok');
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
      toast(t(enabled ? 'toastGlobalGuidesOn' : 'toastGlobalGuidesOff'), 'ok');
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
      toast(t(enabled ? 'toastSnapOn' : 'toastSnapOff'), 'ok');
    } catch (e) {
      ev.target.checked = !enabled;
      toast(errText(e), 'error');
    }
  });

  $('autoStartToggle').addEventListener('change', async (ev) => {
    const enabled = !!ev.target.checked;
    try {
      const actual = await invoke('set_auto_start', { enabled });
      state.autoStart = typeof actual === 'boolean' ? actual : enabled;
      ev.target.checked = state.autoStart;
      toast(t(state.autoStart ? 'toastAutoStartOn' : 'toastAutoStartOff'), 'ok');
    } catch (e) {
      ev.target.checked = !enabled;
      toast(errText(e), 'error');
    }
  });

  let permPollTimer = null;
  $('grantBtn').addEventListener('click', async () => {
    try {
      await invoke('request_permission');
      toast(t('toastPermissionRequest'));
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
            toast(t('toastPermissionGranted'), 'ok');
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

  applyTheme();
  applyTranslations();
  applyGuideColorUI();

  if (!invoke) {
    setLoading(false);
    $('notice').textContent = t('noInvoke');
    $('notice').classList.remove('hidden');
  } else {
    void reloadState(true);
  }
})();
