'use strict';

import { $, api, esc } from '../api.js';
import { icon } from '../icons.js';
import { state } from '../state.js';
import { skeletonCards, emptyState, renderBadge, bindSearchInput } from '../ui.js';
import { openRoom, submitTask } from '../player.js';

let roomDebounce = null;

export function initRoomsView() {
  $('btnRooms').onclick = () => loadRooms(1, false, $('searchRooms').value.trim());
  $('btnRoomsPrev').onclick = () => {
    if (state.rooms.page > 1) loadRooms(state.rooms.page - 1, false, state.rooms.query);
  };
  $('btnRoomsNext').onclick = () => {
    if (state.rooms.page < state.rooms.pages) loadRooms(state.rooms.page + 1, false, state.rooms.query);
  };
  $('btnRoomsMore').onclick = () => {
    if (state.rooms.page < state.rooms.pages) loadRooms(state.rooms.page + 1, true, state.rooms.query);
  };
  $('btnRoomsOnlyLive').onclick = () => {
    state.rooms.onlyLive = !state.rooms.onlyLive;
    $('btnRoomsOnlyLive').classList.toggle('active', state.rooms.onlyLive);
    renderRooms();
  };
  bindSearchInput($('searchRooms'), $('clearSearchRooms'), (val) => {
    clearTimeout(roomDebounce);
    roomDebounce = setTimeout(() => loadRooms(1, false, val.trim()), 300);
  });
}

export async function loadRooms(page = 1, append = false, q) {
  const query = q !== undefined ? q : state.rooms.query;
  state.rooms.query = query;
  state.rooms.loading = true;
  $('roomsHint').textContent = '加载与探测机位中…';
  if (!append) $('roomList').innerHTML = skeletonCards(6);

  const ctrl = new AbortController();
  const tm = setTimeout(() => ctrl.abort(), 30000);
  try {
    const r = await api(`/api/rooms?page=${page}&page_size=24&q=${encodeURIComponent(query)}`, { signal: ctrl.signal });
    clearTimeout(tm);
    const items = r.items || [];
    state.rooms.items = append ? state.rooms.items.concat(items) : items;
    state.rooms.page = r.page || page;
    state.rooms.pages = Math.max(1, r.pages || 1);
    state.rooms.total = r.total || 0;
    state.rooms.live = r.live || 0;
    state.rooms.loaded = true;
    renderRooms();
    if (!append && new URLSearchParams(location.search).get('roomplay') && state.rooms.items[0]) {
      setTimeout(() => openRoom(state.rooms.items[0]), 400);
    }
  } catch (e) {
    clearTimeout(tm);
    const msgText = (e.name === 'AbortError' ? '加载超时' : ('加载失败：' + e.message)) + '，可点击「刷新」重试';
    $('roomsHint').textContent = msgText;
    if (!append) {
      $('roomList').innerHTML = emptyState('alert', '加载教室失败', msgText, `<button class="btn primary sm" id="retryRooms">重试</button>`);
      const rb = $('retryRooms');
      if (rb) rb.onclick = () => loadRooms(page, false, query);
    }
  } finally {
    state.rooms.loading = false;
  }
}

export function renderRooms() {
  const rs = state.rooms;
  const list = rs.onlyLive ? rs.items.filter((it) => it.available) : rs.items;
  $('roomsHint').textContent = `共 ${rs.total} 间 · 第 ${rs.page}/${rs.pages} 页 · 本页有信号 ${rs.live} 间`;
  $('roomsPageInfo').textContent = `第 ${rs.page} / ${rs.pages} 页`;
  $('btnRoomsPrev').disabled = rs.page <= 1;
  $('btnRoomsNext').disabled = rs.page >= rs.pages;
  $('btnRoomsMore').disabled = rs.page >= rs.pages;

  const box = $('roomList');
  box.innerHTML = '';
  if (!list.length) {
    box.innerHTML = emptyState('rooms', '无匹配教室', rs.onlyLive ? '当前页暂无推流教室，可取消「仅看有信号」或翻页查看。' : '请尝试其他教学楼或教室号关键词。');
    return;
  }

  for (const it of list) {
    const ok = !!it.available;
    const cams = Array.isArray(it.cameras) ? it.cameras : [];
    const camPills = cams.map((c) => {
      const cok = c.available !== false && c.available !== 0;
      return `<span class="mini-cam ${cok ? 'ok' : 'off'}" title="${esc(c.label || '')}${cok ? ' · 可用' : ' · 未推流'}"><i class="cam-dot"></i>${esc(c.label || ('机位' + c.stream_type))}</span>`;
    }).join('');
    const card = document.createElement('article');
    card.className = `card room-card${ok ? ' state-live' : ''}`;
    card.innerHTML = `
      <div class="card-top">
        ${ok ? renderBadge('live', '直播中', true) : renderBadge('idle', '无信号', false)}
        <span class="card-chip num">${it.camera_count || 0}/${it.found_camera_count || cams.length || 0} 路可用</span>
      </div>
      <h3 class="card-title">${esc([it.building, it.room].filter(Boolean).join(' ') || '未命名教室')}</h3>
      <div class="card-meta">
        <div class="meta-line">${icon('mapPin', 'xs')}<span>${esc([it.campus, it.skjsm].filter(Boolean).join(' · ') || '—')}</span></div>
      </div>
      <div class="mini-cams">${camPills || '<span class="muted">无机位信息</span>'}</div>
      <div class="card-actions">
        <button class="btn primary sm" data-a="play" ${ok ? '' : 'disabled'}>${icon('play', 'xs')}<span>播放 / 机位</span></button>
        <button class="btn ghost sm" data-a="rec" ${ok ? '' : 'disabled'}>${icon('record', 'xs')}<span>录制</span></button>
      </div>
    `;
    card.querySelector('[data-a="play"]').onclick = () => openRoom(it);
    const rb = card.querySelector('[data-a="rec"]');
    if (ok) rb.onclick = () => roomRecord(it);
    box.appendChild(card);
  }
}

async function roomRecord(it) {
  await submitTask('record', {
    course_id: '',
    sub_id: '',
    title: [it.building, it.room].filter(Boolean).join(' '),
    camera_key: 't' + (it.stream_type || '3'),
    camera_label: it.camera_label || '教室直播',
    url: it.stream_url,
  });
}
