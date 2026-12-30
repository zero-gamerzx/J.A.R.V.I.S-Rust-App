const fs=require('node:fs')
process.chdir(__dirname)
const read=file=>JSON.parse(fs.readFileSync(file))
const mean=a=>a.reduce((x,y)=>x+y,0)/a.length
const round=x=>Math.round(x*100)/100
for(const dir of ['reference','repeat']){
  if(!fs.existsSync(dir+'/metrics.json'))continue
  const {metrics,times}=read(dir+'/metrics.json')
  const dt=times.slice(1).map((x,i)=>x-times[i]).sort((a,b)=>a-b)
  const totals=i=>metrics.map(row=>row.reduce((sum,p)=>sum+p[i],0))
  const gpu=fs.readFileSync(dir+'/gpu.csv','utf8').split(/\r?\n/).filter(s=>s.includes('engtype_3d')).map(s=>Number(s.split('"')[5]))
  console.log(dir,{intervals:dt.length,seconds:round((times.at(-1)-times[0])/1000),fps:round(1000/mean(dt)),p95:round(dt[Math.ceil(dt.length*.95)-1]),max:round(dt.at(-1)),over50:dt.filter(x=>x>50).length,cpu:round(mean(totals(2))),MiB:round(mean(totals(3))/1024),samples:metrics.length,gpuSamples:gpu.length,gpu3D:round(mean(gpu))})
}
if(fs.existsSync('repeat/end.png')){
  const a=read('reference/inventory.json'),b=read('repeat/inventory.json')
  const keys=Object.keys(a.states)
  for(const field of ['size','buttons','styles','canvas','text']){
    const value=s=>JSON.stringify(s?.[field])?.replace(/\d+:\d+:\d+ (AM|PM)/g,'CLOCK')
    console.log(field,keys.filter(k=>value(a.states[k])!==value(b.states[k])))
  }
  console.log('counts',keys.length,Object.keys(b.states).length,'misses',a.missing,b.missing)
}
