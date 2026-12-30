from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import cv2
import numpy as np
import json

root=Path(__file__).resolve().parent
refs=root.parent/"phase-0"
views=["settings-general","settings-appearance","settings-ai-parameters","settings-behaviors","settings-api-keys","settings-permissions","settings-security","settings-about","notes","Create-Manual-Note","gallery","apps","task-manager","Performance","Startup-Apps","Users","Details","Services","phone","NEW-DEVICE"]
def src(key):
    path=Path("polish" if key in ["phone","NEW-DEVICE","small-phone","settings-api-keys"] else "revised" if key in ["settings-appearance","small","chart-b","scrolled"] else "final")/(key+".png")
    return path.as_posix()
def load(path):
    with Image.open(root/path) as im:
        return im.convert("RGB")
def sheet(name,items,cols=2):
    board=Image.new("RGB",(600*cols,400*((len(items)+cols-1)//cols)),(8,15,20))
    draw=ImageDraw.Draw(board)
    for i,(label,path) in enumerate(items):
        x,y=600*(i%cols),400*(i//cols)
        im=load(path)
        im.thumbnail((588,354),Image.Resampling.LANCZOS)
        board.paste(im,(x+(600-im.width)//2,y+36+(354-im.height)//2))
        draw.text((x+14,y+6),label,font=ImageFont.truetype("segoeui.ttf",17),fill=(158,236,216))
    board.save(root/(name+".jpg"),quality=90)
pairs=[]
for n in views:
    ref=next("../phase-0/"+d+"/"+n+".png" for d in ("reference","extras") if (refs/d/(n+".png")).exists())
    a,b=load(ref),load(src(n))
    assert a.size==b.size,(n,a.size,b.size)
    err=float(np.abs(np.asarray(a,dtype=np.int16)-np.asarray(b,dtype=np.int16)).mean())
    pairs.append((n,ref,src(n)))
    print(n,a.size,"RGB MAE",round(err,3))
for name,indices in [("settings",range(8)),("utilities",range(8,12)),("tasks",range(12,18)),("phone",range(18,20))]:
    sheet(name,[(n+"   /   "+side,path) for i in indices for n,a,b in [pairs[i]] for side,path in (("Electron",a),("Rust",b))])
extras=["app-list","scrolled","chart","chart-b","images","ridge","night","qr","small","small-phone"]
sheet("samples",[(n,src(n)) for n in extras])
for a,b in [("chart","chart-b"),("app-list","scrolled"),("ridge","night")]:
    diff=np.abs(np.asarray(load(src(a)),dtype=np.int16)-np.asarray(load(src(b)),dtype=np.int16))
    changed=int((diff.max(axis=2)>20).sum())
    print(a,b,"changed pixels above 20",changed)
    assert changed>1000
url=cv2.QRCodeDetector().detectAndDecode(cv2.imread(str(root/src("qr"))))[0]
assert url=="https://example.invalid/"
print("QR decoded",url)
html="""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>J.A.R.V.I.S. / Utility review</title>
<style>
body{background:#071216;color:#effffb;margin:3vw;font:16px/1.5 Segoe UI,sans-serif}
h1{font-weight:500;margin:.25em 0}small{color:#64e9c1;font:14px Consolas,monospace;letter-spacing:2px}
select,button{font:inherit;padding:.55em 1em;color:inherit;background:#0c2a2b;border:1px solid #2d6660;border-radius:8px}
:focus-visible{outline:3px solid #79ffe3;outline-offset:3px}
nav,section{display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin:1.5em 0}
figure{flex:1;min-width:min(100%,460px);margin:0}figcaption{color:#8edfc9;margin-bottom:8px}
img{width:100%;height:auto;max-height:76vh;object-fit:contain;background:#030809}
</style>
<small>J.A.R.V.I.S.   /   04 A</small><h1>Utility screen review</h1>
<p>Compare the archived Electron reference with the native preview at the same window size. Open either image for full resolution.</p>
<nav><button id="prev">Previous</button><select aria-label="Screen" id="choice"></select><button id="next">Next</button><output id="count"></output></nav>
<section><figure><figcaption>Phase 0 · Electron</figcaption><a><img alt="Electron reference"></a></figure><figure><figcaption>Phase 4A · Rust</figcaption><a><img alt="Native preview"></a></figure></section>
<h2>Offline samples and small windows</h2><a href="samples.jpg"><img src="samples.jpg" alt="Scrolling, chart updates, gallery, QR and narrow windows"></a>
<script>
const pairs=PAIRS,menu=document.querySelector('select');
pairs.forEach(([key],i)=>menu.add(new Option(key.replaceAll('-',' '),i)));
function choose(i){
 menu.selectedIndex=(i+pairs.length)%pairs.length;
 const row=pairs[menu.selectedIndex];
 document.querySelectorAll('figure img').forEach((im,k)=>{im.src=row[k+1];im.parentElement.href=im.src});
 document.querySelector('output').textContent=(menu.selectedIndex+1)+' / '+pairs.length;
}
menu.onchange=()=>choose(menu.selectedIndex);
document.querySelector('#next').onclick=()=>choose(menu.selectedIndex+1);
document.querySelector('#prev').onclick=()=>choose(menu.selectedIndex-1);
choose(0)
</script></html>"""
(root/"review.html").write_text(html.replace("PAIRS",json.dumps(pairs)),encoding="utf8")
