from pathlib import Path
import numpy as np
import csv
root=Path(__file__).resolve().parent
for backend in ('dx12','vulkan'):
    timings=[]
    for trial in ['refine16','keys16-1','keys16-2','keys16-3']:
        with (root.parent/trial/f'{backend}-input-no_vsync-paced.csv').open() as file:
            data=[float(r['ms']) for r in csv.DictReader(file)]
        assert len(data)==20
        timings.extend(data)
        print(backend,trial,'p95 %.2f max %.2f' % (np.percentile(data,95,method='inverted_cdf'),max(data)))
    print('combined p95 %.2f, over 50 ms %d/80' % (np.percentile(timings,95,method='inverted_cdf'),sum(t>50 for t in timings)))
