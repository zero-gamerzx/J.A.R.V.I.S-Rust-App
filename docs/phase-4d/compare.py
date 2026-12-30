from PIL import Image
from pathlib import Path
import numpy as np
root=Path(__file__).resolve().parent
out=Image.new('RGB',(1200,1292))
for i,n in enumerate(['Text-to-Speech','Speech-to-Text','Translator','Digital-Documentation']):
    ref=Image.open(root/'../phase-0/reference'/f'{n}.png').convert("RGB")
    out.paste(ref.resize((600,323)),(0,i*323))
    for trial in ['visual','final','review']:
        a=Image.open(root/trial/f'{n}.png').convert("RGB")
        assert a.size==ref.size==(1920,1032)
        print(n,trial,round(abs(np.array(a,dtype=np.int16)-np.array(ref)).mean(),3))
    out.paste(a.resize((600,323)),(600,i*323))
out.save(root/'review.jpg',quality=95)
