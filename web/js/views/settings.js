'use strict';

import { $, api, esc, copyText } from '../api.js';
import { icon } from '../icons.js';
import { state } from '../state.js';
import { toast, setMsg } from '../ui.js';

export function initSettingsView() {
  $('btnSaveSettings').onclick = saveSettings;
}

export async function loadSettings() {
  try {
    const r = await api('/api/settings');
    const s = r.settings || {};
    state.rawSettings = { ...s };
    $('s_ffmpeg').value = s.ffmpeg_path || '';
    $('s_quality').value = s.quality || 'best';
    $('s_concurrency').value = s.concurrency || 6;
    $('s_asr').value = s.asr_command || '';
    $('s_asr_model').value = s.asr_model || 'base';

    const d = await api('/api/diag');
    state.dataDir = d.data_dir || 'data';

    const diagItems = [
      { label: 'ffmpeg 状态', ok: !!r.ffmpeg_found, value: r.ffmpeg_found ? (r.ffmpeg_path || '已检测到') : '未检测到（将保留 .ts 文件）', copy: r.ffmpeg_path || '' },
      { label: '登录状态', ok: !!d.logged_in, value: d.logged_in ? `已登录 ${state.session.username || ''}`.trim() : '未登录' },
      { label: '本地保存凭据', ok: !!r.has_credentials, value: r.has_credentials ? '已保存' : '未保存' },
      { label: '目标站点', ok: true, value: `${d.origin || ''} · 租户 ${d.tenant || ''}` },
      { label: '数据目录', ok: true, value: d.data_dir || '', copy: d.data_dir || '' },
      { label: '录制目录', ok: true, value: d.recordings || '', copy: d.recordings || '' },
      { label: '回放目录', ok: true, value: d.replays || '', copy: d.replays || '' },
      { label: '转写目录', ok: true, value: d.transcripts || '', copy: d.transcripts || '' },
    ];

    const box = $('diagList');
    box.innerHTML = diagItems.map((it) => `
      <div class="diag-row">
        <div class="diag-lbl"><i class="diag-dot ${it.ok ? 'ok' : 'warn'}"></i><span>${esc(it.label)}</span></div>
        <div class="diag-val">
          <span class="mono" title="${esc(it.value)}">${esc(it.value || '—')}</span>
          ${it.copy ? `<button type="button" class="icon-btn" data-copy-val="${esc(it.copy)}" title="复制">${icon('copy', 'xs')}</button>` : ''}
        </div>
      </div>
    `).join('');
    box.querySelectorAll('[data-copy-val]').forEach((b) => {
      b.onclick = async () => {
        const ok = await copyText(b.dataset.copyVal);
        toast(ok ? '已复制到剪贴板' : '复制失败', ok ? 'ok' : 'err');
      };
    });
  } catch (e) {
    setMsg($('settingsMsg'), '读取设置失败：' + e.message, 'err');
  }
}

async function saveSettings() {
  const base = state.rawSettings || {
    tenant_code: '21',
    forward: 'https://classroom.guet.edu.cn/',
    segment_seconds: 0,
    asr_online: false,
  };
  const payload = {
    ...base,
    ffmpeg_path: $('s_ffmpeg').value.trim(),
    quality: $('s_quality').value,
    concurrency: Math.max(1, Math.min(16, Number($('s_concurrency').value) || 6)),
    asr_command: $('s_asr').value.trim(),
    asr_model: $('s_asr_model').value.trim(),
  };
  $('btnSaveSettings').disabled = true;
  try {
    const r = await api('/api/settings', { method: 'POST', body: JSON.stringify(payload) });
    state.rawSettings = r.settings || payload;
    setMsg($('settingsMsg'), '设置已保存', 'ok');
    toast('设置已保存', 'ok');
    setTimeout(() => setMsg($('settingsMsg'), ''), 2200);
  } catch (e) {
    setMsg($('settingsMsg'), '保存失败：' + e.message, 'err');
  } finally {
    $('btnSaveSettings').disabled = false;
  }
}
