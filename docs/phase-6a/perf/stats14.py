from collections import Counter
from pathlib import Path
import sys
for trial in sys.argv[1:]:
 path=Path(__file__).resolve().parents[2]/"phase-5"/trial/"dx12-wide-no_vsync-paced.dxgi"
 lines=path.read_text().splitlines()
 records=[[int(n) for n in row.split(",")[1:]] for row in lines if row.startswith("frame,")]
 first=records[-1][-1]-600000000
 samples=[r for r in records if r[-1]>=first]
 counts=Counter((b[0]-a[0],b[1]-a[1]) for a,b in zip(samples,samples[1:]))
 print(trial,len(samples),'samples, refresh span',samples[-1][1]-samples[0][1], 'seconds',(samples[-1][-1]-samples[0][-1])/1e7,'errors',len(lines)-len(records))
 print(counts.most_common(9))
 print('consecutive present IDs', sum(v for (p,r),v in counts.items() if p==1),'refresh gaps >1 on consecutive IDs',sum(v for (p,r),v in counts.items() if p==1 and r>1))

 assert lines[0]=="error,-2005270517" and len(records)==len(lines)-1
 assert all(p>0 and r>0 for p,r in counts)
 assert all(s[1]==s[2] for s in samples)
 span=samples[-1][1]-samples[0][1]
 assert span>=4490
 consecutive=sum(v for (p,r),v in counts.items() if r==1)
 print('one-refresh lower bound %.3f%%'%(100*consecutive/span),'max refresh gap',max(r for p,r in counts))
