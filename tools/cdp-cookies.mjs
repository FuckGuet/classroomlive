// 列出 Chrome CDP 中 guet 域 cookie（用于确认登录态/chinamcloud 头来源）
(async () => {
  const v = await fetch('http://127.0.0.1:9333/json/version').then(r => r.json());
  const ws = new WebSocket(v.webSocketDebuggerUrl);
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
  ws.send(JSON.stringify({ id: 1, method: 'Storage.getCookies', params: {} }));
  ws.onmessage = (e) => {
    const j = JSON.parse(e.data);
    if (j.id !== 1) return;
    const cookies = (j.result && j.result.cookies) || [];
    for (const c of cookies) {
      if (!String(c.domain).includes('guet')) continue;
      const v2 = String(c.value || '');
      const short = v2.length > 80 ? v2.slice(0, 40) + '…(' + v2.length + ')' : v2;
      console.log([c.domain, c.name, short].join('\t'));
    }
    process.exit(0);
  };
  setTimeout(() => process.exit(1), 8000);
})();
