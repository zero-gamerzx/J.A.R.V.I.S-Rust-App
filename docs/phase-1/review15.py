from pathlib import Path
from PIL import Image, ImageChops
import numpy as np

root = Path(__file__).resolve().parent
for size, ref in [('wide','dashboard'),('compact','default')]:
    original = Image.open(root.parent/'phase-0'/'reference'/(ref+'.png')).convert('RGB')
    for trial in ['pose15','repeat15','verify15']:
        for path in (root/trial).glob(f'*-{size}-*.png'):
            img = Image.open(path).convert('RGB')
            assert img.size == original.size, (path, img.size)
            delta = ImageChops.difference(original,img)
            repeat = Image.open(root/'pose15'/f'dx12-{size}-no_vsync-paced.png').convert('RGB')
            print(trial,path.name,img.size,'MAE',np.asarray(delta).mean(),'vs first DX12',np.asarray(ImageChops.difference(img,repeat)).mean())
            if trial == 'repeat15' or (trial == 'verify15' and path.name.startswith('dx12')):
                overlay = Image.blend(original,img,0.5)
                overlay.save(path.with_name(size+'-overlay.png'))
                delta.save(path.with_name(size+'-diff.png'))
                sheet = Image.new('RGB',(img.width*2,img.height*2))
                for i,part in enumerate([original,img,overlay,delta.point(lambda x:min(x*4,255))]):
                    sheet.paste(part,(i%2*img.width,i//2*img.height))
                sheet.thumbnail((1100,810))
                sheet.save(path.with_name(size+'-review.png'))

