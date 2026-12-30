from pathlib import Path
from PIL import Image
import numpy as np
base = Path(__file__).resolve().parent
sheet = Image.new('RGB',(4*340,4*290),(15,18,21))
for row, (name,w,h) in enumerate([('wide',1920,1032),('compact',900,670),('minimum',400,620),('overlay',368,64)]):
    ref=Image.open(base/'matrix'/f'{name}.png').convert('RGB')
    for col,percent in enumerate([100,125,150,200]):
        suffix='' if percent==100 else str(percent)
        file=base/'matrix'/f'{name}{suffix}.png'
        if name=='wide' and suffix:
            file=base/'final'/f'scale{suffix}.png'
        img=Image.open(file).convert('RGB')
        assert img.size == (round(w*percent/100),round(h*percent/100)),file
        delta=np.abs(np.asarray(img.resize(ref.size),int)-np.asarray(ref,int))
        print(name,percent,img.size,'resampled vs Rust 100% MAE',round(delta.mean(),3))
        img.thumbnail((330,275))
        sheet.paste(img,(340*col+(340-img.width)//2,row*290))
sheet.save(base/'matrix'/'review.png')
