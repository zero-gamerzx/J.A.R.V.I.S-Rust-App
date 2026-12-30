const {app,screen}=require('electron')
const fs=require('node:fs'), path=require('node:path'), os=require('node:os')
app.setPath('userData',fs.mkdtempSync(path.join(os.tmpdir(),'jarvis-reference-')))
const extras=process.argv.includes('--extras')
const output=path.join(__dirname,extras?'extras':process.argv.includes('--repeat')?'repeat':'reference')
fs.mkdirSync(output,{recursive:true})
const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms))
app.once('browser-window-created',(_,win)=>{
  win.webContents.once('did-finish-load',()=>run(win).then(()=>app.quit()).catch(e=>{console.error(e);app.exit(1)}))
})
require('../../apps/desktop/electron/main.cjs')
async function run(win){
  const js=code=>win.webContents.executeJavaScript(code)
  const write=(name,data)=>fs.writeFileSync(path.join(output,name),data)
  const info={electron:process.versions.electron,display:screen.getPrimaryDisplay().size,scale:screen.getPrimaryDisplay().scaleFactor,states:{},missing:[]}
  async function snap(name,wait=1450){
    await sleep(wait)
    info.states[name]=await js(`(()=>{
      const buttons=[...document.querySelectorAll('button')].filter(b=>b.offsetWidth)
      const style=b=>{const s=getComputedStyle(b);return [s.font,s.padding,s.color,s.backgroundColor,s.borderRadius]}
      return {size:[innerWidth,innerHeight],text:document.body.innerText.slice(0,550),
        buttons:buttons.map(b=>[b.textContent.trim()||b.title||b.ariaLabel,Math.round(b.getBoundingClientRect().x),b.offsetWidth]),
        styles:[...new Set(buttons.map(b=>style(b).join('|')))],canvas:[...document.querySelectorAll('canvas')].map(c=>[c.width,c.height])}
    })()`)
    write(name+'.png',(await win.capturePage()).toPNG())
    write('inventory.json',JSON.stringify(info,null,2))
  }
  async function click(label){
    const ok=await js(`(()=>{const b=[...document.querySelectorAll('button')].find(b=>(b.textContent.trim()||b.title).toUpperCase()===${JSON.stringify(label.toUpperCase())});if(b){b.click();return true}return false})()`)
    if(!ok)info.missing.push(label)
    return ok
  }
  win.show(); win.focus(); win.setAlwaysOnTop(true)
  if(extras){
    win.webContents.session.webRequest.onBeforeRequest({urls:['https://*/*','http://*/*']},(_,cb)=>cb({cancel:true}))
    win.setSize(1280,800)
    await sleep(4500)
    const event=(name,detail)=>js(`window.dispatchEvent(new CustomEvent('${name}',{detail:${JSON.stringify(detail)}}))`)
    const start=Date.now()
    info.motionMs=[]
    await event('jarvis-state',{state:'THINKING'})
    for(let i=0;i<8;i++){
      await sleep(90)
      const frame=await win.capturePage()
      info.motionMs.push(Date.now()-start)
      write('motion-'+i+'.png',frame.toPNG())
    }
    for(const label of ['NOTES','Create Manual Note','PHONE','NEW DEVICE','TASK MANAGER']){
      if(await click(label))await snap(label.replaceAll(' ','-'))
    }
    for(const label of ['Performance','Startup Apps','Users','Details','Services']){
      await js(`[...document.querySelectorAll('span,div')].reverse().find(e=>e.textContent.trim()==='${label}')?.click()`)
      await snap(label.replace(' ','-'))
    }
    await click('TERMINAL')
    await sleep(950)
    await js("document.querySelector('div.h-7.w-6.cursor-pointer')?.click()")
    await snap('terminal-menu')
    await click('DASHBOARD')
    await sleep(1200)
    await click('Focus')
    await snap('focus')
    await js("window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}))")
    await sleep(900)
    await js("document.querySelector('div.bottom-10 button')?.click()")
    await snap('vision')
    for(const [name,detail] of [
      ['show-weather',{city:'Example',country:'IN',temperature:25,humidity:65,windSpeed:8,isDay:true,condition:'Clear'}],
      ['show-stock',{symbol1:'DEMO',currency:'INR',currentPrice1:105,isPositive1:true,percentChange1:5,chartData:[100,97,103,105].map((price1,i)=>({price1,time:String(i)}))}],
      ['show-emails',{emails:[{id:'1',from:'Example <demo@example.invalid>',subject:'Synthetic reference',preview:'Layout sample',date:'2026-01-01T12:00:00Z',body:'Fixture',attachments:[]}]}],
      ['image-gen',{loading:true,prompt:'Reference image'}],
      ['wormhole-opened',{url:'https://example.invalid/'}],
      ['map-update',{lat:1,lng:1,name:'Example'}]
    ]){
      await win.loadFile(path.resolve(__dirname,'../../dist/index.html'))
      await sleep(1500)
      await event(name,detail)
      await snap(name,1200)
      if(name==='image-gen'){
        await event(name,{error:true,errorMessage:'Offline fixture',prompt:'Reference image'})
        await snap('image-error')
      }
    }
    return
  }
  await snap('default',5500)
  win.setSize(400,620)
  await snap('minimum')
  win.maximize()
  await snap('dashboard',3000)
  info.graphics=app.getGPUFeatureStatus()
  info.visibility=await js('document.visibilityState')
  if(!process.argv.includes('--screens')){
  app.getAppMetrics()
  const metrics=[]
  const timer=setInterval(()=>metrics.push(app.getAppMetrics().map(p=>[p.pid,p.type,p.cpu.percentCPUUsage,p.memory.workingSetSize])),1000)
  write('pids.txt',app.getAppMetrics().map(p=>p.pid).join('\n'))
  const times=await js(`new Promise(resolve=>{const t=[];setTimeout(()=>resolve(t),20000);function tick(x){t.push(x);if(x-t[0]>=15000)resolve(t);else requestAnimationFrame(tick)}requestAnimationFrame(tick)})`)
  clearInterval(timer)
  write('metrics.json',JSON.stringify({times,metrics}))
  }
  win.webContents.setBackgroundThrottling(false)
  win.setAlwaysOnTop(false)
  for(const key of '234567890-1'){
    await js(`window.dispatchEvent(new KeyboardEvent('keydown',{key:'${key}'}))`)
    await snap('mode-'+(key==='-'?'alert':key),650)
  }
  for(const tab of ['CHAT','MODULES','TASK MANAGER','Apps','NOTES','GALLERY','TERMINAL','PHONE','SETTINGS']){
    if(await click(tab))await snap(tab.toLowerCase().replace(' ','-'))
    if(tab==='CHAT')for(const mode of ['Code Workspace','Cowork','Normal Chat'])if(await click(mode))await snap(mode.replace(' ','-'))
    if(tab==='MODULES')for(const mod of ['Text-to-Speech','Speech-to-Text','Translator','Digital Documentation']){
      if(await js(`(()=>{const b=[...document.querySelectorAll('button')].find(b=>b.textContent.includes('${mod}'));if(b){b.click();return true}return false})()`))await snap(mod.replace(' ','-'))
    }
  }
  for(const label of ['GENERAL','AI PARAMETERS','BEHAVIORS','API KEYS','PERMISSIONS','SECURITY','ABOUT','APPEARANCE']){
    if(await click(label))await snap('settings-'+label.toLowerCase().replace(' ','-'))
  }
  for(const theme of ['Sarvam AI','Midnight Frost','JARVIS Matrix']){
    if(await js(`(()=>{const h=[...document.querySelectorAll('h4')].find(h=>h.textContent.trim()==='${theme}');if(!h)return false;h.click();return true})()`)){
      await sleep(400)
      await click('DASHBOARD')
      await snap(theme.replace(' ','-'),1400)
      await click('SETTINGS')
      await sleep(1450)
      await click('APPEARANCE')
      await sleep(1450)
    }
  }
  await snap('end')
}






