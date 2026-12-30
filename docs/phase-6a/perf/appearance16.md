# Phase 6A Appearance follow-up

The release build uses a two-column preset grid on wide windows, stacked presets on narrower windows, palette previews and a header reset action. Preference actions are unchanged. The revision 12 package remains unchanged.

[Comparison viewer](review16.html) · [Reference scores](visual16.md) · [Rust tests](test16.log)

The Matrix theme at 1920 × 1032 improved from 12.930 to 10.903 mean absolute RGB channel error out of 255. Typography, icons and custom color controls still differ. The 400 × 620 capture shows stacked presets and a visible active label.

All 522 PNGs passed dimension and integrity checks. The viewer test covered 29 pairs, four modes and 522 links. The wide and 200% repeats matched all 174 original captures byte for byte. Formatting and strict release Clippy passed. 36 active Rust tests passed and one was ignored. This layout change introduced no new behavior migration unit.

Only one physical display is available. The 125%, 150% and 200% runs simulate scale. They cannot validate moving a window between monitors. Existing GPU and latency evidence applies to earlier builds. Additional hardware coverage and visual acceptance remain open.

The historical comparison flagged four additional images near the pointer. Running the unchanged revision 12 executable under the same conditions reproduced all four. Across the 174 control captures, all 168 outside Appearance matched byte for byte. Only the six Appearance captures changed.
