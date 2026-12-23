'use strict';

import { $, esc, courseState } from './api.js';
import { icon } from './icons.js';
import { state } from './state.js';

// ---------- Toast 通知栈 ----------
export function toast(message, type = 'info', ms = 2600) {
  const stack = $('toastStack');
  if (!stack) return;
  const el = document.createElement('div');
  const icoName = type === 'ok' ? 'check' : type === 'err' ? 'alert' : 'info';
  el.className = `toast-item ${type}`;
  el.innerHTML = `<span class="toast-ico">${icon(icoName)}</span><span class="toast-text">${esc(message)}</span>`;
  stack.appendChild(el);
  requestAnimationFrame(() => el.classList.add('show'));
  const remove = () => {
    el.classList.remove('show');
    setTimeout(() => el.remove(), 220);
  };
  el.onclick = remove;
  setTimeout(remove, ms);
}

export function setMsg(el, text, type = 'info') {
  if (!el) return;
  el.textContent = text || '';
  el.className = text ? `msg ${type}` : 'msg';
}

// ---------- 主题切换 ----------
export function initTheme() {
  let saved = 'dark';
  try {
    saved = localStorage.getItem('guet_theme') || 'dark';
  } catch {
    saved = 'dark';
  }
  applyTheme(saved === 'light' ? 'light' : 'dark', false);
}

export function applyTheme(theme, persist = true) {
  state.theme = theme === 'light' ? 'light' : 'dark';
  document.documentElement.setAttribute('data-theme', state.theme);
  if (persist) {
    try {
      localStorage.setItem('guet_theme', state.theme);
    } catch { /* ignore */ }
  }
  const nextIcon = state.theme === 'dark' ? 'sun' : 'moon';
  const nextLabel = state.theme === 'dark' ? '浅色主题' : '深色主题';
  document.querySelectorAll('[data-theme-toggle]').forEach((btn) => {
    btn.title = `切换到${nextLabel}`;
    btn.setAttribute('aria-label', `切换到${nextLabel}`);
    const icoSlot = btn.querySelector('.theme-ico');
    const lblSlot = btn.querySelector('.theme-lbl');
    if (icoSlot) icoSlot.innerHTML = icon(nextIcon);
    if (lblSlot) lblSlot.textContent = nextLabel;
    if (!icoSlot && !lblSlot) btn.innerHTML = icon(nextIcon);
  });
}

export function toggleTheme() {
  applyTheme(state.theme === 'dark' ? 'light' : 'dark', true);
}

// ---------- 骨架屏与空状态 ----------
export function skeletonCards(count = 6) {
  return Array.from({ length: count }).map(() => `
    <div class="card skeleton-card" aria-hidden="true">
      <div class="sk sk-row" style="width:32%"></div>
      <div class="sk sk-title"></div>
      <div class="sk sk-line" style="width:68%"></div>
      <div class="sk sk-line" style="width:52%"></div>
      <div class="sk-actions">
        <div class="sk sk-btn"></div>
        <div class="sk sk-btn sm"></div>
        <div class="sk sk-btn sm"></div>
      </div>
    </div>
  `).join('');
}

export function emptyState(iconName, title, desc = '', actionHtml = '') {
  return `
    <div class="empty-state">
      <div class="empty-ico">${icon(iconName)}</div>
      <div class="empty-title">${esc(title)}</div>
      ${desc ? `<div class="empty-desc">${esc(desc)}</div>` : ''}
      ${actionHtml ? `<div class="empty-act">${actionHtml}</div>` : ''}
    </div>
  `;
}

// ---------- 状态徽标 ----------
export function stateBadgeMeta(st, fallbackLabel = '') {
  switch (st) {
    case 'live':
      return { cls: 'live', label: '直播中', dot: true };
    case 'upcoming':
      return { cls: 'upcoming', label: '未开始', dot: false };
    case 'generating':
      return { cls: 'gen', label: '回放生成中', dot: true };
    case 'ready':
      return { cls: 'replay', label: '可回放', dot: false };
    default:
      return { cls: 'idle', label: fallbackLabel || '已结束', dot: false };
  }
}

export function renderBadge(cls, label, dot = false) {
  return `<span class="badge ${cls}">${dot ? '<i class="dot"></i>' : ''}${esc(label)}</span>`;
}

export function taskStatusMeta(status) {
  switch (status) {
    case 'queued':
      return { cls: 'idle', label: '排队中', dot: false };
    case 'running':
      return { cls: 'replay', label: '进行中', dot: true };
    case 'stopping':
      return { cls: 'gen', label: '停止中', dot: true };
    case 'done':
      return { cls: 'done', label: '已完成', dot: false };
    case 'failed':
      return { cls: 'live', label: '失败', dot: false };
    case 'cancelled':
      return { cls: 'idle', label: '已取消', dot: false };
    default:
      return { cls: 'idle', label: status || '未知', dot: false };
  }
}

// ---------- 课程卡片 ----------
export function courseCard(c, { onPlay, onRec, onDl } = {}) {
  const div = document.createElement('article');
  const st = courseState(c);
  div.className = `card course-card state-${st}`;
  const b = stateBadgeMeta(st, c.status_label);
  const recDis = st === 'live' ? '' : 'disabled';
  const dlDis = (st === 'generating' || st === 'upcoming') ? 'disabled' : '';
  const dlTip = st === 'generating'
    ? '回放正在转码生成中，暂不可下载'
    : st === 'upcoming'
      ? '课程尚未开始'
      : '下载当前课程回放';
  const recTip = st === 'live' ? '录制正在直播的课程' : '仅直播中的课程可直接录制';
  const timeText = [c.quantum, c.quantum_time].filter(Boolean).join(' · ') || '时间待定';
  const placeText = [c.room || '教室待定', c.college].filter(Boolean).join(' · ');

  div.innerHTML = `
    <div class="card-top">
      ${renderBadge(b.cls, b.label, b.dot)}
      ${c.quantum ? `<span class="card-chip">${esc(c.quantum)}</span>` : ''}
    </div>
    <h3 class="card-title" title="${esc(c.title || '未命名课程')}">${esc(c.title || '未命名课程')}</h3>
    ${c.sub_title ? `<div class="card-sub">${esc(c.sub_title)}</div>` : ''}
    <div class="card-meta">
      <div class="meta-line">${icon('user', 'xs')}<span>${esc(c.teacher || '教师待定')}</span></div>
      <div class="meta-line">${icon('mapPin', 'xs')}<span>${esc(placeText)}</span></div>
      <div class="meta-line">${icon('clock', 'xs')}<span class="num">${esc(timeText)}</span></div>
    </div>
    <div class="card-actions">
      <button class="btn primary sm" data-act="play">${icon('play', 'xs')}<span>播放 / 机位</span></button>
      <button class="btn ghost sm" data-act="rec" ${recDis} title="${esc(recTip)}">${icon('record', 'xs')}<span>录制</span></button>
      <button class="btn ghost sm" data-act="dl" ${dlDis} title="${esc(dlTip)}">${icon('download', 'xs')}<span>下载</span></button>
    </div>
  `;

  div.querySelector('[data-act="play"]').onclick = () => onPlay && onPlay(c);
  const recBtn = div.querySelector('[data-act="rec"]');
  if (!recBtn.disabled) recBtn.onclick = () => onRec && onRec(c);
  const dlBtn = div.querySelector('[data-act="dl"]');
  if (!dlBtn.disabled) dlBtn.onclick = () => onDl && onDl(c);
  return div;
}

// ---------- 搜索框清空按钮绑定 ----------
export function bindSearchInput(inputEl, clearBtnEl, onChange) {
  if (!inputEl) return;
  const sync = () => {
    if (clearBtnEl) clearBtnEl.classList.toggle('hidden', !inputEl.value);
  };
  inputEl.addEventListener('input', () => {
    sync();
    onChange && onChange(inputEl.value);
  });
  if (clearBtnEl) {
    clearBtnEl.addEventListener('click', () => {
      inputEl.value = '';
      sync();
      inputEl.focus();
      onChange && onChange('');
    });
  }
  sync();
}
