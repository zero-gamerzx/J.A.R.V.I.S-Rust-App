"""Compare the forced Electron renderer state with the original and revised overlays."""
import sys
from pathlib import Path
from PIL import Image, ImageChops, ImageStat

here = Path(__file__).resolve().parent
root = here.parents[1] / 'phase-5'
def read(path):
    with Image.open(path) as img:
        if img.size != (368, 64):
            raise ValueError(path)
        return img.convert('RGBA')

reference = read(here / 'electron-overlay.png')
def error(image, background):
    def composite(layer):
        return Image.alpha_composite(Image.new('RGBA', layer.size, background), layer).convert('RGB')
    diff = ImageChops.difference(composite(reference), composite(image))
    return sum(ImageStat.Stat(diff).mean) / 3

regressions = []
for theme in range(3):
    name = f'fixture-{theme}-overlay.png'
    current = read(root / sys.argv[1] / name)
    if current.getchannel("A").getextrema() != reference.getchannel("A").getextrema():
        raise SystemExit(f"Alpha range differs from Electron for {name}")
    for background in ('#050505', 'black', 'white'):
        old = error(read(root / 'pilot3-visual' / name), background)
        new = error(current, background)
        print(f'{name} on {background} RGB mean absolute error {old:.4f} -> {new:.4f} of 255')
        if new >= old:
            regressions.append((name, background))
if regressions:
    raise SystemExit(f'No improvement on {regressions}')
