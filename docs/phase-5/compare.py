from pathlib import Path
from PIL import Image, ImageChops, ImageStat
from collections import defaultdict
from statistics import mean
import json
root=Path(__file__).resolve().parent
folder=root/'matrix'
names=sorted(p.stem[7:] for p in folder.glob('wide-0-*.png'))
assert len(names)==29
presets=['JARVIS Matrix','Sarvam AI','Midnight Frost']
scales={'wide':1,'fixture':1,'minimum':1,'125':1.25,'150':1.5,'200':2}
extras={'performance':'Performance','users':'Users','device':'NEW-DEVICE','details':'Details','services':'Services','startup':'Startup-Apps'}
def ref(name):
    if name in extras:return root/'../phase-0/extras'/f'{extras[name]}.png'

    return root/'../phase-0/reference'/f'{name}.png'
def frame(case,i,n):
    return (root/'fixture'/f'{case}-{i}-{n}.png') if case=='fixture' else folder/f'{case}-{i}-{n}.png'
def mae(base,capture):
    with Image.open(base) as a,Image.open(capture) as b:
        assert a.size==b.size
        return round(mean(ImageStat.Stat(ImageChops.difference(a.convert('RGB'),b.convert('RGB'))).mean),3)
def val(n):
    if not ref(n).exists():return None
    return mae(ref(n),frame('fixture' if n in extras else 'wide',0,n))
scores={n:val(n) for n in names}
for case,scale in scales.items():
    for theme in range(3):
        for name in names:
            path=frame(case,theme,name)
            with Image.open(path) as img:
                w,h=(368,64) if name=='overlay' else (400,620) if case=='minimum' else (1280,800) if case=="fixture" else (1920,1032)
                assert img.size==(w*scale,h*scale),(path,img.size)
                img.verify()
print('522 PNG headers, dimensions and checksums verified')
print(len([x for x in scores.values() if x!=None]),'matched reference names')
print('Minimum dashboard',mae(ref('minimum'),frame('minimum',0,'dashboard')))
table=['# Phase 5 screen comparison','','Mean absolute channel error on a 0–255 scale for the Matrix preset at the reference size (1280 × 800 for secondary Task Manager and Phone views, 1920 × 1032 elsewhere). Each capture set also includes 400 × 620 and simulated scale factors of 125%, 150% and 200% across all three themes. Overlay uses its own window size. A missing reference is left unscored.','','| Screen | Electron | Rust | Error |','|---|---|---|---:|']
for n,v in scores.items():
    link=f'[Reference]({ref(n).relative_to(root).as_posix()})' if v!=None else 'No direct baseline'
    matched=frame("fixture" if n in extras else "wide",0,n).relative_to(root).as_posix()
    table.append(f'| {n} | {link} | [Capture]({matched}) · [Small](matrix/minimum-0-{n}.png) | {v if v!=None else "—"} |')
(root/'screens.md').write_text('\n'.join(table)+'\n',encoding='utf8')
viewer=(root/'viewer-template.html').read_text(encoding='utf8')
(root/'review.html').write_text(viewer.replace('/*scores*/{}',json.dumps(scores)),encoding='utf8')
print('Maximum',max((s,n) for n,s in scores.items() if s!=None))
