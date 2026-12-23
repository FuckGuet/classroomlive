'use strict';

import { $, api, esc, todayStr, shiftDate, matchCourse, courseState } from '../api.js';
import { state } from '../state.js';
import { skeletonCards, emptyState, courseCard, bindSearchInput } from '../ui.js';
import { openPlayer, submitTask } from '../player.js';

export function quickTask(course, kind) {
  submitTask(kind, {
    course_id: course.course_id,
    sub_id: course.sub_id,
    title: course.title,
  });
}

// ============================================================
// 今日课程
// ============================================================
export function initCoursesView() {
  $('datePick').value = todayStr();
  $('datePick').onchange = () => loadCourses($('datePick').value);
  $('btnRefresh').onclick = () => loadCourses($('datePick').value);
  $('btnCoursePrev').onclick = () => {
    const d = shiftDate($('datePick').value, -1);
    $('datePick').value = d;
    loadCourses(d);
  };
  $('btnCourseToday').onclick = () => {
    const d = todayStr();
    $('datePick').value = d;
    loadCourses(d);
  };
  $('btnCourseNext').onclick = () => {
    const d = shiftDate($('datePick').value, 1);
    $('datePick').value = d;
    loadCourses(d);
  };
  bindSearchInput($('searchCourses'), $('clearSearchCourses'), () => renderCourses());
}

export async function loadCourses(date) {
  const dt = date || $('datePick').value || todayStr();
  state.courses.date = dt;
  state.courses.loading = true;
  $('courseHint').textContent = '加载中…';
  $('courseList').innerHTML = skeletonCards(6);
  try {
    const r = await api('/api/courses?date=' + encodeURIComponent(dt));
    state.courses.list = r.courses || [];
    state.courses.quantums = r.quantums || [];
    state.courses.loaded = true;
    state.courses.quantumFilter = 'all';
    renderCourseStats();
    renderQuantumChips();
    renderCourses();
  } catch (e) {
    $('courseHint').textContent = '加载失败';
    $('courseList').innerHTML = emptyState('alert', '加载今日课程失败', e.message, `<button class="btn primary sm" id="retryCourses">重试</button>`);
    const rb = $('retryCourses');
    if (rb) rb.onclick = () => loadCourses(dt);
  } finally {
    state.courses.loading = false;
  }
}

function renderCourseStats() {
  const list = state.courses.list;
  const counts = { all: list.length, live: 0, ready: 0, generating: 0, upcoming: 0 };
  for (const c of list) {
    const st = courseState(c);
    if (counts[st] !== undefined) counts[st]++;
  }
  const defs = [
    ['all', '全部', ''],
    ['live', '直播中', 'live'],
    ['ready', '可回放', 'replay'],
    ['generating', '生成中', 'gen'],
    ['upcoming', '未开始', 'upcoming'],
  ];
  const box = $('courseStats');
  box.innerHTML = defs.map(([k, label, cls]) => `
    <button type="button" class="stat-pill ${cls}${state.courses.stateFilter === k ? ' active' : ''}" data-filter="${k}">
      <span>${label}</span><strong class="num">${counts[k]}</strong>
    </button>
  `).join('');
  box.querySelectorAll('[data-filter]').forEach((b) => {
    b.onclick = () => {
      state.courses.stateFilter = b.dataset.filter;
      renderCourseStats();
      renderCourses();
    };
  });
}

function renderQuantumChips() {
  const qs = state.courses.quantums;
  const box = $('quantumChips');
  if (!qs.length) {
    box.innerHTML = '';
    box.classList.add('hidden');
    return;
  }
  box.classList.remove('hidden');
  box.innerHTML = `<button type="button" class="chip${state.courses.quantumFilter === 'all' ? ' active' : ''}" data-q="all">全部时段</button>` +
    qs.map((q) => `
      <button type="button" class="chip${state.courses.quantumFilter === q.name ? ' active' : ''}" data-q="${esc(q.name)}">
        <span>${esc(q.name)}</span>
        ${q.time ? `<em class="num">${esc(q.time)}</em>` : ''}
      </button>
    `).join('');
  box.querySelectorAll('[data-q]').forEach((b) => {
    b.onclick = () => {
      state.courses.quantumFilter = b.dataset.q;
      renderQuantumChips();
      renderCourses();
    };
  });
}

export function renderCourses() {
  const q = ($('searchCourses').value || '').trim();
  const sf = state.courses.stateFilter;
  const qf = state.courses.quantumFilter;
  const list = state.courses.list.filter((c) => {
    if (sf !== 'all' && courseState(c) !== sf) return false;
    if (qf !== 'all' && c.quantum !== qf) return false;
    return matchCourse(c, q);
  });

  $('courseHint').textContent = `显示 ${list.length} / ${state.courses.list.length} 门 · ${state.courses.quantums.length} 个时段`;
  const box = $('courseList');
  box.innerHTML = '';
  if (!list.length) {
    box.innerHTML = emptyState('search', '无匹配课程', q || sf !== 'all' || qf !== 'all' ? '尝试清空筛选或更换搜索关键词。' : '当前日期暂无课程数据。');
    return;
  }
  for (const c of list) {
    box.appendChild(courseCard(c, {
      onPlay: (item) => openPlayer(item, courseState(item) === 'live' ? 'live' : 'replay'),
      onRec: (item) => quickTask(item, 'record'),
      onDl: (item) => quickTask(item, 'download'),
    }));
  }
}

// ============================================================
// 历史回放
// ============================================================
export function initReplaysView() {
  $('replayDate').value = todayStr();
  $('replayDate').onchange = () => loadReplays($('replayDate').value || todayStr());
  $('btnReplay').onclick = () => loadReplays($('replayDate').value || todayStr());
  $('btnReplayPrev').onclick = () => {
    const d = shiftDate($('replayDate').value, -1);
    $('replayDate').value = d;
    loadReplays(d);
  };
  $('btnReplayToday').onclick = () => {
    const d = todayStr();
    $('replayDate').value = d;
    loadReplays(d);
  };
  $('btnReplayNext').onclick = () => {
    const d = shiftDate($('replayDate').value, 1);
    $('replayDate').value = d;
    loadReplays(d);
  };
  bindSearchInput($('searchReplays'), $('clearSearchReplays'), () => renderReplays());
}

export async function loadReplays(date) {
  const dt = date || $('replayDate').value || todayStr();
  state.replays.date = dt;
  state.replays.loading = true;
  $('replayHint').textContent = '加载中…';
  $('replayList').innerHTML = skeletonCards(6);
  try {
    const r = await api('/api/courses?date=' + encodeURIComponent(dt));
    const all = r.courses || [];
    state.replays.totalAll = all.length;
    state.replays.list = all.filter((c) => ['generating', 'ready', 'ended'].includes(courseState(c)));
    state.replays.loaded = true;
    renderReplayStats();
    renderReplays();
  } catch (e) {
    $('replayHint').textContent = '加载失败';
    $('replayList').innerHTML = emptyState('alert', '加载历史回放失败', e.message);
  } finally {
    state.replays.loading = false;
  }
}

function renderReplayStats() {
  const list = state.replays.list;
  const counts = { all: list.length, ready: 0, generating: 0, ended: 0 };
  for (const c of list) {
    const st = courseState(c);
    if (counts[st] !== undefined) counts[st]++;
  }
  const defs = [
    ['all', '全部', ''],
    ['ready', '可回放', 'replay'],
    ['generating', '回放生成中', 'gen'],
    ['ended', '已结束', 'idle'],
  ];
  const box = $('replayStats');
  box.innerHTML = defs.map(([k, label, cls]) => `
    <button type="button" class="stat-pill ${cls}${state.replays.stateFilter === k ? ' active' : ''}" data-filter="${k}">
      <span>${label}</span><strong class="num">${counts[k]}</strong>
    </button>
  `).join('');
  box.querySelectorAll('[data-filter]').forEach((b) => {
    b.onclick = () => {
      state.replays.stateFilter = b.dataset.filter;
      renderReplayStats();
      renderReplays();
    };
  });
}

export function renderReplays() {
  const q = ($('searchReplays').value || '').trim();
  const sf = state.replays.stateFilter;
  const list = state.replays.list.filter((c) => {
    if (sf !== 'all' && courseState(c) !== sf) return false;
    return matchCourse(c, q);
  });
  $('replayHint').textContent = `${state.replays.date || $('replayDate').value} · 当天共 ${state.replays.totalAll} 门 · 当前筛选 ${list.length} 门`;
  const box = $('replayList');
  box.innerHTML = '';
  if (!list.length) {
    box.innerHTML = emptyState('replay', '没有匹配的回放条目', '请尝试切换日期或筛选条件。');
    return;
  }
  for (const c of list) {
    box.appendChild(courseCard(c, {
      onPlay: (item) => openPlayer(item, 'replay'),
      onRec: (item) => quickTask(item, 'record'),
      onDl: (item) => quickTask(item, 'download'),
    }));
  }
}
