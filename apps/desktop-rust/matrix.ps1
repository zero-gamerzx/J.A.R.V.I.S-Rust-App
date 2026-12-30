param([ValidateSet('vsync','no_vsync')][string]$PresentMode='no_vsync',[ValidateSet('dx12','vulkan')][string]$Backend='dx12',[switch]$ParkWindow,[ValidatePattern('^[a-z0-9-]+$')][string]$Trial='matrix',[string]$Binary="target/release/jarvis-probe.exe",[ValidateSet("wide","fixture","minimum","125","150","200")][string[]]$Cases=@("wide","fixture","minimum","125","150","200"))
$ErrorActionPreference='Stop'
if($ParkWindow){
 . "$PSScriptRoot/probe-window.ps1"
 Add-Type -AssemblyName System.Windows.Forms
 $bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
}
$exe=(Resolve-Path (Join-Path $PSScriptRoot $Binary)).Path
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-5/$Trial"))
New-Item -ItemType Directory $folder|Out-Null
foreach($case in $Cases){
 $base=Join-Path $folder $case
 $scale=if($case -match '^\d+$'){([double]$case/100).ToString([cultureinfo]::InvariantCulture)}else{'1'}
 $size=if($case -eq 'minimum'){'--minimum'}elseif($case -eq 'fixture'){'--fixture-size'}else{'--wide'}
 $data=(New-Item -ItemType Directory "$base-data").FullName
 $vars=@{LOCALAPPDATA=$data;PROBE_OUT=$base;SCREEN_MATRIX='1';HUD_POSE='5';WGPU_BACKEND=$Backend.ToLowerInvariant();ICED_BACKEND='wgpu';ICED_PRESENT_MODE=$PresentMode;SHELL_SCALE=$scale}
 $p=Start-Process $exe -WindowStyle Hidden -PassThru -ArgumentList '--shell',$size -Environment $vars -RedirectStandardError "$base.stderr"
 if($ParkWindow){
  # The renderer captures its own surface. Keep only the left margin on
  # the test monitor so a real pointer cannot hover over a form field.
  $handle=Wait-ProbeWindow $p
  if(![ProbeWindow]::SetWindowPos($handle,[IntPtr]1,($bounds.Right-32),$bounds.Top,0,0,17)){throw 'Cannot position capture window'}
 }
 if(!$p.WaitForExit(210000)){throw "Matrix timeout for $case"}
 $images=@(Get-ChildItem $folder -Filter "$case-*.png")
 if($p.ExitCode -or $images.Count -ne 87){throw "$case exit $($p.ExitCode) count $($images.Count)"}
 "$case $($images.Count) screenshots"
}
