from PIL import Image
import numpy as np
from pathlib import Path
root=Path(__file__).resolve().parent
sheet=Image.new('RGB',(1200,4*323))
for i,n in enumerate(['Normal-Chat','Code-Workspace','Cowork','history']):
    p=root/'review'/f'{n}.png'
    assert p.exists()
    a=Image.open(p).convert('RGB')
    b=Image.open(root/'../phase-0/reference'/p.name if i<3 else root/'final/scrolled.png').convert('RGB')
    print(n,a.size,b.size,abs(np.array(a,dtype=float)-np.array(b)).mean())
    for j,img in enumerate([b,a]):sheet.paste(img.resize((600,323)),(600*j,i*323))
sheet.save(root/'review.jpg',quality=93)


def pixels(name):
    folder="restore" if name=="restored" and (root/"restore/restored.png").exists() else "review"
    return np.array(Image.open(root/folder/f'{name}.png').convert("RGB"),dtype=np.int16)
bottom=pixels("bottom")
for n in ("history","restored","source"):
    print("bottom vs",n,np.any(abs(bottom[150:]-pixels(n)[150:])>20,axis=2).sum(),"pixels over 20")
for i in range(3):
    assert pixels(f"min-{i}").shape==(620,400,3)
