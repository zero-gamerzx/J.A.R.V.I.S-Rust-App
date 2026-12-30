from pathlib import Path
from PIL import Image,ImageChops,ImageStat
import sys,statistics
here=Path(__file__).resolve().parent
root=here.parents[1]/'phase-5'
deltas=[]
for row in (here/'visual26.md').read_text(encoding='utf8').splitlines()[6:]:
 if not row.startswith('|'):continue
 _,name,ref,base,score,_=row.split('|')
 native=root/sys.argv[1]/Path(base.split('](')[1].split(')')[0]).name
 if not native.exists():continue
 a=Image.open(here/ref.split('](')[1].split(')')[0]).convert('RGB')
 b=Image.open(native).convert('RGB')
 err=statistics.mean(ImageStat.Stat(ImageChops.difference(a,b)).mean)
 deltas.append(err-float(score))
 print(name.strip(),round(err,3),round(deltas[-1],3))
print(len(deltas),statistics.mean(deltas))

