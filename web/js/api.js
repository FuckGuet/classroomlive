'use strict';

export const $ = (id) => document.getElementById(id);

export async function api(path, opts = {}) {
  const headers = { 'content-type': 'application/json', ...(opts.headers || {}) };
  const res = await fetch(path, { ...opts, headers });
  const text = await res.text();
  let data;
  try {
    data = text ? JSON.parse(text) : {};
  } catch {
    data = { raw: text };
  }
  if (!res.ok) {
    throw new Error(data.error || `HTTP ${res.status}`);
  }
  return data;
}

export function esc(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  }[c]));
}

export function norm(s) {
  return String(s == null ? '' : s).toLowerCase();
}

export function fmtBytes(b) {
  b = Number(b) || 0;
  if (b >= 1 << 30) return (b / (1 << 30)).toFixed(2) + ' GB';
  if (b >= 1 << 20) return (b / (1 << 20)).toFixed(1) + ' MB';
  if (b >= 1 << 10) return (b / (1 << 10)).toFixed(0) + ' KB';
  return b + ' B';
}

export function fmtTime(t) {
  const sec = Math.max(0, Math.floor(Number(t) || 0));
  const h = Math.floor(sec / 3600);
  const m = Math.floor((sec % 3600) / 60);
  const s = sec % 60;
  const p = (n) => String(n).padStart(2, '0');
  return h > 0 ? `${p(h)}:${p(m)}:${p(s)}` : `${p(m)}:${p(s)}`;
}

export function ymd(d) {
  const p = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

export function todayStr() {
  return ymd(new Date());
}

export function mondayOf(dateStr) {
  const d = new Date(`${dateStr || todayStr()}T00:00:00`);
  if (Number.isNaN(d.getTime())) return mondayOf(todayStr());
  const w = (d.getDay() + 6) % 7; // 0 = 周一
  d.setDate(d.getDate() - w);
  return d;
}

export function addDays(d, n) {
  const x = new Date(d.getTime());
  x.setDate(x.getDate() + n);
  return x;
}

export function shiftDate(dateStr, deltaDays) {
  const d = new Date(`${dateStr || todayStr()}T00:00:00`);
  if (Number.isNaN(d.getTime())) return todayStr();
  d.setDate(d.getDate() + deltaDays);
  return ymd(d);
}

/** 模糊搜索：空格分词，全部命中即匹配；覆盖 课程 / 老师 / 教室 / 学院 / 时段 / 状态 */
export function matchCourse(c, q) {
  const query = (q || '').trim();
  if (!query) return true;
  const hay = norm([
    c.title,
    c.teacher,
    c.room,
    c.college,
    c.quantum,
    c.quantum_time,
    c.status_label,
    c.sub_title,
  ].join(' '));
  return query.split(/\s+/).filter(Boolean).every((w) => hay.includes(norm(w)));
}

export function fileUrl(p, dataDir = 'data') {
  if (!p) return '';
  const clean = String(p).replace(/\\/g, '/');
  const marker = String(dataDir || 'data').replace(/\\/g, '/').replace(/\/$/, '') + '/';
  let rel = clean;
  const idx = clean.indexOf(marker);
  if (idx >= 0) rel = clean.slice(idx + marker.length);
  else if (clean.includes('/data/')) rel = clean.slice(clean.indexOf('/data/') + 6);
  return '/files/' + rel;
}

export async function copyText(text) {
  if (!text) return false;
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // 降级到 execCommand
  }
  try {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    const ok = document.execCommand('copy');
    ta.remove();
    return ok;
  } catch {
    return false;
  }
}

export function courseState(c) {
  return c.state || (c.live ? 'live' : 'ended');
}
