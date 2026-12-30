"""Summarize the independent Phase 1 experiments. Run after all trials."""
import csv
import re
from collections import Counter
from pathlib import Path
import numpy as np
from PIL import Image, ImageChops

here = Path(__file__).resolve().parent
def records(path):
    with path.open(encoding='utf-8-sig') as stream:
        return list(csv.DictReader(stream))

for path in [here/'before.csv', *sorted(here.glob('*-memory.csv'))]:
    rows = records(path)
    print(path.name, 'first and last private MiB, handle range')
    for stage in dict.fromkeys(row['stage'] for row in rows):
        group = [row for row in rows if row['stage']==stage]
        private = [int(r['private'])/2**20 for r in group]
        handles = [int(r['handles']) for r in group]
        print(stage,len(group),round(private[0],3),round(private[-1],3),min(handles),max(handles))

for size, source in [('compact','default'), ('wide','dashboard')]:
    original = Image.open(here.parent.parent/'phase-0'/'reference'/f'{source}.png').convert('RGB')
    for backend in ['dx12','vulkan']:
        name = f'{backend}-{size}-no_vsync-paced.png'
        current = Image.open(here/name).convert('RGB')
        assert original.size == current.size
        diff = ImageChops.difference(original,current)
        print(name,'MAE',np.asarray(diff).mean())
        if backend == 'dx12':
            diff.save(here/f'{size}-diff.png')
            Image.blend(original,current,0.5).save(here/f'{size}-overlay.png')
            before = Image.open(here.parent/'verify15'/name).convert('RGB')
            box = (0,590,460,980) if size=='wide' else (300,215,570,490)
            for candidate in [before,current]:
                print('region',box,np.asarray(ImageChops.difference(original,candidate).crop(box)).mean())

for folder in [here,*(here.parent/f'series16-{i}' for i in range(1,4))]:
    for backend in ['dx12','vulkan']:
        stem = folder/f'{backend}-wide-no_vsync-paced'
        t = np.loadtxt(stem.with_suffix('.csv'),skiprows=1)
        dt = np.diff(t)
        seconds = (600 if backend=='dx12' else 30) if folder==here else 60
        assert np.all(dt>0) and abs(t[-1]-3000-seconds*1000)<100 and 3000<=t[0]<3100
        resources = records(Path(str(stem)+'-resources.csv'))
        assert all((r['minimized'],r['width'],r['height'])==('False','1920','1032') for r in resources)
        assert max(np.diff([0,*[float(r['elapsed_s']) for r in resources],seconds+3]))<15
        delays = records(Path(str(stem)+'-delays.csv'))
        print(folder.name,backend,'samples',len(resources),'p95 %.3f max %.3f within %.3f%% over50 %d' %
              (np.percentile(dt,95,method='inverted_cdf'),dt.max(),100*np.mean(dt<=1100/75),sum(dt>50)))
        print('delays >20 ms during trial',Counter(r['stage'] for r in delays if float(r['end_ms'])>=3000))
        for i in np.where(dt>50)[0]:
            print('redraw gap',t[i],t[i+1], [r for r in delays if t[i]-15<=float(r['end_ms'])<=t[i+1]+15])
        with Image.open(stem.with_suffix('.png')) as img, Image.open(here/stem.with_suffix('.png').name) as other:
            assert img.size==(1920,1032)
            print('repeat identical',img.convert('RGB').tobytes()==other.convert('RGB').tobytes())

s=(here/'stability.txt').read_text()
cycles=re.findall(r'^cycle=(\d+) elapsed_s=([\d.]+) private_bytes=(\d+) handles=(\d+)',s,re.M)
gpu=re.findall(r'^gpu_cycle=(\d+) shared_bytes=(\d+) dedicated_bytes=(\d+)',s,re.M)
actions=Counter(re.findall(r'^action +: (\w+)',s,re.M))
print('stability',actions,cycles[0],cycles[-1],'gpu samples',len(gpu))
assert float(cycles[-1][1])>=1800
n=len(cycles)
assert actions==dict(resize=n*5,minimize=n,restore=n,overlay=(n+4)//5)
for sample in (cycles[:25],cycles[-25:]):
    print('median private MiB and handles',np.median([int(r[2]) for r in sample])/2**20,np.median([int(r[3]) for r in sample]))
for sample in (gpu[:10],gpu[-10:]):
    print('median shared GPU MiB',np.median([int(r[1]) for r in sample])/2**20)
