import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {spawnSync} from 'node:child_process';
const le=f=>fs.readFileSync(new URL('../web/'+f,import.meta.url),'utf8');
test('motor.js carrega e entrega o que a tela usa',async()=>{
  const m=await import('../web/motor.js');
  for(const n of le('tela.js').match(/\{ ([^}]+) \} from '\.\/motor/)[1].split(', '))assert.ok(n in m,n)
});
test('tela.js não tem erro de escrita',()=>{
  const r=spawnSync(process.execPath,['--input-type=module','--check'],{input:le('tela.js'),encoding:'utf8'});
  assert.equal(r.status,0,r.stderr)
});
test('todo elemento que a tela procura existe',()=>{
  const h=le('index.html');
  for(const [,i] of le('tela.js').matchAll(/\$\('#([\w-]+)/g))assert.ok(h.includes(`id="${i}"`)||/^(p-|aba-)$/.test(i),i)
});
