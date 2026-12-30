import csv,sys
from collections import Counter
from pathlib import Path
data={}
for r in csv.DictReader((Path(__file__).parent/sys.argv[1]/'sizes.csv').open()):
    if r['count']: data.setdefault(r['elapsed_s'],Counter())[int(r['bytes'])]=int(r['count'])
print(list(data))
a=list(data.values())
for n in sorted(set().union(*a),key=lambda i:(a[-1][i]-a[0][i])*i,reverse=True)[:8]:
 print(n, [x[n] for x in a], (a[-1][n]-a[0][n])*n)
