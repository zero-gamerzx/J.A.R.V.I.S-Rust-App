# Build a separate, single-window DX12 statistics diagnostic without changing
# the project lockfile, Cargo registry sources or regular release executable.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$tree=(New-Item -ItemType Directory "$root/target/trace-$([guid]::NewGuid())").FullName
$hostTriple = (rustc -vV | Select-String "^host: ").Line.Substring(6)
$meta=cargo metadata --filter-platform $hostTriple --locked --offline --format-version 1 --manifest-path "$root/Cargo.toml" | ConvertFrom-Json
if($LASTEXITCODE){throw 'Cargo metadata unavailable'}
$dep=@($meta.packages | Where-Object {$_.name -eq 'wgpu-hal' -and $_.version -eq '27.0.4'})
if($dep.Count -ne 1){throw 'Check DXGI instrumentation against current wgpu-hal'}
Copy-Item (Split-Path $dep[0].manifest_path) "$tree/hal" -Recurse
foreach($file in 'Cargo.lock','Cargo.toml','src','icons','vendor'){Copy-Item "$root/$file" $tree -Recurse}
Add-Content "$tree/Cargo.toml" "`nwgpu-hal={path='hal'}"
$source="$tree/hal/src/dx12/mod.rs"
$code=Get-Content $source -Raw
$anchor='            .into_device_result("Present")?;'
if($code.Split($anchor).Count -ne 2){throw 'Unexpected presentation source'}
$code.Replace($anchor,$anchor+"`n"+(Get-Content "$PSScriptRoot/stats14-snippet.txt" -Raw))|Set-Content $source -NoNewline
cargo build --release --offline --manifest-path "$tree/Cargo.toml" --target-dir "$tree/build" --bin jarvis-probe
if($LASTEXITCODE){throw 'Diagnostic build failed'}
"Diagnostic executable $tree/build/release/jarvis-probe.exe"
