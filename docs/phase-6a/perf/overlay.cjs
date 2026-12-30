'use strict'
// Isolated renderer reference. The desktop main process normally only sends false.
const {app}=require('electron')
const fs=require('node:fs'), path=require('node:path'), assert=require('node:assert/strict')
const profile=fs.mkdtempSync(path.join(app.getPath('temp'),'jarvis-overlay-'))
for(const key of ['userData','sessionData']) app.setPath(key,profile)
const timeout=setTimeout(()=>app.exit(2),45000)
app.once('browser-window-created',(_,win)=>{
  const wc=win.webContents
  wc.setBackgroundThrottling(false)
  wc.session.webRequest.onBeforeRequest({urls:['http://*/*','https://*/*']},(_,cb)=>cb({cancel:true}))
  wc.once('did-finish-load',()=>capture(win).then(()=>{
    clearTimeout(timeout)
    win.close()
  }).catch(e=>{console.error(e);app.exit(1)}))
})
require('../../../apps/desktop/electron/main.cjs')
async function capture(win){
  const wc=win.webContents
  assert(wc.getURL().startsWith('file:'))
  const wait=ms=>new Promise(resolve=>setTimeout(resolve,ms))
  win.unmaximize()
  win.setMinimumSize(1,1)
  win.setContentSize(368,64)
  for(let i=0;i<40;i++){
    wc.send('overlay-mode',true)
    await wait(250)
    if(await wc.executeJavaScript('Array.from(document.querySelectorAll("[title]"),e=>e.title).includes("Toggle Camera")')) break
  }
  await wait(600)
  const titles=await wc.executeJavaScript('Array.from(document.querySelectorAll("[title]"),e=>e.title)')
  assert(titles.includes('Toggle Camera') && titles.includes('Toggle Screen'))
  const image=await wc.capturePage()
  assert.deepEqual(image.getSize(),{width:368,height:64})
  fs.writeFileSync(path.join(__dirname,'electron-overlay.png'),image.toPNG(),{flag:'wx'})
  console.log(image.getSize(),titles)
}
