"""Ensure Rust Anything runs the actual desktop classification logic."""
from pathlib import Path
import sys

root = Path(__file__).resolve().parent
app = root.parents[2] / "apps/desktop-rust/src"
rs = (app / "hud.rs").read_text(encoding="utf8")
pieces = [("pub const STATES", "const COLORS"), ("fn normalize", "fn detail"), ("fn classify", "fn resolve")]
source = chr(10).join(rs[rs.index(a):rs.index(b)].strip() for a,b in pieces) + chr(10)
port = root / "rust/state-rs/src/port.rs"
if "--sync" in sys.argv:
    text=port.read_text(encoding="utf8")
    port.write_text(text[:text.index("pub const STATES")] + source + "\n" + text[text.index("pub fn state_name"):],encoding="utf8")
assert source in port.read_text(encoding="utf8")
assert (app / "beat.rs").read_bytes() == (root.parent / "behavior/rust/beat-rs/src/beat.rs").read_bytes()
print("Native heartbeat, canonical states, normalization and tool classification match the replay sources.")
