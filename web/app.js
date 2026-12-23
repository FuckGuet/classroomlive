'use strict';

import { $, api, todayStr } from './js/api.js';
import { hydrateIcons, icon } from './js/icons.js';
import { state } from './js/state.js';
import { initTheme, toggleTheme, toast } from './js/ui.js';
import {
  initPlayer, openPlayer, closePlayer, closeLightbox,
  isPlayerOpen, isLightboxOpen, stepLightbox,
} from './js/player.js';
import { initLoginView, stopBrowserPolling } from './js/views/login.js';
import { initCoursesView, loadCourses, initReplaysView, loadReplays } from './js/views/courses.js';
import { initMyCoursesView, setMyMode } from './js/views/mycourses.js';
import { initRoomsView, loadRooms } from './js/views/rooms.js';
import {
  initTasksView, loadTasks, startTaskPolling, stopTaskPolling,
  startTaskBadgePolling, stopTaskBadgePolling,
} from './js/views/tasks.js';
import { initSettingsView, loadSettings } from './js/views/settings.js';

const VIEW_TITLES = {
  courses: '今日课程',
  mycourses: '我的课程',
  replays: '历史回放',
  rooms: '教室点播',
  tasks: '任务中心',
  settings: '设置与诊断',
};

const VIEW_SEARCH_INPUT = {
  courses: 'searchCourses',
  mycourses: 'searchMy',
  replays: 'searchReplays',
  rooms: 'searchRooms',
};

function setMobileSidebar(open) {
  document.body.classList.toggle('drawer-open', !!open);
}

function setSidebarCollapsed(collapsed) {
  state.sidebarCollapsed = !!collapsed;
  document.body.classList.toggle('sidebar-collapsed', state.sidebarCollapsed);
  const btn = $('btnCollapseSidebar');
  if (btn) {
    btn.innerHTML = icon(state.sidebarCollapsed ? 'sidebarExpand' : 'sidebarCollapse', 'sm');
    btn.title = state.sidebarCollapsed ? '展开侧栏' : '收起侧栏';
  }
  try {
    localStorage.setItem('guet_sidebar_collapsed', state.sidebarCollapsed ? '1' : '0');
  } catch { /* ignore */ }
}

function showView(name) {
  if (!VIEW_TITLES[name]) name = 'courses';
  state.activeView = name;
  setMobileSidebar(false);

  document.querySelectorAll('.app-view').forEach((v) => v.classList.add('hidden'));
  const el = $('view-' + name);
  if (el) el.classList.remove('hidden');

  document.querySelectorAll('#nav button[data-view]').forEach((b) => {
    b.classList.toggle('active', b.dataset.view === name);
  });
  const mTitle = $('mobileTitle');
  if (mTitle) mTitle.textContent = VIEW_TITLES[name] || '桂电智慧课堂';

  if (name === 'tasks') {
    startTaskPolling();
  } else {
    stopTaskPolling();
  }

  if (name === 'courses' && !state.courses.loaded) {
    loadCourses($('datePick').value || todayStr());
  }
  if (name === 'mycourses') {
    setMyMode(state.my.mode, true);
  }
  if (name === 'replays' && !state.replays.loaded) {
    loadReplays($('replayDate').value || todayStr());
  }
  if (name === 'rooms' && !state.rooms.loaded) {
    loadRooms(1, false, $('searchRooms').value.trim());
  }
  if (name === 'settings') {
    loadSettings();
  }
}

function showLoginScreen() {
  stopTaskPolling();
  stopTaskBadgePolling();
  closePlayer();
  setMobileSidebar(false);
  document.body.classList.remove('authed');
  $('appShell').classList.add('hidden');
  $('view-login').classList.remove('hidden');
  $('password').value = '';
}

function showAppShell() {
  stopBrowserPolling();
  document.body.classList.add('authed');
  $('view-login').classList.add('hidden');
  $('appShell').classList.remove('hidden');
}

async function fetchDiagQuietly() {
  try {
    const d = await api('/api/diag');
    if (d.data_dir) state.dataDir = d.data_dir;
  } catch { /* ignore */ }
}

async function refreshSession(initialParams = null) {
  try {
    state.session = await api('/api/session');
    const on = !!state.session.logged_in;
    const userLabel = state.session.username || '已认证';
    $('sideStatus').textContent = on ? userLabel : '未登录';
    $('sideStatus').classList.toggle('on', on);
    $('sideStatusDot').classList.toggle('on', on);
    $('sideUserAvatar').textContent = on ? (userLabel.slice(-2) || '已') : '—';

    if (on) {
      showAppShell();
      fetchDiagQuietly();
      startTaskBadgePolling();

      const targetView = initialParams && initialParams.get('view') ? initialParams.get('view') : 'courses';
      if (initialParams && initialParams.get('mymode')) {
        state.my.mode = initialParams.get('mymode') === 'list' ? 'list' : 'week';
      }
      showView(targetView);
      if (targetView !== 'courses') {
        // 预热今日课程不影响首屏视图
      }
      if (initialParams) applyDeepLinks(initialParams);
    } else {
      showLoginScreen();
    }
  } catch {
    $('sideStatus').textContent = '服务离线';
    showLoginScreen();
  }
}

function applyDeepLinks(sp) {
  const cid = sp.get('cid');
  const sid = sp.get('sid');
  if (cid && sid) {
    setTimeout(() => {
      openPlayer({
        course_id: cid,
        sub_id: sid,
        title: sp.get('title') || '课程',
        teacher: '',
      }, 'replay');
    }, 350);
  }
  if (sp.get('asr')) {
    setTimeout(() => { try { $('btnAsrPreview').click(); } catch { /* ignore */ } }, 1800);
  }
  if (sp.get('ppt')) {
    setTimeout(() => { try { $('btnPpt').click(); } catch { /* ignore */ } }, 1800);
  }
}

async function doLogout() {
  try {
    await api('/api/logout', { method: 'POST' });
  } catch { /* ignore */ }
  toast('已退出登录', 'info');
  await refreshSession();
}

function initShell() {
  // 侧栏折叠偏好
  try {
    if (localStorage.getItem('guet_sidebar_collapsed') === '1') {
      setSidebarCollapsed(true);
    } else {
      setSidebarCollapsed(false);
    }
  } catch {
    setSidebarCollapsed(false);
  }

  $('btnCollapseSidebar').onclick = () => setSidebarCollapsed(!state.sidebarCollapsed);
  $('btnMobileMenu').onclick = () => setMobileSidebar(true);
  $('sidebarOverlay').onclick = () => setMobileSidebar(false);

  // 导航按钮
  document.querySelectorAll('#nav button[data-view]').forEach((btn) => {
    btn.onclick = () => showView(btn.dataset.view);
  });

  // 主题切换（侧栏 + 登录页）
  document.querySelectorAll('[data-theme-toggle]').forEach((btn) => {
    btn.onclick = toggleTheme;
  });

  // 登录 / 切换账号 / 退出
  $('btnShowLogin').onclick = () => {
    stopTaskPolling();
    setMobileSidebar(false);
    $('appShell').classList.add('hidden');
    $('view-login').classList.remove('hidden');
    $('btnBackToApp').classList.toggle('hidden', !state.session.logged_in);
  };
  $('btnBackToApp').onclick = () => {
    showAppShell();
    showView(state.activeView || 'courses');
  };
  $('btnLogout').onclick = doLogout;

  // 全局快捷键：/ 聚焦搜索；Esc 关闭弹层；Lightbox 左右翻页
  document.addEventListener('keydown', (e) => {
    if (isLightboxOpen()) {
      if (e.key === 'Escape') { closeLightbox(); return; }
      if (e.key === 'ArrowLeft') { stepLightbox(-1); return; }
      if (e.key === 'ArrowRight') { stepLightbox(1); return; }
    }
    if (e.key === 'Escape') {
      if (isPlayerOpen()) { closePlayer(); return; }
      if (document.body.classList.contains('drawer-open')) { setMobileSidebar(false); return; }
    }
    const tag = (e.target && e.target.tagName) || '';
    if (e.key === '/' && !['INPUT', 'TEXTAREA', 'SELECT'].includes(tag) && !isPlayerOpen()) {
      const searchId = VIEW_SEARCH_INPUT[state.activeView];
      const inp = searchId ? $(searchId) : null;
      if (inp && state.session.logged_in) {
        e.preventDefault();
        inp.focus();
      }
    }
  });
}

// ---------- 启动 ----------
hydrateIcons(document);
initTheme();
initShell();
initPlayer({
  onTaskCreated: () => {
    showView('tasks');
    loadTasks(false);
  },
});
initLoginView(() => refreshSession());
initCoursesView();
initMyCoursesView();
initReplaysView();
initRoomsView();
initTasksView();
initSettingsView();

// 读取 URL 深链参数
const _sp = new URLSearchParams(location.search);
const _d = _sp.get('date');
if (_d) {
  $('datePick').value = _d;
  $('myDatePick').value = _d;
  $('replayDate').value = _d;
}
if (_sp.get('q')) {
  $('searchCourses').value = _sp.get('q');
  const clr = $('clearSearchCourses');
  if (clr) clr.classList.remove('hidden');
}

refreshSession(_sp);
