from pathlib import Path
import csv
import numpy as np
from PIL import Image
root=Path(__file__).resolve().parent
for i in range(1,4):
    for backend in ['dx12','vulkan']:
        folder='timing-3-vulkan' if i==3 and backend=='vulkan' else f'timing-{i}'
        base=root/folder/f'{backend}-wide-no_vsync-paced'
        t=np.loadtxt(base.with_suffix('.csv'),skiprows=1)
        dt=np.diff(t)
        assert t[0]>=3000 and abs(t[-1]-63000)<100 and np.all(dt>0)
        with Path(str(base)+'-resources.csv').open() as f:
            rows=list(csv.DictReader(f))
        assert all((r['minimized'],r['width'],r['height'])==('False','1920','1032') for r in rows)
        assert max(np.diff([0,*[float(r['elapsed_s']) for r in rows],63]))<15
        with Image.open(base.with_suffix('.png')) as im, Image.open(root/'final'/'wide.png') as ref:
            assert im.size==(1920,1032)
            mae=np.abs(np.asarray(im.convert('RGB'),dtype=int)-np.asarray(ref.convert('RGB'),dtype=int)).mean()
        print(i,backend,'samples',len(rows),'Hz %.3f p95 %.3f max %.3f within %.3f%% over50 %d vs previous DX12 pixels MAE %.4f' %
              (1000/dt.mean(),np.percentile(dt,95,method='inverted_cdf'),dt.max(),100*np.mean(dt<=1100/75),sum(dt>50),mae))

