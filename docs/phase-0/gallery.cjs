const fs=require('node:fs')
process.chdir(__dirname)
const load=dir=>JSON.parse(fs.readFileSync(dir+'/inventory.json'))
const first=load('reference'), extra=load('extras')
const card=(dir,key,title=key)=>`<a href="${dir}/${key}.png"><img loading="lazy" src="${dir}/${key}.png" alt="${title}"><span>${title.replaceAll('-',' ')}</span></a>`
let html=`<!doctype html><meta charset="utf-8"><title>J.A.R.V.I.S. · Electron reference</title>
<style>body{background:#081111;color:#edf9f6;font:16px system-ui;margin:4vw}h1{font-size:clamp(26px,4vw,58px);margin:0}p{color:#afc6bd}h2{margin-top:48px;color:#60e3ba}section{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,370px),1fr));gap:18px}a{color:inherit;text-decoration:none;background:#122020;border:1px solid #26423a;border-radius:10px;overflow:hidden}a:hover,a:focus{border-color:#60e3ba}img{display:block;width:100%;aspect-ratio:1.85;object-fit:contain;background:black}span{display:block;padding:12px;text-transform:capitalize}</style>
<h1>J.A.R.V.I.S. / Phase 0</h1><p>Electron ${first.electron} · Windows 11 · 100% scaling · Select a capture for the original PNG.</p>`
function group(title,cards){html+='<h2>'+title+'</h2><section>'+cards.join('')+'</section>'}
const modes=['Executing tool','Idle','Listening','Thinking','Speaking','Web search','Deep research','Coding','Vision scan','Memory sync']
group('Window sizes',['dashboard','default','minimum'].map(k=>card('reference',k,k+' · '+first.states[k].size.join(' × '))))
group('Core states',modes.map((m,i)=>card('reference','mode-'+i,m)).concat(card('reference','mode-alert','Alert')))
group('Screens and themes',Object.keys(first.states).slice(14,-1).map(k=>card('reference',k)))
group('Interactions and offline fixtures',Object.keys(extra.states).map(k=>card('extras',k)))
group('Thinking transition · capture times',extra.motionMs.map((t,i)=>card('extras','motion-'+i,t+' ms')))
fs.writeFileSync('index.html',html)
