'use strict'
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict')
const html=fs.readFileSync(path.join(__dirname,'scaled31.html'),'utf8')
const options=[]
const el={page:{add(o){options.push(o.value);this.value??=o.value}},theme:{selectedIndex:0},size:{value:'wide'},mode:{value:'pair'},full:{}}
const stage={firstElementChild:{},lastElementChild:{}},output={}
const document={getElementById:id=>el[id],querySelector:tag=>tag==='main'?stage:output,querySelectorAll:()=>[el.page,el.theme,el.size,el.mode]}
vm.runInNewContext(html.match(/<script>([\s\S]*?)<\/script>/)[1],{document,Option:function(label,value){this.value=value}})
assert.equal(options.length,4)
const check=src=>assert(fs.existsSync(path.join(__dirname,src)),src)
for(const page of options){
 el.page.value=page;el.size.value='wide';el.theme.selectedIndex=0;el.page.onchange()
 assert(!el.mode.disabled,page)
 check(stage.firstElementChild.src)
 for(const mode of ['pair','diff','overlay','native']){
  el.mode.value=mode;el.mode.onchange();assert.equal(stage.className,mode)
 }
 for(const size of ['fixture','wide','125','150','200','minimum'])for(let t=0;t<3;t++){
  el.theme.selectedIndex=t;el.size.value=size;el.size.onchange();check(stage.lastElementChild.src);check(stage.firstElementChild.src);assert(!el.mode.disabled);assert.equal(path.basename(stage.firstElementChild.src),path.basename(stage.lastElementChild.src))
  assert.equal(el.full.href,stage.lastElementChild.src)
 }
}
console.log('Viewer logic verified for 72 additional reference pairs and four modes')









