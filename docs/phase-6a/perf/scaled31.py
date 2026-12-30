"""Additional comparisons use the same Electron render for both Rust revisions."""
from pathlib import Path
from PIL import Image, ImageChops, ImageStat
from statistics import mean
import json
here=Path(__file__).resolve().parent
docs=here.parents[1]
pages=['settings-appearance','Translator','Digital-Documentation','device']
sizes=['wide','fixture','minimum','125','150','200']
scores={}
rows=[]
for page in pages:
    for theme in range(3):
        for size in sizes:
            name=f'{size}-{theme}-{page}.png'
            with Image.open(here/'electron30'/name) as ref:
                reference=ref.convert('RGB')
            def error(trial):
                with Image.open(docs/'phase-5'/trial/name) as img:
                    assert reference.size==img.size,(name,img.size,reference.size)
                    return mean(ImageStat.Stat(ImageChops.difference(reference,img.convert('RGB'))).mean)
            before,after=error('parity26'),error('pilot31')
            scores[name]=round(after,3)
            rows.append((page,theme,size,before,after))
report=['# Additional single-monitor comparisons','','Electron device emulation, three themes, four screens and six viewport settings. Measurements are mean absolute RGB channel differences out of 255. Both builds use the same reference for each pair. The Electron clock and live backdrop vary across captures. The minimum-size layouts use different navigation.','','| Screen | Preset | Size | Revision 17 | Revision 20 | Change |','|---|---|---|---:|---:|---:|']
for page,theme,size,a,b in rows:
    report.append(f'| {page} | {["Matrix","Sarvam","Frost"][theme]} | {size} | {a:.3f} | {b:.3f} | {b-a:+.3f} |')
for page in [*pages,'Overall']:
    group=[r for r in rows if r[0]==page or page=='Overall']
    print(page,*(round(mean(r[i] for r in group),3) for i in [3,4]),'higher',sum(r[4]>r[3] for r in group))
(here/'scaled31.md').write_text('\n'.join(report)+'\n',encoding='utf8')
html=(here/'review31.html').read_text(encoding='utf8')
html=html[:html.index('const scores=')]+'const measured='+json.dumps(scores)+',scores='+json.dumps(dict.fromkeys(pages,0))+html[html.index(',el=id=>'):]
html=html[:html.index(' const extra=')]+""" const key=s+'-'+t+'-'+n+'.png'
 const match=key in measured
"""+html[html.index(' stage.className='):]
html=html[:html.index(' if(match)stage.firstElementChild.src=')]+""" if(match)stage.firstElementChild.src='electron30/'+key
"""+html[html.index(' stage.lastElementChild.src='):]
html=html.replace('+scores[n]+','+measured[key]+').replace('Phase 6A · Screen review','Phase 6A · Theme and scale review')
(here/'scaled31.html').write_text(html,encoding='utf8')
