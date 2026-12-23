// 通过 CDP 向浏览器注入/删除 classroom 域的 _token cookie（仅用于验证抓取链路）
const mode = process.argv[2] || 'set';
(async () => {
  const v = await fetch('http://127.0.0.1:9333/json/version').then(r => r.json());
  const ws = new WebSocket(v.webSocketDebuggerUrl);
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
  let msg;
  if (mode === 'set') {
    const raw = '{i:0;s:6:"_token";i:0;s:80:"eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ0ZXN0IiwibmFtZSI6Iua1i+ivlSJ9.c2lnbmF0dXJl";}';
    msg = { id: 1, method: 'Storage.setCookies', params: { cookies: [{ name: '_token', value: encodeURIComponent(raw), domain: 'classroom.guet.edu.cn', path: '/', secure: true, httpOnly: false }] } };
  } else {
    msg = { id: 1, method: 'Storage.deleteCookies', params: { name: '_token', domain: 'classroom.guet.edu.cn', path: '/' } };
  }
  ws.send(JSON.stringify(msg));
  ws.onmessage = (e) => { console.log('RESP', e.data); process.exit(0); };
  setTimeout(() => process.exit(1), 5000);
})();
