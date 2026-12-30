from pathlib import Path
from statistics import median
import csv
folder=Path(__file__).resolve().parent
def rows(file):
    with file.open(encoding="utf-8-sig") as f:
        return list(csv.DictReader(f))
for trial in ["soak","mixed-alloc","final-soak"]:
    path=folder/trial
    if not (path/'stability.csv').exists():continue
    records=rows(path/'stability.csv')
    assert all(int(v["cycle"])==i+1 for i,v in enumerate(records))
    cycles=len(records)
    times=[float(r['seconds']) for r in records]
    print(trial,cycles,'cycles',times[-1],'seconds')
    events=(path/'events.txt').read_text().splitlines()
    for kind in ['cycle-resize','cycle-overlay','cycle-restore','rapid','burst']:
        print(' ',kind,sum(line.startswith(kind+' ') for line in events))
    for key in ['private_bytes','gpu_shared','handles']:
        a=[int(r[key])/(1 if key=='handles' else 2**20) for r in records]
        span=min(25,len(a)//4)
        print(' ',key,'first %.3f last %.3f change %+.3f'%(a[0],a[-1],a[-1]-a[0]),'first/last',span,'medians %.3f %.3f'%(median(a[:span]),median(a[-span:])))
        if key=='private_bytes':
            print('  per 5 minute medians', [round(median(x for x,t in zip(a,times) if start<t<=start+300),2) for start in range(0,int(times[-1])-10,300)])
    if trial!='soak':
        a=[int(r['rust_live_bytes'])/2**20 for r in rows(path/'reopen.stderr') if float(r['elapsed_s'])>=10]
        print('  Rust live bytes in MiB, median first and last 10 samples after startup',round(median(a[:10]),3),round(median(a[-10:]),3))
if (folder/'mixed-dwm.csv').exists():
    a=rows(folder/'mixed-dwm.csv')
    stamps=list(dict.fromkeys(int(r['vblank_qpc']) for r in a))
    print('DWM',len(a),'polls,',len(stamps),'distinct desktop vblank timestamps')
    print('Reported cadence %.3f Hz'%(int(a[-1]['frequency_num'])/int(a[-1]['frequency_den'])))
    print('Window presentation data usable:',any(int(r['display_qpc']) for r in a))

