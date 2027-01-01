// Conversa com o TraduTool aberto em modo de teste. Usado por previa.mjs e prova-tela.mjs.
// Para abrir assim: WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<porta livre> TraduTool.exe
import fs from 'node:fs';
import path from 'node:path';

const WEB = path.join(import.meta.dirname, '..', 'web');
const TIPOS = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml' };
const ATALHOS = `
  const q = s => document.querySelector(s), qa = s => [...document.querySelectorAll(s)];
  const T = window.__TAURI__?.core.invoke, d = t => new Promise(r => setTimeout(r, t));`;

export const espera = ms => new Promise(r => setTimeout(r, ms));

/** So aceita a pagina do TraduTool (ou a de `dono`, no jogo): a porta pode ser de outro programa aberto no PC. */
export async function conecta(porta, dono = /^https?:\/\/tauri\.localhost\//) {
  const paginas = await (await fetch(`http://127.0.0.1:${porta}/json`)).json();
  const pagina = paginas.find(x => x.type === 'page' && dono.test(x.url));
  if (!pagina) throw new Error(`A porta ${porta} é de outro programa. Use uma porta livre.`);
  const ws = new WebSocket(pagina.webSocketDebuggerUrl);
  await new Promise(r => { ws.onopen = r; });

  let n = 0;
  const respostas = {}, ouvintes = {}, erros = [];
  const manda = (method, params = {}) => new Promise(r => {
    respostas[++n] = r;
    ws.send(JSON.stringify({ id: n, method, params }));
  });
  ws.onmessage = m => {
    const d = JSON.parse(m.data);
    if (d.id) respostas[d.id]?.(d.result ?? d.error);
    else ouvintes[d.method]?.(d.params);
  };
  ouvintes['Runtime.exceptionThrown'] = p => erros.push(p.exceptionDetails.exception?.description ?? p.exceptionDetails.text);
  ouvintes['Log.entryAdded'] = p => { if (p.entry.level === 'error') erros.push(p.entry.text); };
  await manda('Runtime.enable');
  await manda('Log.enable');

  /** Roda codigo na pagina. Use `return` para receber o valor. */
  async function roda(codigo) {
    const expression = `(async () => {${ATALHOS}\n${codigo}\n})()`;
    const r = await manda('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) erros.push(r.exceptionDetails.exception.description);
    return r.result?.value;
  }
  async function foto(arquivo) {
    fs.writeFileSync(arquivo, Buffer.from((await manda('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
  }
  async function tecla(key, windowsVirtualKeyCode) {
    for (const type of ['rawKeyDown', 'keyUp']) await manda('Input.dispatchKeyEvent', { type, key, code: key, windowsVirtualKeyCode });
    await espera(150);
  }
  const tamanho = (width, height) => width
    ? manda('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
    : manda('Emulation.clearDeviceMetricsOverride');

  /** Troca a tela compilada pelos arquivos da pasta web/, sem compilar. Devolve os arquivos que serviu. */
  async function usaPastaWeb() {
    const servidos = [];
    ouvintes['Fetch.requestPaused'] = async ({ requestId, request }) => {
      const nome = decodeURIComponent(new URL(request.url).pathname).slice(1) || 'index.html';
      const arquivo = path.join(WEB, nome), tipo = TIPOS[path.extname(nome)];
      if (!tipo || !arquivo.startsWith(WEB) || !fs.existsSync(arquivo)) return manda('Fetch.continueRequest', { requestId });
      servidos.push(nome);
      const responseHeaders = [{ name: 'Content-Type', value: tipo + '; charset=utf-8' }, { name: 'Cache-Control', value: 'no-store' }];
      return manda(
        'Fetch.fulfillRequest',
        { requestId, responseCode: 200, responseHeaders, body: fs.readFileSync(arquivo).toString('base64') }
      );
    };
    await manda('Network.enable');
    await manda('Network.setCacheDisabled', { cacheDisabled: true });
    await manda('Fetch.enable', { patterns: [{ urlPattern: '*://tauri.localhost/*' }] });
    await manda('Page.reload', { ignoreCache: true });
    await espera(2500);
    return servidos;
  }
  return { roda, foto, tecla, tamanho, usaPastaWeb, erros, fecha: () => ws.close() };
}
