'use strict';
const $ = id => document.getElementById(id);
const sets = new Map([
  ['recovery', {name:'Rebound', prices:[100,110,88,99,105]}],
  ['quiet', {name:'Steady climb', prices:[100,101,103,104,105]}],
  ['shock', {name:'Stress test', prices:[100,103,105,104,106,108,107,110,106,95,85,80,78,83,81,86,92,94,96,95,99,101,99,103,105]}]
]);
let engine, current='recovery', prices=[], report='';
const encoder=new TextEncoder(), decoder=new TextDecoder();
function analyze(values) {
  const rows=values.map((v,i)=>String(i+1).padStart(4,'0')+'='+v).join(' ');
  const bytes=encoder.encode(rows);
  const ptr=engine.prepare(bytes.length);
  if (!ptr) throw Error('Price series is too long.');
  new Uint8Array(engine.memory.buffer,ptr,bytes.length).set(bytes);
  const start=engine.run(), size=engine.size();
  const log=decoder.decode(new Uint8Array(engine.memory.buffer,start,size));
  const match=log.match(/return ([-.\d]+)%, maximum drawdown ([-.\d]+)% \((\d+) to (\d+)\)/);
  if (!match) throw Error('Could not measure this series. Check your inputs.');
  return {log, gain:+match[1], loss:+match[2], peak:+match[3]-1, trough:+match[4]-1,
    volatility:log.match(/volatility ([\d.]+)%/)?.[1]};
}
function pct(n) {return (n>0?'+':n<0?'−':'')+Math.abs(n).toFixed(2)+'%'}
function number(n) {return Number(n.toPrecision(6)).toString()}
function chart({peak,trough}) {
  const w=Math.max(250,$('graph').clientWidth), h=w<450?208:245;
  const bottom=h-30, a=Math.min(...prices),b=Math.max(...prices);
  const x=i=>13+i*(w-26)/(prices.length-1);
  const y=v=>a===b?bottom/2+12:34+(b-v)/(b-a)*(bottom-46);
  const coords=i=>x(i)+','+y(prices[i]);
  const path='M'+prices.map((_,i)=>coords(i)).join(' L');
  let svg='<svg role="img" aria-label="Closing prices by day. The largest drawdown is highlighted in coral." viewBox="0 0 '+w+' '+h+'"><defs><linearGradient id="green" x2="0" y2="1"><stop stop-color="#bbfa79" stop-opacity=".23"/><stop offset="1" stop-color="#bbfa79" stop-opacity="0"/></linearGradient></defs>';
  for(let j=0;j<5;j++)svg+='<path stroke="#35514b" stroke-dasharray="3 5" d="M0 '+(34+j*(bottom-46)/4)+'h'+w+'"/>';
  svg+='<path d="'+path+' L'+x(prices.length-1)+','+bottom+' L13,'+bottom+'Z" fill="url(#green)"/>';
  svg+='<path fill="none" stroke="#bcfa79" stroke-linejoin="round" stroke-width="3" d="'+path+'"/>';
  if(trough>peak)svg+='<path fill="none" stroke="#ffa083" stroke-linejoin="round" stroke-width="3" d="M'+prices.slice(peak,trough+1).map((_,j)=>coords(peak+j)).join(' L')+'"/>';
  const dense=prices.length>7, shown=[];
  for(const i of new Set([peak,trough,0,prices.length-1,...(dense?[]:prices.map((_,i)=>i))])){
    const px=x(i),py=y(prices[i]),value=number(prices[i]);
    const left=Math.min(w-value.length*8-4,Math.max(2,px-value.length*4));
    const overlaps=shown.some(r=>Math.abs(r.y-py)<21 && left<r.end && left+value.length*8>r.start);
    svg+='<circle cx="'+px+'" cy="'+py+'" r="5" stroke="#0c2422" stroke-width="2" fill="'+(i===trough&&i!==peak?'#ffa083':'#bcfa79')+'"><title>Day '+(i+1)+' · '+value+'</title></circle>';
    if(!overlaps){
      shown.push({y:py,start:left-4,end:left+value.length*8+4});
      svg+='<text x="'+left+'" y="'+(py-13)+'" font-family="Plex,monospace" font-size="13" fill="#f4f9ee">'+value+'</text>';
    }
  }
  const ticks=dense?[0,Math.floor((prices.length-1)/2),prices.length-1]:prices.map((_,i)=>i);
  for(const i of ticks) svg+='<text text-anchor="'+(i===0?'start':i===prices.length-1?'end':'middle')+'" x="'+x(i)+'" y="'+(h-9)+'" font-family="Plex,monospace" font-size="11" fill="#afcbc2">D'+(i+1)+'</text>';
  $('graph').innerHTML=svg+'</svg>';
}
function update() {
  const result=analyze(prices),{gain,loss,peak,trough,volatility,log}=result;
  const demo=sets.get(current);
  $('series').textContent=demo?.name||'Your prices';
  $('tag').textContent=(demo?'Synthetic':'Local')+' · '+prices.length+' closes';
  $('gain').textContent=pct(gain);
  $('gain').style.color=gain<0?'var(--orange)':'var(--lime)';
  $('loss').textContent=pct(loss);
  $('vol').textContent=volatility?volatility+'%':'—';
  $('value').textContent=$('low').value;
  $('tuner').hidden=!demo;
  $('local').hidden=!!demo;
  $('share').hidden=!demo;
  $('save').disabled=$('share').disabled=false;
  $('status').textContent='';
  $('quant').textContent='From '+number(prices[0])+' to '+number(prices.at(-1))+' over '+(prices.length-1)+' intervals, the total return was '+pct(gain)+'.';
  $('risk').textContent=peak===trough?'No close fell below a previous peak. Maximum drawdown was zero.':'From day '+(peak+1)+' to day '+(trough+1)+', the price fell from '+number(prices[peak])+' to '+number(prices[trough])+'. That was the largest decline from a prior peak.';
  const conclusion=peak===trough?'Every close matched or exceeded the one before it.':prices.at(-1)>=prices[peak]?'The price recovered to its prior peak or higher by the last close.':'The last close was still below the peak of '+number(prices[peak])+'.';
  $('lead').textContent=conclusion+' '+(volatility?'Annualized volatility was '+volatility+'%.':'Volatility needs at least 20 daily returns.');
  $('log').textContent=log;
  $('prices').textContent=prices.join(', ');
  report=['# TradingAgents in Rattle', $('series').textContent+' · '+$('tag').textContent, ...['quant','risk','lead'].map(id=>$(id).textContent),'## Engine trace',log,'## Daily closes',prices.join(', '),'Scripted research demo · https://henryzhangpku.github.io/tradingagents-rattle-demo/'].join('\n\n');
  chart(result);
}
function choose(key,custom,day) {
  current=key;
  prices=custom||[...sets.get(key).prices];
  for(const btn of document.querySelectorAll('[data-set]'))btn.setAttribute('aria-pressed',String(btn.dataset.set===key));
  if(!custom){
    $('low').value=day??prices[2];
    prices[2]=+$('low').value;
  }
  update();
}
function loadLink(){
  const q=new URLSearchParams(location.hash.slice(1));
  const day=Number(q.get('day3'));
  choose(sets.has(q.get('case'))?q.get('case'):'recovery',null,Number.isInteger(day)&&day>=45&&day<=110?day:null);
}
async function init(){
  const response=await fetch('research.wasm');
  if(!response.ok)throw Error('Engine unavailable');
  const {instance}=await WebAssembly.instantiate(await response.arrayBuffer());
  engine=instance.exports;
  loadLink();
  window.addEventListener('hashchange',()=>{if(location.hash.startsWith('#case='))loadLink()});
  for(const btn of document.querySelectorAll('[data-set]'))btn.onclick=()=>choose(btn.dataset.set);
  $('low').oninput=()=>{prices[2]=Number($('low').value);update()};
  $('reset').onclick=()=>choose(current);
  $('open').onclick=()=>{$('validation').textContent='';$('dialog').showModal();$('input').focus()};
  $('close').onclick=()=>$('dialog').close();
  $('form').onsubmit=e=>{
    e.preventDefault();
    const tokens=$('input').value.trim().split(/[,\s]+/);
    const values=tokens.map(Number);
    if(values.length<2||values.length>2000||values.some((v,i)=>!/^\d*\.?\d+$/.test(tokens[i])||v<0.000001||v>1e9)){
      $('validation').textContent='Enter 2–2,000 prices between 0.000001 and 1 billion, using a period for decimals.';return;
    }
    choose('custom',values);
    $('dialog').close();
  };
  $('save').onclick=()=>{
    const a=document.createElement('a');
    a.href=URL.createObjectURL(new Blob([report],{type:'text/markdown'}));
    a.download='tradingagents-'+current+'.md';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
  };
  $('share').onclick=async()=>{
    if(!sets.has(current))return;
    const url=location.href.split('#')[0]+'#case='+current+'&day3='+prices[2];
    try{await navigator.clipboard.writeText(url);$('status').textContent='Scenario link copied.'}
    catch{$('status').textContent=url}
  };
  window.addEventListener('resize',()=>chart(analyze(prices)));
}
init().catch(()=>{$('error').textContent='The local engine could not start. Refresh the page in a browser with WebAssembly enabled.'});
