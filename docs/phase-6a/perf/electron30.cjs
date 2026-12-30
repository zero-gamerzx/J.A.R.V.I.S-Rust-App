'use strict'
// Capture the unmodified renderer in a disposable, offline Chromium profile.
const {app,BrowserWindow,ipcMain}=require('electron')
const fs=require('node:fs'), path=require('node:path'), os=require('node:os')
const isolated=fs.mkdtempSync(path.join(os.tmpdir(),'jarvis-phase6a-'))
app.setPath('userData',isolated)
app.setPath('sessionData',isolated)
const root=path.resolve(__dirname,'../../..')
const folder=path.join(__dirname,'electron30')
fs.mkdirSync(folder,{recursive:true})
const sizes={wide:[1920,1032,1],fixture:[1280,800,1],minimum:[400,620,1],125:[1920,1032,1.25],150:[1920,1032,1.5],200:[1920,1032,2]}
const wait=ms=>new Promise(r=>setTimeout(r,ms))
async function run(){
 const win=new BrowserWindow({width:1280,height:800,frame:false,show:false,backgroundColor:'#1a1a2e',webPreferences:{preload:path.join(root,'apps/desktop/electron/preload.cjs'),contextIsolation:true,sandbox:true,backgroundThrottling:false}})
 const wc=win.webContents
 wc.session.webRequest.onBeforeRequest({urls:['https://*/*','http://*/*','ws://*/*','wss://*/*']},(_,cb)=>cb({cancel:true}))
 wc.session.setPermissionRequestHandler((_,__,cb)=>cb(false))
 wc.setWindowOpenHandler(()=>({action:'deny'}))
 ipcMain.handle('window-is-maximized',()=>false)
 win.showInactive();await win.loadFile(path.join(root,'dist/index.html'))
 wc.debugger.attach('1.3')
 const cmd=(method,params)=>wc.debugger.sendCommand(method,params)
 const js=code=>wc.executeJavaScript(code)
 const click=async(label,selector='button',partial=false)=>{
   const ok=await js(`(()=>{const b=[...document.querySelectorAll(${JSON.stringify(selector)})].find(b=>{const t=(b.textContent.trim()||b.title||'').toUpperCase();return t${partial?'.includes('+JSON.stringify(label.toUpperCase())+')':'==='+JSON.stringify(label.toUpperCase())}});if(!b)return false;b.click();return true})()`)
   if(!ok)throw Error('Missing control '+label+' '+await js('document.body.innerText.slice(0,400)'))
   await wait(1450)
 }
 const viewport=async key=>{
   const [width,height,deviceScaleFactor]=sizes[key]
   await cmd('Emulation.setDeviceMetricsOverride',{width,height,deviceScaleFactor,mobile:false})
   await wait(580)
   const actual=await js('[innerWidth,innerHeight,devicePixelRatio]')
   if(String(actual)!==String(sizes[key]))throw Error('Unexpected metrics '+actual)
 }
 const capture=async(theme,page)=>{
   for(const key of ['wide','fixture','minimum','125','150','200']){
     const name=key+'-'+theme+'-'+page+'.png'
     if(fs.existsSync(path.join(folder,name)))continue
     await viewport(key)
     const {data}=await cmd('Page.captureScreenshot',{format:'png',fromSurface:true,captureBeyondViewport:false})
     const buf=Buffer.from(data,'base64')
     const [w,h,z]=sizes[key]
     if(buf.readUInt32BE(16)!==w*z||buf.readUInt32BE(20)!==h*z)throw Error('Capture size mismatch '+name)
     fs.writeFileSync(path.join(folder,name),buf,{flag:'wx'})
     console.log(name)
   }
   await viewport('wide')
 }
 await wait(3500)
 await viewport('wide')
 for(const [i,preset] of ['JARVIS Matrix','Sarvam AI','Midnight Frost'].entries()){
   await click('SETTINGS')
   await click('APPEARANCE')
   await click(preset,'h4')
   await capture(i,'settings-appearance')
   await click('MODULES')
   for(const page of ['Translator','Digital Documentation']){
     await click(page,'button',true)
     await capture(i,page.replace(' ','-'))
   }
   await click('PHONE')
   await click('NEW DEVICE')
   await capture(i,'device')
 }
 win.destroy()
}
app.whenReady().then(run).then(()=>app.quit()).catch(e=>{console.error(e);app.exit(1)})
