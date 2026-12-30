from pathlib import Path
from PIL import Image,ImageChops
import numpy as np
import sys
root=Path(__file__).resolve().parent
trial=root/sys.argv[1]
sheet=Image.new('RGB',(1200,4*350),(20,22,23))
for i,name in enumerate(('compact','wide','minimum','dialog','overlay','sarvam','frost','help','scale125','scale150','scale200')):
    image=Image.open(trial/(name+'.png')).convert('RGB')
    expected={'minimum':(400,620),'overlay':(368,64),'wide':(1920,1032)}.get(name,tuple(int(x*int(name[5:])/100) for x in (1920,1032)) if name.startswith('scale') else (900,670))
    assert image.size==expected,(name,image.size,expected)
    assert np.asarray(image).std()>6
    print(name,image.size)
    ref={'compact':'default','wide':'dashboard','minimum':'minimum'}.get(name)
    if ref:
        before=Image.open(root.parent/'phase-0'/'reference'/(ref+'.png')).convert('RGB')
        if before.size==image.size:
            diff=ImageChops.difference(before,image)
            print('header MAE',np.asarray(diff)[:96].mean(),'whole',np.asarray(diff).mean())
            diff.save(trial/(name+'-diff.png'))
            Image.blend(before,image,.5).save(trial/(name+'-overlay.png'))
    image.thumbnail((395,325))
    sheet.paste(image,((i%3)*400, (i//3)*350))
sheet.save(trial/'review.png')

