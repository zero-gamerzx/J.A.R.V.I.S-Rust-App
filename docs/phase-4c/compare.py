from PIL import Image
from pathlib import Path
import numpy as np
root=Path(__file__).resolve().parent
import sys
folder=root/(sys.argv[1] if len(sys.argv)>1 else 'visual')
sheet=Image.new("RGB",(1100,891))
for i,n in enumerate(('reference','terminal','menu','burst','files','feed')):
    p=root/'../phase-0/reference/terminal.png' if not i else folder/f'{n}.png'
    if not p.exists():continue
    img=Image.open(p).convert('RGB')
    if not i: ref=np.array(img,dtype=np.int16)
    if i==1:print("Terminal MAE",abs(ref-np.array(img)).mean())
    sheet.paste(img.resize((550,297)),(550*(i%2),297*(i//2)))
sheet.save(folder/'review.jpg',quality=93)
