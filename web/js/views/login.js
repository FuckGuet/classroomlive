'use strict';

import { $, api } from '../api.js';
import { state } from '../state.js';
import { toast, setMsg } from '../ui.js';

export function initLoginView(onSuccess) {
  // 二级方式 Tab（CAS 密码 / JWT 导入）
  document.querySelectorAll('#loginTabs button').forEach((btn) => {
    btn.onclick = () => {
      const tab = btn.dataset.loginTab;
      document.querySelectorAll('#loginTabs button').forEach((b) => b.classList.toggle('active', b === btn));
      document.querySelectorAll('.login-panel').forEach((p) => p.classList.toggle('hidden', p.dataset.loginPanel !== tab));
    };
  });

  // 浏览器自动取票登录
  $('btnBrowserLogin').onclick = async () => {
    const bm = $('browserMsg');
    setMsg(bm, '正在启动登录浏览器…', 'info');
    try {
      await api('/api/login/browser', { method: 'POST' });
      setMsg(bm, '已打开浏览器窗口：请完成登录与多因子验证，后端将自动读取凭据…', 'info');
      startBrowserPolling(bm, onSuccess);
    } catch (e) {
      setMsg(bm, '打开浏览器失败：' + e.message, 'err');
    }
  };
  $('btnStopBrowserPoll').onclick = () => {
    stopBrowserPolling();
    setMsg($('browserMsg'), '已停止检测，可重新点击「浏览器登录」或使用下方其他方式。', 'info');
  };

  // CAS 账号密码登录
  const doPwdLogin = async () => {
    const username = $('username').value.trim();
    const password = $('password').value;
    if (!username || !password) return setMsg($('loginMsg'), '请输入学号/工号与密码', 'err');
    setMsg($('loginMsg'), '登录中…（正在经过统一身份认证跳转）', 'info');
    $('btnLogin').disabled = true;
    try {
      const r = await api('/api/login', {
        method: 'POST',
        body: JSON.stringify({ username, password, save: $('saveCred').checked }),
      });
      setMsg($('loginMsg'), '登录成功 ' + (r.jwt || ''), 'ok');
      toast('登录成功', 'ok');
      await onSuccess();
    } catch (e) {
      setMsg($('loginMsg'), '登录失败：' + e.message, 'err');
    } finally {
      $('btnLogin').disabled = false;
    }
  };
  $('btnLogin').onclick = doPwdLogin;
  $('password').addEventListener('keydown', (e) => { if (e.key === 'Enter') doPwdLogin(); });
  $('username').addEventListener('keydown', (e) => { if (e.key === 'Enter') $('password').focus(); });

  // 手动导入 JWT
  $('btnToken').onclick = async () => {
    const jwt = $('tokenInput').value.trim();
    if (!jwt) return setMsg($('tokenMsg'), '请粘贴 _token 或 JWT', 'err');
    $('btnToken').disabled = true;
    try {
      await api('/api/login/token', { method: 'POST', body: JSON.stringify({ jwt }) });
      setMsg($('tokenMsg'), '导入成功，正在进入…', 'ok');
      toast('JWT 导入成功', 'ok');
      await onSuccess();
    } catch (e) {
      setMsg($('tokenMsg'), '导入失败：' + e.message, 'err');
    } finally {
      $('btnToken').disabled = false;
    }
  };
}

function startBrowserPolling(bm, onSuccess) {
  if (state.browserPolling) return;
  state.browserPolling = true;
  $('btnStopBrowserPoll').classList.remove('hidden');
  let tries = 0;

  const tick = async () => {
    if (!state.browserPolling) return;
    tries++;
    if (tries > 120) {
      stopBrowserPolling();
      setMsg(bm, '检测超时，请确认浏览器内已完成登录，或改用手动导入 JWT。', 'err');
      return;
    }
    try {
      const r = await api('/api/login/browser/status');
      if (r.logged_in) {
        stopBrowserPolling();
        setMsg(bm, '登录成功，正在进入工作台…', 'ok');
        toast('浏览器自动登录成功', 'ok');
        await onSuccess();
        return;
      }
      if (r.note) setMsg(bm, r.note + '（等待验证…）', 'info');
    } catch { /* keep polling */ }
    state.browserPollTimer = setTimeout(tick, 2000);
  };
  state.browserPollTimer = setTimeout(tick, 1800);
}

export function stopBrowserPolling() {
  state.browserPolling = false;
  if (state.browserPollTimer) {
    clearTimeout(state.browserPollTimer);
    state.browserPollTimer = null;
  }
  const btn = $('btnStopBrowserPoll');
  if (btn) btn.classList.add('hidden');
}
