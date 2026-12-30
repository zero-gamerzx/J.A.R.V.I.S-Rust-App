"""Validate saved dashboard trials and compare redraw timing with a nominal 75 Hz budget."""
from pathlib import Path
import csv
import numpy as np
from PIL import Image

base = Path(__file__).resolve().parent
for trial in ['verify15', 'series15-1', 'series15-2', 'series15-3']:
    for gpu in ('dx12', 'vulkan'):
        stem = base/trial/f'{gpu}-wide-no_vsync-paced'
        seconds = (600 if gpu == 'dx12' else 30) if trial == 'verify15' else 60
        times = np.loadtxt(stem.with_suffix('.csv'),skiprows=1)
        gaps = np.diff(times)
        assert np.all(gaps > 0)
        with Image.open(stem.with_suffix('.png')) as img:
            assert img.size == (1920,1032)
            with Image.open(base/'verify15'/f'{gpu}-wide-no_vsync-paced.png') as ref:
                same = img.convert('RGB').tobytes() == ref.convert('RGB').tobytes()
        print(trial,gpu,'redraws',len(times),'first/last ms',times[0],times[-1],
              'Hz %.3f p95 %.3f max %.3f within %.3f%% over50 %d identical %s' %
              (1000/gaps.mean(),np.percentile(gaps,95,method='inverted_cdf'),gaps.max(),
               100*np.mean(gaps<=1100/75),np.sum(gaps>50),same))
        assert 3000 <= times[0] < 3100 and abs(times[-1]-3000-seconds*1000)<100
        if seconds == 30:
            continue
        with Path(str(stem)+'-resources.csv').open() as f:
            rows = list(csv.DictReader(f))
        elapsed = [float(r['elapsed_s']) for r in rows]
        invalid = [r for r in rows if (r['width'],r['height'],r['minimized']) != ('1920','1032','False')]
        print('samples',len(rows),'range',elapsed[0],elapsed[-1],'invalid',len(invalid))
        assert not invalid and max(np.diff([0,*elapsed,seconds+3])) < 15
