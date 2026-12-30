from pathlib import Path
import filecmp
from PIL import Image,ImageChops
root = Path(__file__).resolve().parents[2] / 'phase-5'
current = root / 'appearance16'
previous = root / 'device15'
files = sorted(current.glob('*.png'))
assert len(files) == 522
changed = []
for f in files:
    old = previous / f.name
    if not filecmp.cmp(f,old,shallow=False):
        with Image.open(f) as a, Image.open(old) as b:
            if ImageChops.difference(a.convert('RGB'), b.convert('RGB')).getbbox():
                changed.append(f.name)
print(len(changed), 'changed RGB renders')
print('Outside Appearance:', [f for f in changed if not f.endswith('-settings-appearance.png')])
