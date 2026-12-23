'use strict';

import {
  $, api, esc, todayStr, ymd, mondayOf, addDays, shiftDate,
  matchCourse, courseState,
} from '../api.js';
import { icon } from '../icons.js';
import { state } from '../state.js';
import { skeletonCards, emptyState, courseCard, bindSearchInput } from '../ui.js';
import { openPlayer } from '../player.js';
import { quickTask } from './courses.js';

export function initMyCoursesView() {
  $('myDatePick').value = todayStr();
  $('myDatePick').onchange = () => loadMyView();
  $('btnMyRefresh').onclick = () => loadMyView();
  $('btnMyPrev').onclick = () => {
    const step = state.my.mode === 'week' ? -7 : -1;
    const d = shiftDate($('myDatePick').value, step);
    $('myDatePick').value = d;
    loadMyView(d);
  };
  $('btnMyToday').onclick = () => {
    const d = todayStr();
    $('myDatePick').value = d;
    loadMyView(d);
  };
  $('btnMyNext').onclick = () => {
    const step = state.my.mode === 'week' ? 7 : 1;
    const d = shiftDate($('myDatePick').value, step);
    $('myDatePick').value = d;
    loadMyView(d);
  };
  $('btnMyWeek').onclick = () => setMyMode('week');
  $('btnMyList').onclick = () => setMyMode('list');
  bindSearchInput($('searchMy'), $('clearSearchMy'), () => {
    if (state.my.mode === 'week') renderTimetable();
    else renderMyCourses();
  });
}

export function setMyMode(mode, shouldLoad = true) {
  state.my.mode = mode === 'list' ? 'list' : 'week';
  $('btnMyWeek').classList.toggle('active', state.my.mode === 'week');
  $('btnMyList').classList.toggle('active', state.my.mode === 'list');
  $('btnMyToday').textContent = state.my.mode === 'week' ? '本周' : '今天';
  $('myTimetable').classList.toggle('hidden', state.my.mode !== 'week');
  $('myList').classList.toggle('hidden', state.my.mode !== 'list');
  if (shouldLoad) loadMyView();
}

export function loadMyView(date) {
  const dt = date || $('myDatePick').value || todayStr();
  if (state.my.mode === 'week') loadMyWeek(dt);
  else loadMyCourses(dt);
}

async function loadMyCourses(date) {
  $('myHint').textContent = '加载中…';
  $('myList').innerHTML = skeletonCards(4);
  try {
    const r = await api('/api/my-courses?date=' + encodeURIComponent(date));
    state.my.list = r.courses || [];
    renderMyCourses();
  } catch (e) {
    $('myHint').textContent = '加载失败';
    $('myList').innerHTML = emptyState('alert', '加载我的课程失败', e.message);
  }
}

function renderMyCourses() {
  const q = ($('searchMy').value || '').trim();
  const list = state.my.list.filter((c) => matchCourse(c, q));
  const dt = $('myDatePick').value || todayStr();
  $('myHint').textContent = `${dt} · 共 ${list.length} 门`;
  const box = $('myList');
  box.innerHTML = '';
  if (!list.length) {
    box.innerHTML = emptyState('calendar', '当天没有课程', '点击「前一天 / 后一天」或切换至周课表浏览。');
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

async function loadMyWeek(dateStr) {
  const monday = mondayOf(dateStr);
  const map = {};
  $('myHint').textContent = '加载周课表…';
  $('myTimetable').innerHTML = `<div class="tt-loading">${icon('clock')} <span>正在并行加载本周 7 天课程…</span></div>`;
  try {
    const dates = Array.from({ length: 7 }, (_, i) => ymd(addDays(monday, i)));
    const arr = await Promise.all(
      dates.map((dt) =>
        api('/api/my-courses?date=' + encodeURIComponent(dt))
          .then((r) => ({ date: dt, courses: r.courses || [] }))
          .catch(() => ({ date: dt, courses: [] }))
      )
    );
    for (const x of arr) if (x.courses.length) map[x.date] = x.courses;
    state.my.weekMap = map;
    state.my.monday = monday;
    renderTimetable();
  } catch (e) {
    $('myHint').textContent = '加载失败';
    $('myTimetable').innerHTML = emptyState('alert', '周课表加载失败', e.message);
  }
}

/** 计算单日内课程块的重叠分栏布局（lane / laneCount） */
function layoutOverlaps(events) {
  const sorted = [...events].sort((a, b) => a.sm - b.sm || b.em - a.em);
  const clusters = [];
  let current = [];
  let clusterEnd = -1;

  for (const ev of sorted) {
    if (!current.length || ev.sm < clusterEnd) {
      current.push(ev);
      clusterEnd = Math.max(clusterEnd, ev.em);
    } else {
      clusters.push(current);
      current = [ev];
      clusterEnd = ev.em;
    }
  }
  if (current.length) clusters.push(current);

  for (const cl of clusters) {
    const laneEnds = [];
    for (const ev of cl) {
      let lane = laneEnds.findIndex((end) => end <= ev.sm);
      if (lane === -1) {
        lane = laneEnds.length;
        laneEnds.push(ev.em);
      } else {
        laneEnds[lane] = ev.em;
      }
      ev.lane = lane;
    }
    const total = Math.max(1, laneEnds.length);
    for (const ev of cl) ev.laneCount = total;
  }
  return sorted;
}

function renderTimetable() {
  const box = $('myTimetable');
  if (!state.my.weekMap || !state.my.monday) {
    box.innerHTML = emptyState('timetable', '请选择日期加载课表');
    return;
  }
  const q = ($('searchMy').value || '').trim();
  const monday = state.my.monday;
  const today = todayStr();
  const now = new Date();
  const nowMinutes = now.getHours() * 60 + now.getMinutes();
  const START = 8;
  const END = 22;
  const PX_PER_MIN = 1; // 60px / 小时，08:00-22:00 共 840px
  const GRID_H = (END - START) * 60 * PX_PER_MIN;
  const wk = ['周一', '周二', '周三', '周四', '周五', '周六', '周日'];

  const parts = [];
  parts.push('<div class="tt-grid-wrap">');
  parts.push('<div class="tt-head"><div class="tt-head-axis">时间</div>');
  for (let i = 0; i < 7; i++) {
    const d = addDays(monday, i);
    const ds = ymd(d);
    parts.push(`<div class="wk${ds === today ? ' today' : ''}"><strong>${wk[i]}</strong><span class="num">${ds.slice(5)}</span></div>`);
  }
  parts.push('</div>');

  parts.push(`<div class="tt-body"><div class="tt-axis" style="height:${GRID_H + 24}px">`);
  for (let h = START; h <= END; h++) {
    parts.push(`<div class="tt-hour num" style="top:${(h - START) * 60 * PX_PER_MIN}px">${String(h).padStart(2, '0')}:00</div>`);
  }
  parts.push('</div>');

  let total = 0;
  for (let i = 0; i < 7; i++) {
    const date = ymd(addDays(monday, i));
    const isToday = date === today;
    const rawList = (state.my.weekMap[date] || []).filter((c) => matchCourse(c, q));
    const events = [];
    for (const c of rawList) {
      const b = Number(c.raw && c.raw.course_begin) * 1000;
      const e = Number(c.raw && c.raw.course_over) * 1000;
      if (!b || !e) continue;
      const sd = new Date(b);
      const ed = new Date(e);
      if (Number.isNaN(sd.getTime()) || Number.isNaN(ed.getTime())) continue;
      const sm = sd.getHours() * 60 + sd.getMinutes();
      const em = ed.getHours() * 60 + ed.getMinutes();
      if (em <= START * 60 || sm >= END * 60) continue;
      events.push({ c, sd, ed, sm, em });
    }
    const laidOut = layoutOverlaps(events);

    parts.push(`<div class="tt-col${isToday ? ' today-col' : ''}" style="height:${GRID_H + 24}px">`);
    for (let h = START; h <= END; h++) {
      parts.push(`<div class="tt-gridline" style="top:${(h - START) * 60 * PX_PER_MIN}px"></div>`);
    }
    if (isToday && nowMinutes >= START * 60 && nowMinutes <= END * 60) {
      const topNow = (nowMinutes - START * 60) * PX_PER_MIN;
      parts.push(`<div class="tt-now-line" style="top:${topNow}px" title="当前时间"><i></i></div>`);
    }
    for (const ev of laidOut) {
      const { c, sd, ed, sm, em, lane, laneCount } = ev;
      const top = Math.max(0, (sm - START * 60) * PX_PER_MIN);
      const hgt = Math.max(30, (Math.min(END * 60, em) - Math.max(START * 60, sm)) * PX_PER_MIN);
      const widthPct = 100 / laneCount;
      const leftPct = lane * widthPct;
      const st = courseState(c);
      const p = (n) => String(n).padStart(2, '0');
      const tstr = `${p(sd.getHours())}:${p(sd.getMinutes())}-${p(ed.getHours())}:${p(ed.getMinutes())}`;
      const styleStr = `top:${top}px;height:${hgt}px;left:calc(${leftPct}% + 3px);width:calc(${widthPct}% - 6px)`;
      parts.push(`
        <button type="button" class="tt-block state-${st}" style="${styleStr}"
          data-cid="${esc(c.course_id)}" data-sid="${esc(c.sub_id)}"
          title="${esc((c.title || '') + ' · ' + (c.teacher || '') + ' · ' + (c.room || '') + ' · ' + tstr)}">
          <div class="bt">${esc(c.title || '未命名')}</div>
          <div class="bs">${esc([c.teacher, c.room].filter(Boolean).join(' · '))}</div>
          <div class="bs num">${tstr}</div>
        </button>
      `);
      total++;
    }
    parts.push('</div>');
  }
  parts.push('</div></div>');
  box.innerHTML = parts.join('');
  $('myHint').textContent = `${ymd(monday)} ~ ${ymd(addDays(monday, 6))} · ${total} 节课`;

  box.querySelectorAll('.tt-block').forEach((el) => {
    el.onclick = () => {
      const cid = el.getAttribute('data-cid');
      const sid = el.getAttribute('data-sid');
      let found = null;
      for (const d in state.my.weekMap) {
        found = (state.my.weekMap[d] || []).find((x) => x.course_id === cid && x.sub_id === sid);
        if (found) break;
      }
      if (found) openPlayer(found, courseState(found) === 'live' ? 'live' : 'replay');
    };
  });
}
