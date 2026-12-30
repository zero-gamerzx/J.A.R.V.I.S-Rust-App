from pathlib import Path
from statistics import median
import csv, json, hashlib, argparse, re
here=Path(__file__).resolve().parent
root=here.parents[1]/'phase-5'
parser=argparse.ArgumentParser(description="Check the installed pilot, endurance log and matched resource runs.")
parser.add_argument("revision", type=int, nargs="?", default=12)
parser.add_argument("--trial", help="Fresh endurance directory after an interrupted run")
parser.add_argument("--repeat", help="Prefix for three release resource trials")
parser.add_argument("--backend",choices=("dx12","vulkan"),default="dx12")
parser.add_argument("--mode", choices=("vsync","no_vsync"), default="no_vsync")
args=parser.parse_args()
suffix = "" if args.mode == "vsync" else "-no_vsync"
revision=args.revision
trial_name=args.trial or f"installed{revision}"
repeat=args.repeat or f"pilot{revision}-repeat"
if not all(re.fullmatch("[a-z0-9-]+", key) for key in (trial_name,repeat)):
    parser.error("Invalid trial identifier")
trial=root/trial_name
def read(path):
    with path.open(encoding='utf-8-sig') as f:
        return list(csv.DictReader(f))
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest().upper()
package=here.parents[2]/f'apps/desktop-rust/target/pilot{revision}'
binary=package/f'pilot-{revision}/JarvisPilot.exe'
expected=(here/f'{trial_name}.sha256').read_text().strip()
assert sha(binary)==expected==json.loads((binary.parent/'package.json').read_text())['hash']
print('Installed executable',expected)
print('ZIP',sha(package/f'pilot-{revision}.zip'))
for n in [1,2,3]:
    name=root/f'{repeat}-{n}'
    rows=read(name/f'{args.backend}-wide{suffix}-paced-resources.csv')
    assert len(rows)>=6 and all(r['minimized']=='False' and r['width']=='1920' and r['height']=='1032' for r in rows)
    print(n,len(rows),'samples, mean CPU and GPU 3D %',*[round(sum(float(r[k]) for r in rows)/len(rows),3) for k in ['cpu_pct','gpu_3d_pct']])
rows=read(trial/'stability.csv')
assert all(int(r['cycle'])==i for i,r in enumerate(rows,1))
print(len(rows),'cycles',rows[-1]['seconds'],'s')
for key in ['private_bytes','gpu_shared','handles']:
    a=[int(r[key])/(1 if key=='handles' else 2**20) for r in rows]
    print(key, 'first/last',round(a[0],3),round(a[-1],3),'5-minute medians',*[round(median(v for v,r in zip(a,rows) if t<float(r['seconds'])<=t+300),3) for t in range(0,int(float(rows[-1]['seconds']))-10,300)])
events=(trial/'events.txt').read_text().splitlines()
for label in ['cycle-resize','cycle-restore','cycle-overlay','rapid','burst']:
    print(label,sum(e.startswith(label+' ') for e in events))
assert float(rows[-1]['seconds'])>=1800
