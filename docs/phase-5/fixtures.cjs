const fs=require('node:fs'),path=require('node:path')
const folder=process.argv[2]
const presets=require('../../apps/desktop-rust/src/presets.json')
const store=state=>JSON.stringify({version:0,state})
const settings={hiddenTabs:['GALLERY'],voice:'Kore',temperature:1.35,maxTokens:4096,alwaysOnTop:false,autoStart:false,storagePath:'X:/synthetic',uiSoundEffects:false,computeMode:'local',model:'fixture-model',thinkingEnabled:true,reasoningEffort:'high',localEndpoint:'http://127.0.0.1:1234/v1',theme:{...presets['midnight-frost'],glassBlur:20,glowIntensity:'subtle',hologramGrid:true,particlesEnabled:true,uiDensity:'standard',fontFamily:'sans'},futureField:{retained:true}}
const workspace={activeMode:'code',projectPath:'X:/synthetic/示例',isFileExplorerOpen:false,isTerminalOpen:true,isActivityPanelOpen:false}
const storage={'jarvis-settings-storage':store(settings),'jarvis-workspace-storage':store(workspace),jarvis_user_name:'Fixture Δ',jarvis_adb_ip:'192.0.2.8',jarvis_adb_port:'5556'}
const save=(name,value)=>fs.writeFileSync(path.join(folder,name+'.json'),JSON.stringify(value,null,2),{flag:'wx'})
save('input',{version:1,storage,windowState:{x:60,y:60,width:1280,height:800,isMaximized:false}})
save('fresh',{version:1,storage:{}})
save('invalid',{version:1,storage:{...storage,'jarvis-settings-storage':'{broken'}})
save('unsupported',{version:1,storage:{...storage,'jarvis-workspace-storage':JSON.stringify({version:2,state:workspace})}})
