'use strict'
// Use disposable synthetic profiles only. No access to a default browser profile.
const {app}=require('electron')
const fs=require('node:fs'), path=require('node:path'), assert=require('node:assert/strict')
const trial=process.env.JARVIS_TRIAL
const mode=process.env.JARVIS_STEP
assert(/^[a-z0-9-]+$/.test(trial))
assert(['record','rollback','exported'].includes(mode))
const root=path.join(__dirname,trial)
const folder=path.join(app.getPath('temp'),'jarvis-synthetic-'+trial+(mode==='exported'?'-return':'-baseline'))
if(mode!=='rollback'){
 fs.mkdirSync(folder)
 fs.writeFileSync(path.join(folder,'fixture-only'),root,{flag:'wx'})
}
assert.equal(fs.readFileSync(path.join(folder,'fixture-only'),'utf8'),root)
app.setPath('userData',folder)
app.setPath('sessionData',folder)
const seed=JSON.parse(fs.readFileSync(path.join(root,mode==='exported'?'export.json':'input.json'),'utf8'))
assert.equal(seed.storage.jarvis_user_name,'Fixture Δ')
if(mode!=='rollback')fs.writeFileSync(path.join(folder,'window-state.json'),JSON.stringify(seed.windowState),{flag:'wx'})
const wait=ms=>new Promise(r=>setTimeout(r,ms))
const timeout=setTimeout(()=>app.exit(2),45000)
app.once('browser-window-created',(_,win)=>{
 const wc=win.webContents
 wc.setBackgroundThrottling(false)
 wc.session.webRequest.onBeforeRequest({urls:['http://*/*','https://*/*']},(_,cb)=>cb({cancel:true}))
 wc.once('did-finish-load',()=>run(win).then(()=>{clearTimeout(timeout);win.close()}).catch(e=>{console.error(e);app.exit(1)}))
})
require('../../apps/desktop/electron/main.cjs')
async function run(win){
 const wc=win.webContents
 const js=code=>wc.executeJavaScript(code)
 assert(wc.getURL().startsWith('file:'))
 const keys=['jarvis-settings-storage','jarvis-workspace-storage','jarvis_user_name','jarvis_adb_ip','jarvis_adb_port']
 if(mode!=='rollback'){
  for(const k of keys)await js('localStorage.setItem('+JSON.stringify(k)+','+JSON.stringify(seed.storage[k])+')')
  const loaded=new Promise(r=>wc.once('did-finish-load',r))
  wc.reload()
  await loaded
 }
 const retry=async fn=>{
  for(let i=0;i<100;i++){if(await fn())return;await wait(150)}
  throw Error('Electron fixture view timed out')
 }
 const button="Array.from(document.querySelectorAll('button')).find(b=>b.textContent.trim().toUpperCase()==='CHAT')"
 await retry(()=>js("!!("+button+")"))
 // Allow startup route restoration to finish before navigating.
 await wait(1200)
 await js("("+button+").click()")
 const expected=JSON.parse(seed.storage[keys[1]]).state
 const title=expected.activeMode==='code'?'CODE MODE':'COWORK MODE'
 await retry(()=>js("document.body.innerText.toUpperCase().includes("+JSON.stringify(title)+")"))
 await wait(600)
 for(const k of keys)assert(await js('localStorage.getItem('+JSON.stringify(k)+') === '+JSON.stringify(seed.storage[k])),k)
 const windowState={...win.getNormalBounds(),isMaximized:win.isMaximized()}
 assert.equal(windowState.width,seed.windowState.width)
 assert.equal(windowState.height,seed.windowState.height)
 const settings=JSON.parse(seed.storage[keys[0]]).state
 const theme=await js("getComputedStyle(document.documentElement).getPropertyValue('--theme-primary').trim()")
 assert.equal(theme.toLowerCase(),settings.theme.primaryColor.toLowerCase())
 const visible=await js("Array.from(document.querySelectorAll('button')).map(b=>b.textContent.trim())")
 for(const tab of settings.hiddenTabs)assert(!visible.includes(tab))
 fs.writeFileSync(path.join(root,mode+'.json'),JSON.stringify({version:1,storage:seed.storage,windowState},null,2),{flag:'wx'})
 fs.writeFileSync(path.join(root,mode+'.png'),(await win.capturePage()).toPNG(),{flag:'wx'})
 console.log(mode,title,'5 keys, window size, theme and hidden tabs verified')
}


