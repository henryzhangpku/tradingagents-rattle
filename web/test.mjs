// Run with Node 20+ after web/build.sh, optionally passing the Pages URL.
import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
const local=await readFile(new URL('site/research.wasm',import.meta.url));
if(process.argv[2]){
  const response=await fetch(new URL('research.wasm',process.argv[2]));
  assert.equal(response.status,200);
  assert.equal(response.headers.get('content-type'),'application/wasm');
  assert.ok(local.equals(Buffer.from(await response.arrayBuffer())),'Remote engine differs');
}
const {instance}=await WebAssembly.instantiate(local);
const wasm=instance.exports;
function run(prices){
  const data=Buffer.from(prices.map((p,i)=>String(i+1).padStart(4,'0')+'='+p).join(' '));
  const ptr=wasm.prepare(data.length);
  new Uint8Array(wasm.memory.buffer,ptr,data.length).set(data);
  const output=wasm.run();
  return Buffer.from(wasm.memory.buffer,output,wasm.size()).toString();
}
const rebound=run([100,110,88,99,105]);
assert.match(rebound,/delegation\tquant/);
assert.match(rebound,/delegation\trisk/);
assert.match(rebound,/return 5.00%, maximum drawdown -20.00%/);
assert.match(run([100,101,103,104,105]),/maximum drawdown 0.00%/);
assert.match(run([100,110,55,99,105]),/maximum drawdown -50.00%/);
assert.match(run(Array(2000).fill(1)),/annualized sample volatility 0.00%/);
assert.match(run([0,1]),/error\trisk/);
console.log('Browser engine tests passed.');
