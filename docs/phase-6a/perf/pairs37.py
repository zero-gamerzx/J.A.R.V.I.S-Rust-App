from pathlib import Path
from PIL import Image,ImageChops,ImageDraw
import re
here=Path(__file__).resolve().parent
out=Image.new('RGB',(840,1050))
for i,line in enumerate((here/'visual37.md').read_text(encoding='utf8').splitlines()[6:]):
    a,b=[Image.open(here/f).convert('RGB') for f in re.findall(r'\]\((.+?)\)',line)]
    x=i%3*280
    y=i//3*105
    for j,img in enumerate([a,b]):
        img.thumbnail((139,84))
        out.paste(img,(x+j*140,y))
    ImageDraw.Draw(out).text((x,y+85),line.split('|')[1].strip(),fill='white')
out.save(here/'pairs37.png')
