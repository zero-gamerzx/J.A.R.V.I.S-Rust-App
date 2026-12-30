from PIL import Image
from pathlib import Path
import sys
names=['Text-to-Speech','Speech-to-Text','Translator','Digital-Documentation']
sheet=Image.new('RGB',(1400,752))
for i,n in enumerate(names):
 a=Image.open(Path(sys.argv[1])/(n+'.png')).convert("RGB")
 sheet.paste(a.resize((700,376)),(700*(i%2),376*(i//2)))
sheet.save(sys.argv[2]+'.jpg',quality=95)
