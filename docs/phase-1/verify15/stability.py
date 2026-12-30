from collections import Counter
import re, csv, statistics
from pathlib import Path
s=Path('stability3.txt').read_text()
actions=Counter(re.findall(r'^action +: (\w+)',s,re.M))
cycles=re.findall(r'cycle=(\d+) elapsed_s=([\d.]+) private_bytes=(\d+) handles=(\d+)',s)
print(actions,len(cycles),cycles[0],cycles[-1],s.count('Restoring overlay'))
assert actions==dict(resize=1785,minimize=357,restore=357,overlay=72)
assert float(cycles[-1][1])>=1800 and len(cycles)==357
print('DPI',set(re.findall(r'^dpi +: (\d+)',s,re.M)))
for x in (cycles[:25],cycles[-25:]):
 print('private median MiB',statistics.median(int(c[2]) for c in x)/2**20,'handles median',statistics.median(int(c[3]) for c in x))
rows=list(csv.DictReader(open('gpu-memory3.csv')))
print(len(rows),rows[0],rows[-1])
for x in (rows[:20],rows[-20:]):
 print('shared median MiB',statistics.median(int(r['shared']) for r in x)/2**20)
