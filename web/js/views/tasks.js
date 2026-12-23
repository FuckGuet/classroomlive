'use strict';

import { $, api, esc, fmtBytes, copyText } from '../api.js';
import { icon } from '../icons.js';
import { state } from '../state.js';
import { toast, skeletonCards, emptyState, renderBadge, taskStatusMeta } from '../ui.js';
import { playLocal } from '../player.js';

export function initTasksView() {
  $('btnRefreshTasks').onclick = () => loadTasks(true);
}

export function startTaskPolling() {
  stopTaskPolling();
  loadTasks(false);
  state.tasks.pollTimer = setInterval(() => {
    if (state.activeView === 'tasks' && state.session.logged_in) {
      loadTasks(false);
    }
  }, 2000);
}

export function stopTaskPolling() {
  if (state.tasks.pollTimer) {
    clearInterval(state.tasks.pollTimer);
    state.tasks.pollTimer = null;
  }
}

export function startTaskBadgePolling() {
  stopTaskBadgePolling();
  const poll = async () => {
    if (!state.session.logged_in) return;
    try {
      const r = await api('/api/tasks');
      state.tasks.list = r.tasks || [];
      updateTaskNavBadge();
    } catch { /* ignore */ }
  };
  poll();
  state.tasks.badgeTimer = setInterval(poll, 8000);
}

export function stopTaskBadgePolling() {
  if (state.tasks.badgeTimer) {
    clearInterval(state.tasks.badgeTimer);
    state.tasks.badgeTimer = null;
  }
}

function updateTaskNavBadge() {
  const running = state.tasks.list.filter((t) => ['running', 'queued', 'stopping'].includes(t.status)).length;
  const badge = $('navTaskBadge');
  if (!badge) return;
  badge.textContent = String(running);
  badge.classList.toggle('hidden', running === 0);
}

export async function loadTasks(showLoading = false) {
  if (showLoading) $('taskList').innerHTML = skeletonCards(3);
  try {
    const r = await api('/api/tasks');
    state.tasks.list = r.tasks || [];
    updateTaskNavBadge();
    renderTaskStats();
    renderTasks();
  } catch (e) {
    if (showLoading) $('taskList').innerHTML = emptyState('alert', '读取任务列表失败', e.message);
  }
}

function renderTaskStats() {
  const list = state.tasks.list;
  const counts = { all: list.length, running: 0, done: 0, failed: 0 };
  for (const t of list) {
    if (['running', 'queued', 'stopping'].includes(t.status)) counts.running++;
    else if (t.status === 'done') counts.done++;
    else if (t.status === 'failed') counts.failed++;
  }
  const defs = [
    ['all', '全部', ''],
    ['running', '进行中', 'replay'],
    ['done', '已完成', 'done'],
    ['failed', '失败', 'live'],
  ];
  const box = $('taskStats');
  box.innerHTML = defs.map(([k, label, cls]) => `
    <button type="button" class="stat-pill ${cls}${state.tasks.filter === k ? ' active' : ''}" data-filter="${k}">
      <span>${label}</span><strong class="num">${counts[k]}</strong>
    </button>
  `).join('');
  box.querySelectorAll('[data-filter]').forEach((b) => {
    b.onclick = () => {
      state.tasks.filter = b.dataset.filter;
      renderTaskStats();
      renderTasks();
    };
  });
}

function renderTasks() {
  const f = state.tasks.filter;
  const list = state.tasks.list.filter((t) => {
    if (f === 'running') return ['running', 'queued', 'stopping'].includes(t.status);
    if (f === 'done') return t.status === 'done';
    if (f === 'failed') return t.status === 'failed';
    return true;
  });
  const box = $('taskList');
  box.innerHTML = '';
  if (!list.length) {
    box.innerHTML = emptyState('tasks', '暂无任务记录', '在课程或教室页面点击「录制」或「下载」即可创建任务。');
    return;
  }

  for (const t of list) {
    const sm = taskStatusMeta(t.status);
    const indeterminate = Number(t.progress) < 0;
    const pct = indeterminate ? 100 : Math.max(0, Math.min(100, Number(t.progress) || 0));
    const autoExpand = ['running', 'stopping', 'failed'].includes(t.status);
    const isExpanded = state.tasks.expandedLogs.has(t.id) || (autoExpand && !state.tasks.expandedLogs.has('!closed:' + t.id));
    const logs = (t.log || []).slice(-12).join('\n');
    const fullLog = logs + (t.error ? `\nERROR: ${t.error}` : '');
    const card = document.createElement('article');
    card.className = `task-card status-${t.status}`;
    card.innerHTML = `
      <div class="task-head">
        <div class="task-kind-ico">${icon(t.kind === 'record' ? 'record' : 'download')}</div>
        <div class="task-head-main">
          <div class="task-title-row">
            <span class="task-title">${esc(t.title || '未命名任务')}</span>
            ${renderBadge(sm.cls, sm.label, sm.dot)}
          </div>
          <div class="task-sub num">
            <span>${t.kind === 'record' ? '直播录制' : '回放下载'}</span>
            ${t.camera_label ? `<span>· ${esc(t.camera_label)}</span>` : ''}
            ${t.started_at ? `<span>· ${esc(t.started_at)}</span>` : ''}
          </div>
        </div>
        <div class="task-actions">
          ${t.status === 'running' || t.status === 'queued'
            ? `<button class="btn danger sm" data-stop="${esc(t.id)}">${icon('stop', 'xs')}<span>停止</span></button>`
            : ''}
          ${t.status === 'done'
            ? `<button class="btn primary sm" data-open="${esc(t.id)}">${icon('play', 'xs')}<span>播放本地</span></button>
               <button class="btn ghost sm" data-asr="${esc(t.id)}">${icon('subtitles', 'xs')}<span>本地转文字</span></button>`
            : ''}
        </div>
      </div>
      <div class="progress">
        <i class="${indeterminate && t.status === 'running' ? 'indeterminate' : ''}" style="width:${pct}%"></i>
      </div>
      <div class="task-meta num">
        <span>${indeterminate ? '直播持续录制中' : `${pct.toFixed(0)}%`}</span>
        <span>${fmtBytes(t.bytes)}</span>
        <span>${t.segments || 0}/${t.total_segments || '?'} 分片</span>
        ${t.output_path
          ? `<button type="button" class="path-copy" data-copy="${esc(t.output_path)}" title="点击复制输出路径">${icon('copy', 'xs')}<span>${esc(t.output_path)}</span></button>`
          : ''}
      </div>
      ${fullLog
        ? `<div class="task-log-wrap">
             <button type="button" class="log-toggle" data-toggle="${esc(t.id)}">
               ${icon('chevronDown', 'xs' + (isExpanded ? ' rot' : ''))}
               <span>${isExpanded ? '收起日志' : '展开日志'}</span>
             </button>
             <pre class="logbox${isExpanded ? '' : ' hidden'}">${esc(fullLog)}</pre>
           </div>`
        : ''}
    `;

    const stopBtn = card.querySelector('[data-stop]');
    if (stopBtn) {
      stopBtn.onclick = async () => {
        try {
          await api(`/api/tasks/${encodeURIComponent(t.id)}/stop`, { method: 'POST' });
          toast('已发送停止请求', 'info');
          loadTasks(false);
        } catch (e) {
          toast('停止失败：' + e.message, 'err');
        }
      };
    }
    const openBtn = card.querySelector('[data-open]');
    if (openBtn) openBtn.onclick = () => playLocal(t);
    const asrBtn = card.querySelector('[data-asr]');
    if (asrBtn) asrBtn.onclick = () => doTranscribe(t);
    const copyBtn = card.querySelector('[data-copy]');
    if (copyBtn) {
      copyBtn.onclick = async () => {
        const ok = await copyText(t.output_path);
        toast(ok ? '已复制路径' : '复制失败', ok ? 'ok' : 'err');
      };
    }
    const toggleBtn = card.querySelector('[data-toggle]');
    if (toggleBtn) {
      toggleBtn.onclick = () => {
        if (isExpanded) {
          state.tasks.expandedLogs.delete(t.id);
          state.tasks.expandedLogs.add('!closed:' + t.id);
        } else {
          state.tasks.expandedLogs.delete('!closed:' + t.id);
          state.tasks.expandedLogs.add(t.id);
        }
        renderTasks();
      };
    }
    box.appendChild(card);
  }
}

async function doTranscribe(t) {
  toast('开始本地转写，请稍候…', 'info', 3000);
  try {
    const r = await api('/api/transcribe', { method: 'POST', body: JSON.stringify({ task_id: t.id }) });
    if (r.ok === false) {
      toast(r.message || '转写未完成', 'err', 4500);
      return;
    }
    toast(`转写完成：${r.segments} 段`, 'ok');
  } catch (e) {
    toast('转写失败：' + e.message, 'err', 4000);
  }
}
