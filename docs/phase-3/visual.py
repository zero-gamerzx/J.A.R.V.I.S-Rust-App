"""Compare fixed poses only. The GPU benchmark uses no frame readback in its measured interval."""
import csv, json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).resolve().parent
ref = root.parent / "phase-0"
trial = root / "final"
states = "IDLE LISTENING THINKING SPEAKING WEB_SEARCH DEEP_RESEARCH CODING VISION_SCAN MEMORY_SYNC EXECUTING_TOOL ALERT".split()
widgets = "show-weather show-stock show-emails image-gen wormhole-opened map-update email-body image-error route".split()
font = ImageFont.truetype("segoeui.ttf", 16)

def load(name):
    with Image.open(name) as im:
        return im.convert("RGB")

def sheet(file, entries, cols=3, w=390, h=290):
    board = Image.new("RGB",(cols*w,((len(entries)+cols-1)//cols)*(h+36)),(9,14,20))
    draw = ImageDraw.Draw(board)
    for i,(label,im) in enumerate(entries):
        x,y=i%cols*w,i//cols*(h+36)
        thumb=im.copy()
        thumb.thumbnail((w-10,h-4),Image.Resampling.LANCZOS)
        board.paste(thumb,(x+(w-thumb.width)//2,y+(h-thumb.height)//2))
        draw.text((x+12,y+h+3),label,font=font,fill=(169,223,220))
    board.save(root/file)

def shot(key):
    return load(trial/(key+".png"))

def pair(caption,old,key):
    a,b=load(ref/(old+".png")),shot(key)
    assert a.size==b.size,(old,a.size,b.size)
    mae=np.abs(np.array(a,dtype=float)-np.array(b,dtype=float)).mean()
    print(caption, a.size, "RGB MAE",round(mae,3))
    return [(caption+"  /  Electron",a),(caption+"  /  Rust",b)]

tiles=[(s.replace("_"," ").title(),shot(s)) for s in states]
assert all(im.size==(900,670) for _,im in tiles)
assert len({im.tobytes() for _,im in tiles})==11
assert shot("IDLE").tobytes()==shot("repeat").tobytes()
print("11 distinct states, identical repeated IDLE")
sheet("states.jpg",tiles+[("Focus",shot("focus"))])
layers=[(label,shot(f"layer-{n}")) for n,label in enumerate(["Network","Particles","Rings and scanner","Glow"],1)]
for name,im in layers:
    bright=int((np.asarray(im).max(axis=2)>20).sum())
    print(name,"pixels above 20",bright)
    assert bright>100
sheet("layers.jpg",layers+[("Composite",shot("VISION_SCAN")),("Minimum",shot("minimum"))])
pairs=pair("Default","reference/default","IDLE")+pair("Minimum","reference/minimum","minimum")+pair("Focus","extras/focus","focus")
sheet("dashboard.jpg",pairs,2,550,365)
pairs=[]
for i,name in enumerate(widgets,1):
    if i not in (7,9):
        pairs+=pair(name,"extras/"+name,f"widget-{i}")
sheet("widgets.jpg",pairs,2,550,345)
sheet("detail.jpg",[("Email",shot("widget-7")),("Route",shot("widget-9"))],2,550,345)
poses=[(f"Thinking at {t} s",shot("motion-"+t)) for t in ("0","0.225","0.45")]
assert len({im.tobytes() for _,im in poses})==3
sheet("motion.jpg",poses+[(f"Electron sample {i}",load(ref/"extras"/f"motion-{i}.png")) for i in (0,1,2)],3,440,285)
with (trial/"sequence.csv").open() as f:
    times=[float(row["request_s"]) for row in csv.DictReader(f)]
assert len(times)>=6 and all(np.diff(times)>0)
print("Interrupted pulse samples",len(times),"request span",times[-1])
sheet("transition.jpg",[(f"{t:.3f} s",shot(f"sequence-{i:02}")) for i,t in enumerate(times)],4,300,224)

# Self-contained local viewer, all images are original preview frames and Phase 0 references.
viewer = '''<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>J.A.R.V.I.S. · HUD comparison</title>
<style>
body{margin:0 auto;max-width:1360px;color:#e5f7f3;background:#071215;font:16px/1.6 Segoe UI,sans-serif;padding:3vw}
h1,h2{font-weight:500;line-height:1.2;margin:.35em 0}
header,p{max-width:75ch}
small,output{color:#66e9cc;font:14px Consolas,monospace;letter-spacing:.06em}
button,select{font:inherit;background:#133136;color:inherit;border:1px solid #3b6668;border-radius:8px;padding:7px 12px}
section{margin:2em 0;padding-top:1.5em;border-top:1px solid #204043}
.grid{display:grid;gap:1em;grid-template-columns:1fr 1fr}
img{display:block;width:100%;height:auto;object-fit:contain;background:#030809;max-height:72vh}
figure{margin:.8em 0}figcaption{color:#a0bfbd;margin-bottom:5px}
.controls{display:flex;align-items:center;gap:16px;flex-wrap:wrap;margin:1em 0}
input{flex:1;accent-color:#6ee5ca}
:focus-visible{outline:3px solid #65ffdd;outline-offset:4px}
@media(max-width:730px){.grid{grid-template-columns:1fr}}
</style>
<header><small>J.A.R.V.I.S. &nbsp; / &nbsp; PHASE 03</small><h1>Dashboard and motion review</h1>
<p>Use the selector to compare matching viewports. The Electron and Rust scenes use independent clocks and particle positions.</p></header>
<label>View <select id="sample"></select></label>
<div class="grid"><figure><figcaption>Electron · Phase 0</figcaption><img id="original" alt="Electron reference"></figure>
<figure><figcaption>Native Rust · DX12</figcaption><img id="native" alt="Rust preview"></figure></div>
<section><h2>Interrupted transition</h2><p>Idle to listening at 200 ms, then thinking at 425 ms. The scrubber uses screenshot request times. These samples show motion and do not measure presentation timing.</p>
<div class="controls"><button id="play">Play</button><input aria-label="Motion sample" type="range" id="scrub" value="0" min="0" step="1"><output id="clock"></output></div>
<img id="frame" alt="Interrupted state transition"></section>
<section><h2>Visual states</h2><img src="states.jpg" alt="Eleven core shapes and focus mode"></section>
<section><h2>Isolated layers</h2><img src="layers.jpg" alt="Network, particles, scanner, glow, composite and minimum layout"></section>
<script>
const pairs=PAIRS,times=TIMES;
const get=id=>document.getElementById(id), select=get('sample'), range=get('scrub'), play=get('play');
pairs.forEach(([key],i)=>select.add(new Option(key,i)));
select.onchange=()=>{let [name,ref,pose]=pairs[+select.value];get('native').src='final/'+pose+'.png';get('original').src='../phase-0/'+ref+'.png'};select.onchange();
const images=times.map((_,i)=>{const img=new Image();img.src='final/sequence-'+String(i).padStart(2,'0')+'.png';return img});
range.max=times.length-1;
let timer;
function show(i){range.value=i;get('frame').src=images[i].src;get('clock').textContent=Math.round(times[i]*1000)+' ms'}
function stop(){clearTimeout(timer);play.textContent='Play'}
function advance(i){show(i);if(i===times.length-1){stop();return}timer=setTimeout(()=>advance(i+1),(times[i+1]-times[i])*1000)}
range.oninput=()=>{stop();show(+range.value)};
play.onclick=()=>{if(play.textContent==='Pause'){stop();return}play.textContent='Pause';advance(+range.value===times.length-1?0:+range.value)};
show(0)
</script></html>'''
links=[("Dashboard","reference/default","IDLE"),("Minimum","reference/minimum","minimum"),("Focus","extras/focus","focus")]
links += [(name.replace("-"," ").title(),"extras/"+name,f"widget-{i}") for i,name in enumerate(widgets,1) if i not in (7,9)]
(root/"review.html").write_text(viewer.replace("PAIRS",json.dumps(links)).replace("TIMES",json.dumps(times)),encoding="utf8")
