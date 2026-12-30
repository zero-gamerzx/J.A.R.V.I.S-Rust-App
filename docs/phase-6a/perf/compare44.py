from pathlib import Path
from PIL import Image,ImageStat,ImageChops
import re, sys
p=Path(__file__).resolve().parent
for row in (p/'visual37.md').read_text(encoding='utf8').splitlines()[6:]:
 a,b=re.findall(r'\]\((.+?)\)',row)
 c=p/b.replace('pilot37',sys.argv[1])
 diff=ImageChops.difference(Image.open(p/a).convert('RGB'),Image.open(c).convert('RGB'))
 err=round(sum(ImageStat.Stat(diff).mean)/3,3)
 if err!=float(row.split('|')[4]): print(row.split('|')[1],row.split('|')[4],err)
