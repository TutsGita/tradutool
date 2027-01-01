// Mostra a tela da pasta web/ dentro do programa ja aberto, SEM compilar. E o jeito de ajustar cor, espaco e texto.
// Uso: node testes/previa.mjs <porta> <foto.png> [largura altura] ["codigo a rodar antes da foto"]
// Limite: o tradutor (motor/translator-worker.js) e a parte em Rust continuam os compilados.
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { conecta, espera } from './janela.mjs';

const [porta, arquivo, ...resto] = process.argv.slice(2);
const medida = /^\d+$/.test(resto[0] ?? '') ? resto.splice(0, 2).map(Number) : null;
const raiz = path.join(import.meta.dirname, '..');

execFileSync('python', ['-I', 'gera-tela.py'], { cwd: raiz });
const j = await conecta(porta);
if (medida) await j.tamanho(...medida);
const servidos = await j.usaPastaWeb();
if (resto[0]) console.log('resposta:', await j.roda(resto[0]));
await espera(600);
await j.foto(arquivo);
if (medida) await j.tamanho();

console.log('da pasta web/:', servidos.join(', ') || 'NADA, a foto e da tela compilada');
console.log(j.erros.length ? 'ERROS: ' + j.erros.join('\n') : 'sem erro na pagina');
j.fecha();
process.exit(servidos.length && !j.erros.length ? 0 : 1);
