// Abre a tela do programa no navegador com jogos inventados. Uso: node testes/demo.mjs [porta]
import { createServer } from 'node:http';
import { execFileSync } from 'node:child_process';
import { readFile, readdir } from 'node:fs/promises';
import path from 'node:path';

const raiz = path.join(import.meta.dirname, '..'), porta = +(process.argv[2] ?? 9555);
const TIPO = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml' };
const conf = JSON.parse(await readFile(path.join(raiz, 'src-tauri/tauri.conf.json'), 'utf8'));
execFileSync('python', ['-I', 'gera-tela.py'], { cwd: raiz });

async function acha(u) {
  const modelo = u.match(/^\/modelo\/(enpt|jaen|esen)\/(model|lex|vocab)$/);
  if (modelo) {
    const pasta = path.join(raiz, 'recursos/modelos', modelo[1]);
    return path.join(pasta, (await readdir(pasta)).find(n => n.startsWith(modelo[2])));
  }
  const base = path.join(raiz, u.startsWith('/demo/') ? 'testes' : 'web');
  const p = path.join(base, u === '/' ? 'index.html' : decodeURIComponent(u));
  if (!p.startsWith(base + path.sep)) throw new Error('fora da pasta');
  return p;
}
createServer(async (q, r) => {
  try {
    const p = await acha(new URL(q.url, 'http://localhost').pathname);
    let b = await readFile(p);
    if (p.endsWith('index.html')) b = b.toString().replace('src="tela.js"', 'src="demo/programa.js"');
    r.writeHead(200, {
      'content-type': TIPO[path.extname(p)] ?? 'application/octet-stream',
      'cache-control': 'no-store',
      'content-security-policy': conf.app.security.csp,
    });
    r.end(b);
  } catch {
    r.writeHead(404).end();
  }
}).listen(porta, '127.0.0.1', () => console.log(`http://127.0.0.1:${porta}`));
