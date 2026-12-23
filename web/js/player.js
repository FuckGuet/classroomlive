'use strict';

import { $, api, esc, fmtTime, fileUrl, norm } from './api.js';
import { icon } from './icons.js';
import { state } from './state.js';
import { toast, setMsg, renderBadge, stateBadgeMeta, emptyState } from './ui.js';

let hls = null;
let callbacks = { onTaskCreated: null };

export function isPlayerOpen() {
  return state.player.open;
}

export function isLightboxOpen() {
  const lb = $('pptLightbox');
  return lb && !lb.classList.contains('hidden');
}

export function initPlayer(opts = {}) {
  callbacks = { ...callbacks, ...opts };

  $('btnClosePlayer').onclick = closePlayer;
  $('playerBackdrop').onclick = closePlayer;
  $('btnRec').onclick = () => taskFromCurrent('record');
  $('btnDl').onclick = () => taskFromCurrent('download');

  // 播放倍速
  $('playerSpeed').onchange = (e) => {
    const rate = Number(e.target.value) || 1;
    $('video').playbackRate = rate;
  };

  // 画中画
  const pipBtn = $('btnPip');
  if (!document.pictureInPictureEnabled) {
    pipBtn.disabled = true;
    pipBtn.title = '当前浏览器不支持画中画';
  }
  pipBtn.onclick = async () => {
    const v = $('video');
    try {
      if (document.pictureInPictureElement) {
        await document.exitPictureInPicture();
      } else if (v.requestPictureInPicture) {
        await v.requestPictureInPicture();
      }
    } catch (e) {
      toast('无法切换画中画：' + e.message, 'err');
    }
  };

  // 侧边栏 Tab
  document.querySelectorAll('#studioTabs button').forEach((btn) => {
    btn.onclick = () => setStudioTab(btn.dataset.tab);
  });

  // 语音识别
  $('btnAsrPreview').onclick = loadAsrPreview;
  $('btnAsrTxt').onclick = exportAsrTxt;
  $('asrSearch').oninput = () => {
    state.player.asrQuery = $('asrSearch').value || '';
    renderAsrList();
  };

  // PPT
  $('btnPpt').onclick = loadPptSlides;

  // PPT Lightbox
  $('lbClose').onclick = closeLightbox;
  $('lbBackdrop').onclick = closeLightbox;
  $('lbPrev').onclick = () => stepLightbox(-1);
  $('lbNext').onclick = () => stepLightbox(1);

  // 播放进度高亮字幕
  $('video').addEventListener('timeupdate', syncActiveSubtitle);
}

function setStudioTab(tab) {
  state.player.activeTab = tab;
  document.querySelectorAll('#studioTabs button').forEach((b) => {
    b.classList.toggle('active', b.dataset.tab === tab);
  });
  document.querySelectorAll('.studio-panel').forEach((p) => {
    p.classList.toggle('hidden', p.dataset.panel !== tab);
  });
}

function setVideoOverlay(text = '', type = 'info') {
  const ov = $('videoOverlay');
  if (!ov) return;
  if (!text) {
    ov.classList.add('hidden');
    ov.innerHTML = '';
    return;
  }
  const ico = type === 'err' ? 'alert' : 'info';
  ov.className = `video-overlay ${type}`;
  ov.innerHTML = `<div class="ov-box">${icon(ico)}<span>${esc(text)}</span></div>`;
}

function resetStudioSide({ roomMode = false, localMode = false } = {}) {
  state.player.asrSegments = [];
  state.player.asrQuery = '';
  state.player.asrLoadedSid = '';
  state.player.pptItems = [];
  state.player.pptIndex = -1;
  state.player.pptLoadedSid = '';
  state.player.localSegments = [];

  $('asrSearch').value = '';
  $('asrMsg').textContent = '';
  $('asrPreview').innerHTML = roomMode
    ? emptyState('subtitles', '教室点播无语音识别', '仅课程直播与回放场次提供 AI 语音识别全文。')
    : emptyState('subtitles', '尚未加载语音识别', '点击上方「预览」读取平台 AI 转写全文。');

  $('pptMsg').textContent = '';
  $('pptGrid').innerHTML = roomMode
    ? emptyState('slides', '教室点播无课件 PPT', '仅课程直播与回放场次提供自动抓取的 PPT。')
    : emptyState('slides', '尚未加载课件 PPT', '点击上方「加载 PPT」获取该场次课件缩略图。');

  $('subList').innerHTML = emptyState('fileText', '暂无本地字幕', '可在任务中心对已完成录像执行「本地转文字」。');

  $('btnAsrPreview').disabled = roomMode;
  $('btnAsrTxt').disabled = roomMode;
  $('btnPpt').disabled = roomMode;
  $('btnRec').disabled = localMode;
  $('btnDl').disabled = localMode;

  setStudioTab(localMode ? 'subs' : 'asr');
}

export async function openPlayer(course, mode = 'live') {
  const p = state.player;
  p.open = true;
  p.course = course;
  p.cameras = [];
  p.cameraKey = null;
  p.mode = mode;
  p.state = course.state || '';
  p.isRoom = false;
  p.isLocal = false;

  $('player').classList.remove('hidden');
  document.body.classList.add('modal-open');
  const bMeta = stateBadgeMeta(p.state || (mode === 'live' ? 'live' : 'ready'), course.status_label);
  $('playerBadge').innerHTML = renderBadge(bMeta.cls, bMeta.label, bMeta.dot);
  $('playerTitle').textContent = course.title || '未命名课程';
  $('playerSubtitle').textContent = [course.teacher, course.room, course.quantum_time].filter(Boolean).join(' · ') || '正在读取场次信息…';
  $('camTabs').innerHTML = '<span class="muted">正在解析机位与流地址…</span>';
  setMsg($('playerMsg'), '');
  setVideoOverlay('正在解析播放地址…', 'info');
  resetStudioSide({ roomMode: false, localMode: false });

  try {
    const r = await api(`/api/play/${encodeURIComponent(course.course_id)}/${encodeURIComponent(course.sub_id)}`);
    if (!state.player.open || state.player.course !== course) return;
    p.cameras = r.cameras || [];
    p.state = r.state || p.state;
    const updatedMeta = stateBadgeMeta(p.state, course.status_label);
    $('playerBadge').innerHTML = renderBadge(updatedMeta.cls, updatedMeta.label, updatedMeta.dot);

    if (!p.cameras.length) {
      const m = r.message || (r.state === 'generating'
        ? '该场次回放生成中，请稍后再试'
        : '未解析到机位，可能未开播或暂无信号');
      $('camTabs').innerHTML = `<span class="muted">${esc(m)}</span>`;
      setMsg($('playerMsg'), m, 'err');
      setVideoOverlay(m, 'err');
      return;
    }

    renderCams();
    const firstOk = p.cameras.find((c) => c.available !== false && c.available !== 0);
    if (firstOk) {
      selectCam(firstOk.key);
    } else {
      const m = r.message || '所有机位当前均未推流（无可用信号）';
      setMsg($('playerMsg'), m, 'err');
      setVideoOverlay(m, 'err');
    }
  } catch (e) {
    $('camTabs').innerHTML = `<span class="msg err">解析失败：${esc(e.message)}</span>`;
    setMsg($('playerMsg'), '解析失败：' + e.message, 'err');
    setVideoOverlay('解析失败：' + e.message, 'err');
  }
}

export function openRoom(it) {
  const title = [it.building, it.room].filter(Boolean).join(' ') || '教室直播';
  const rawCams = Array.isArray(it.cameras) ? it.cameras : [];
  const cams = rawCams.map((c) => ({
    key: 't' + c.stream_type,
    label: c.label || ('机位 ' + c.stream_type),
    url: c.url,
    available: c.available !== false && c.available !== 0,
    status: c.status,
  }));
  if (!cams.length) {
    toast('该教室当前没有机位信息', 'err');
    return;
  }

  const okN = cams.filter((c) => c.available).length;
  const p = state.player;
  p.open = true;
  p.course = { course_id: '', sub_id: '', title };
  p.cameras = cams;
  p.cameraKey = null;
  p.mode = 'live';
  p.state = okN > 0 ? 'live' : 'ended';
  p.isRoom = true;
  p.isLocal = false;

  $('player').classList.remove('hidden');
  document.body.classList.add('modal-open');
  $('playerBadge').innerHTML = okN > 0
    ? renderBadge('live', '教室直播', true)
    : renderBadge('idle', '无信号', false);
  $('playerTitle').textContent = title;
  $('playerSubtitle').textContent = [it.campus, it.skjsm, `可用机位 ${okN}/${cams.length}`].filter(Boolean).join(' · ');
  setMsg($('playerMsg'), '');
  resetStudioSide({ roomMode: true, localMode: false });

  renderCams();
  const firstOk = cams.find((c) => c.available);
  if (firstOk) {
    selectCam(firstOk.key);
  } else {
    const m = '该教室所有机位当前均未推流';
    setMsg($('playerMsg'), m, 'err');
    setVideoOverlay(m, 'err');
  }
}

export function playLocal(t) {
  const p = state.player;
  p.open = true;
  p.course = { course_id: t.course_id || '', sub_id: t.sub_id || '', title: t.title || '本地回放' };
  p.cameras = [];
  p.cameraKey = null;
  p.mode = 'local';
  p.state = 'ready';
  p.isRoom = false;
  p.isLocal = true;

  $('player').classList.remove('hidden');
  document.body.classList.add('modal-open');
  $('playerBadge').innerHTML = renderBadge('done', '本地文件', false);
  $('playerTitle').textContent = t.title || '本地回放';
  $('playerSubtitle').textContent = [t.kind === 'record' ? '录制' : '下载', t.camera_label, t.output_path].filter(Boolean).join(' · ');
  $('camTabs').innerHTML = '<span class="muted">正在播放本地保存的媒体文件</span>';
  setMsg($('playerMsg'), '');
  setVideoOverlay('');
  resetStudioSide({ roomMode: false, localMode: true });

  destroyMedia();
  const v = $('video');
  v.src = fileUrl(t.output_path, state.dataDir);
  v.play().catch(() => {});
  loadTranscriptFor(t.id);
}

function destroyMedia() {
  if (hls) {
    hls.destroy();
    hls = null;
  }
  const v = $('video');
  if (v) {
    v.pause();
    v.removeAttribute('src');
    v.load();
    v.playbackRate = 1;
  }
  const sp = $('playerSpeed');
  if (sp) sp.value = '1';
}

export function closePlayer() {
  closeLightbox();
  if (document.pictureInPictureElement) {
    document.exitPictureInPicture().catch(() => {});
  }
  state.player.open = false;
  $('player').classList.add('hidden');
  document.body.classList.remove('modal-open');
  destroyMedia();
}

function renderCams() {
  const box = $('camTabs');
  box.innerHTML = '';
  for (const cam of state.player.cameras) {
    const ok = cam.available !== false && cam.available !== 0;
    const b = document.createElement('button');
    b.type = 'button';
    b.className = `cam-pill${cam.key === state.player.cameraKey ? ' active' : ''}${ok ? ' ok' : ' off'}`;
    b.disabled = !ok;
    b.innerHTML = `<i class="cam-dot"></i><span>${esc(cam.label)}</span>${ok ? '' : '<em class="cam-state">未推流</em>'}`;
    if (!ok) {
      b.title = `该机位未推流（HTTP ${cam.status || '—'}），不可切换`;
    } else {
      b.onclick = () => selectCam(cam.key);
    }
    box.appendChild(b);
  }
}

function selectCam(key) {
  state.player.cameraKey = key;
  renderCams();
  const cam = state.player.cameras.find((c) => c.key === key);
  if (!cam) return;
  if (cam.available === false || cam.available === 0) {
    const m = `该机位当前无信号（${cam.label}，HTTP ${cam.status || '—'}），请切换其他机位`;
    setMsg($('playerMsg'), m, 'err');
    setVideoOverlay(m, 'err');
    return;
  }
  setMsg($('playerMsg'), '');
  setVideoOverlay('');
  playUrl(cam.url);
}

function playUrl(url) {
  const v = $('video');
  if (hls) {
    hls.destroy();
    hls = null;
  }
  const src = url.includes('.m3u8') ? '/api/hls?u=' + encodeURIComponent(url) : url;
  if (url.includes('.m3u8') && window.Hls && window.Hls.isSupported()) {
    hls = new window.Hls({
      maxBufferLength: 30,
      manifestLoadingTimeOut: 12000,
      manifestLoadingMaxRetry: 1,
      fragLoadingMaxRetry: 2,
    });
    hls.loadSource(src);
    hls.attachMedia(v);
    hls.on(window.Hls.Events.ERROR, (_e, d) => {
      if (!d.fatal) return;
      let tip = `播放错误：${d.type}/${d.details}`;
      if (d.details === 'manifestLoadError' || d.type === 'networkError') {
        tip = '该机位拉流失败（manifest 加载错误），可能未推流或地址过期，请切换其他机位。';
      }
      setMsg($('playerMsg'), tip, 'err');
      setVideoOverlay(tip, 'err');
    });
  } else {
    v.src = src;
  }
  v.play().catch(() => {});
}

// ---------- 任务提交 ----------
async function taskFromCurrent(kind) {
  const p = state.player;
  if (!p.course || !p.cameraKey) {
    toast('请先选择可用机位', 'err');
    return;
  }
  const cam = p.cameras.find((c) => c.key === p.cameraKey) || {};
  const body = {
    course_id: p.course.course_id || '',
    sub_id: p.course.sub_id || '',
    title: p.course.title || '未命名',
    camera_key: cam.key || '',
    camera_label: cam.label || '',
    url: cam.url || '',
  };
  await submitTask(kind, body);
}

export async function submitTask(kind, body) {
  try {
    const r = await api('/api/' + kind, { method: 'POST', body: JSON.stringify(body) });
    toast(`${kind === 'record' ? '已开始录制' : '已开始下载'} · 任务 ${r.task_id.slice(0, 8)}`, 'ok');
    if (state.player.open) {
      setMsg($('playerMsg'), `任务已创建：${r.task_id.slice(0, 8)}`, 'ok');
    }
    if (callbacks.onTaskCreated) callbacks.onTaskCreated(r);
  } catch (e) {
    toast('创建任务失败：' + e.message, 'err', 3500);
  }
}

// ---------- 语音识别全文 ----------
function curSid() { return state.player.course ? state.player.course.sub_id : ''; }
function curCid() { return state.player.course ? state.player.course.course_id : ''; }

async function loadAsrPreview() {
  const sid = curSid();
  if (!sid) return toast('请先打开一门课程', 'err');
  $('asrMsg').textContent = '读取语音识别…';
  $('btnAsrPreview').disabled = true;
  try {
    const r = await api('/api/asr?sub_id=' + encodeURIComponent(sid));
    state.player.asrSegments = (r.segments || []).map((s) => ({
      start: Number(s.start) || 0,
      end: Number(s.end) || 0,
      text: s.text || '',
    }));
    state.player.asrLoadedSid = sid;
    $('asrMsg').textContent = `共 ${r.count || 0} 段 / ${r.chars || 0} 字`;
    renderAsrList();
  } catch (e) {
    $('asrMsg').textContent = '读取失败：' + e.message;
    $('asrPreview').innerHTML = emptyState('alert', '读取语音识别失败', e.message);
  } finally {
    $('btnAsrPreview').disabled = state.player.isRoom;
  }
}

function renderAsrList() {
  const box = $('asrPreview');
  const q = norm(state.player.asrQuery.trim());
  const segs = q
    ? state.player.asrSegments.filter((s) => norm(s.text).includes(q))
    : state.player.asrSegments;

  if (!state.player.asrSegments.length) {
    box.innerHTML = emptyState('subtitles', '暂无语音识别内容', '该场次可能尚未生成 AI 转写文本。');
    return;
  }
  if (!segs.length) {
    box.innerHTML = emptyState('search', '无匹配语句', '请更换关键词重试。');
    return;
  }

  box.innerHTML = '';
  for (const s of segs) {
    const row = document.createElement('button');
    row.type = 'button';
    row.className = 'seg';
    row.dataset.start = String(s.start);
    row.innerHTML = `<span class="ts num">${fmtTime(s.start)}</span><span class="tx">${esc(s.text)}</span>`;
    row.onclick = () => {
      const v = $('video');
      v.currentTime = s.start;
      v.play().catch(() => {});
    };
    box.appendChild(row);
  }
  syncActiveSubtitle();
}

function exportAsrTxt() {
  const sid = curSid();
  if (!sid) return toast('请先打开一门课程', 'err');
  const ts = $('asrTs').checked ? 1 : 0;
  const title = (state.player.course && state.player.course.title) || '语音识别';
  const url = `/api/asr/txt?sub_id=${encodeURIComponent(sid)}&timestamps=${ts}&title=${encodeURIComponent(title)}`;
  const a = document.createElement('a');
  a.href = url;
  a.download = '';
  document.body.appendChild(a);
  a.click();
  a.remove();
  toast(ts ? '正在生成带时间戳 TXT…' : '正在生成全文 TXT…', 'info');
}

// ---------- 本地字幕 ----------
async function loadTranscriptFor(taskId) {
  try {
    const r = await api('/api/transcript/' + encodeURIComponent(taskId));
    if (r.error) return;
    state.player.localSegments = r.segments || [];
    renderLocalSubs();
  } catch { /* ignore */ }
}

function renderLocalSubs() {
  const box = $('subList');
  const segs = state.player.localSegments;
  if (!segs.length) {
    box.innerHTML = emptyState('fileText', '暂无本地字幕', '可在任务中心点击「本地转文字」生成字幕。');
    return;
  }
  box.innerHTML = '';
  for (const s of segs) {
    const row = document.createElement('button');
    row.type = 'button';
    row.className = 'seg';
    row.dataset.start = String(Number(s.start) || 0);
    row.innerHTML = `<span class="ts num">${fmtTime(s.start)}</span><span class="tx">${esc(s.text)}</span>`;
    row.onclick = () => {
      const v = $('video');
      v.currentTime = Number(s.start) || 0;
      v.play().catch(() => {});
    };
    box.appendChild(row);
  }
}

function syncActiveSubtitle() {
  const v = $('video');
  if (!v || !state.player.open) return;
  const t = v.currentTime || 0;
  const activeContainer = state.player.activeTab === 'asr' ? $('asrPreview')
    : state.player.activeTab === 'subs' ? $('subList') : null;
  if (!activeContainer) return;
  const rows = activeContainer.querySelectorAll('.seg');
  if (!rows.length) return;
  let activeIdx = -1;
  for (let i = 0; i < rows.length; i++) {
    const start = Number(rows[i].dataset.start) || 0;
    if (start <= t + 0.5) activeIdx = i;
    else break;
  }
  rows.forEach((el, i) => {
    el.classList.toggle('current', i === activeIdx);
  });
}

// ---------- 课件 PPT & Lightbox ----------
async function loadPptSlides() {
  const sid = curSid();
  const cid = curCid();
  if (!sid) return toast('请先打开一门课程', 'err');
  $('pptMsg').textContent = '加载中…';
  $('btnPpt').disabled = true;
  try {
    const r = await api(`/api/ppt?course_id=${encodeURIComponent(cid)}&sub_id=${encodeURIComponent(sid)}`);
    state.player.pptItems = r.items || [];
    state.player.pptLoadedSid = sid;
    $('pptMsg').textContent = `共 ${r.count || 0} 页`;
    renderPptGrid();
  } catch (e) {
    $('pptMsg').textContent = '加载失败：' + e.message;
    $('pptGrid').innerHTML = emptyState('alert', '加载 PPT 失败', e.message);
  } finally {
    $('btnPpt').disabled = state.player.isRoom;
  }
}

function renderPptGrid() {
  const box = $('pptGrid');
  const items = state.player.pptItems;
  if (!items.length) {
    box.innerHTML = emptyState('slides', '暂无课件 PPT', '平台暂未提取到该场次的 PPT 画面。');
    return;
  }
  box.innerHTML = '';
  items.forEach((it, idx) => {
    const card = document.createElement('button');
    card.type = 'button';
    card.className = 'ppt-item';
    card.innerHTML = `
      <div class="ppt-thumb">
        <img src="${esc(it.thumb || it.img)}" loading="lazy" alt="PPT 第 ${idx + 1} 页" />
        <span class="ppt-page num">P${idx + 1}</span>
      </div>
      <div class="ppt-cap num">${esc(it.time || '')}</div>
    `;
    card.onclick = () => openLightbox(idx);
    box.appendChild(card);
  });
}

function openLightbox(idx) {
  const items = state.player.pptItems;
  if (!items.length) return;
  state.player.pptIndex = Math.max(0, Math.min(items.length - 1, idx));
  renderLightbox();
  $('pptLightbox').classList.remove('hidden');
}

function stepLightbox(delta) {
  const items = state.player.pptItems;
  if (!items.length) return;
  const next = state.player.pptIndex + delta;
  if (next < 0 || next >= items.length) return;
  state.player.pptIndex = next;
  renderLightbox();
}

function renderLightbox() {
  const items = state.player.pptItems;
  const idx = state.player.pptIndex;
  const it = items[idx];
  if (!it) return;
  $('lbImg').src = it.img || it.thumb;
  $('lbMeta').textContent = `第 ${idx + 1} / ${items.length} 页${it.time ? ' · ' + it.time : ''}`;
  $('lbOpenOrig').href = it.img || it.thumb;
  $('lbPrev').disabled = idx <= 0;
  $('lbNext').disabled = idx >= items.length - 1;
}

export function closeLightbox() {
  const lb = $('pptLightbox');
  if (lb) lb.classList.add('hidden');
}

export { stepLightbox };
