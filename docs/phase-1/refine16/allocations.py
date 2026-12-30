from pathlib import Path
import numpy as np
import re
root=Path(__file__).resolve().parent
rust=np.loadtxt(root/'allocations.csv',skiprows=1,delimiter=',')
samples=re.findall(r'^cycle=(\d+) elapsed_s=([\d.]+) private_bytes=(\d+) handles=(\d+)',(root/'diagnostic.txt').read_text(),re.M)
print('cycles',len(samples),samples[0],samples[-1])
print('Rust live requests, bytes',len(rust))
for a in [rust[:25],rust[-25:]]:
    print('min median max',np.percentile(a[:,1],[0,50,100]))
for a in [samples[:10],samples[-10:]]:
    print('median process private MiB',np.median([int(r[2]) for r in a])/2**20)
