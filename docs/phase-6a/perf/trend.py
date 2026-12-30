from pathlib import Path
from statistics import median
import csv, sys
base=Path(__file__).resolve().parents[2]/'phase-5'
def read(file):
    with file.open(encoding='utf-8-sig') as f:
        return list(csv.DictReader(f))
for trial in sys.argv[1:]:
    root=base/trial
    records=read(root/'stability.csv')
    samples=read(root/'reopen.stderr')
    # The process starts shortly before the shell cycle clock.
    print(trial, len(records),'cycles',records[-1]['seconds'],'seconds')
    print('start_s private gpu_shared handles rust_live heap_alloc heap_commit (MiB except handles)')
    for start in range(0,int(float(records[-1]['seconds'])),60):
        rows=[r for r in records if start<float(r['seconds'])<=start+60]
        heap=[r for r in samples if start<float(r['elapsed_s'])<=start+60]
        if rows and heap:
            def mb(group,key):
                return round(median(int(r[key]) for r in group)/2**20,3) if key in group[0] else '-'
            print(start,mb(rows,'private_bytes'),mb(rows,'gpu_shared'),median(int(r['handles']) for r in rows),*(mb(heap,k) for k in ['rust_live_bytes','default_heap_allocated','default_heap_committed']))
