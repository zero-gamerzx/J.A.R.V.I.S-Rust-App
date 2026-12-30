from pathlib import Path
import json,csv
root=Path(__file__).resolve().parent
data={}
def read(file):
    with file.open(encoding='utf-8-sig') as f:
        return list(csv.DictReader(f))
for name in ['soak','final-soak']:
    rows=read(root/name/'stability.csv')
    records=[[round(float(x['seconds'])/60,3),round(int(x['private_bytes'])/2**20,3),round(int(x['gpu_shared'])/2**20,3),int(x['handles'])] for x in rows]
    data[name]=records
data['allocator']=[[round(float(x['elapsed_s'])/60,3),round(int(x['rust_live_bytes'])/2**20,4)] for x in read(root/'final-soak/reopen.stderr')]
(root/'memory.html').write_text((root/'memory-template.html').read_text(encoding='utf8').replace('/*data*/{}',json.dumps(data)),encoding='utf8')
