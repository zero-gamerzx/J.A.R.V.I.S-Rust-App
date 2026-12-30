from pathlib import Path
import json

root=Path(__file__).resolve().parent
port=(root/"behavior/rust/utility-rs/src/port.rs").read_text()
app=(root.parents[1]/"apps/desktop-rust/src/utility_rules.rs").read_text()
assert port.startswith(app.strip())
assert (root/"behavior/gate.txt").read_text().strip().endswith("Gate passed.")
keys=(root/"keys2.txt").read_text().splitlines()
assert len(keys)==44 and all(" verified in " in line for line in keys)
prefs=json.loads((root/"keys2/JarvisRustPreview/utility-v1.json").read_text())
assert prefs["custom"] and prefs["hidden"]==[True,False,False,False,False,False]
assert not {"notes","pin","token","address","port","samples"}.intersection(prefs)
assert "Custom" in keys[-1] and "0 notes" in keys[-1]
print("Bridge source matches utility_rules.rs. Gate passed.")
print(len(keys),"keyboard and restart assertions. Preview preferences isolated.")
