from pathlib import Path
from PIL import Image,ImageChops,ImageStat
from statistics import mean
import os
here=Path(__file__).resolve().parent
docs=here.parents[1]
root=docs/'phase-5'/'pilot31'
extras={'performance':'Performance','users':'Users','device':'NEW-DEVICE','details':'Details','services':'Services','startup':'Startup-Apps'}
names=sorted(p.stem[7:] for p in root.glob('wide-0-*.png'))
assert len(names)==29
for case,scale in {'wide':1,'minimum':1,'fixture':1,'125':1.25,'150':1.5,'200':2}.items():
    for theme in range(3):
        for n in names:
            f=root/f'{case}-{theme}-{n}.png'
            with Image.open(f) as img:
                w,h=(368,64) if n=='overlay' else (400,620) if case=='minimum' else (1280,800) if case=='fixture' else (1920,1032)
                assert img.size==(w*scale,h*scale),(f,img.size)
                img.verify()
    print(case,'87 passed')
table=['# Phase 6A revision 20 · visual comparison','','Matrix theme, 29 matched image pairs. Error is mean absolute RGB channel difference out of 255. The overlay uses the isolated Electron renderer. See the separate [72 theme and size comparisons](scaled31.html) for four screens.','','| Screen | Electron | Pilot | Error |','|---|---|---|---:|']
def link(p):return os.path.relpath(p,here).replace(chr(92),'/')
for n in names:
    ref=here/'electron-overlay.png' if n=='overlay' else docs/'phase-0'/'extras'/(extras[n]+'.png') if n in extras else docs/'phase-0'/'reference'/(n+'.png')
    native=root/(('fixture' if n in extras else 'wide')+'-0-'+n+'.png')
    with Image.open(ref) as a,Image.open(native) as b:
        assert a.size==b.size
        err=mean(ImageStat.Stat(ImageChops.difference(a.convert('RGB'),b.convert('RGB'))).mean)
    table.append(f'| {n} | [Reference]({link(ref)}) | [Native]({link(native)}) | {err:.3f} |')
(here/'visual31.md').write_text('\n'.join(table)+'\n',encoding='utf8')
scores={row.split('|')[1].strip():float(row.split('|')[4]) for row in table[6:]}
import json
html=(docs/'phase-5/viewer-template.html').read_text(encoding='utf8')
html=html.replace('/*scores*/{}',json.dumps(scores)).replace("src=extra?", "src=n==='overlay'?'electron-overlay.png':extra?").replace('../phase-0/','../../phase-0/').replace("(s==='fixture'?'fixture/':'matrix/')","'../../phase-5/pilot31/'")
html=html.replace("Phase 5","Phase 6A").replace(" const match=", """ if (eventSource===menu && ['wide','fixture'].includes(s)) {
   const best=extra?'fixture':'wide'
   if (s!==best){el('size').value=best;return render()}
 }
 const match=""").replace("function render(){","function render(eventSource){").replace("x=>x.onchange=render","x=>x.onchange=()=>render(x)").replace("<output>","<output aria-live='polite'>")
(here/'review31.html').write_text(html,encoding='utf8')








