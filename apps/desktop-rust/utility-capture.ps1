param([ValidatePattern("^[a-z0-9-]+$")][string]$Trial="final",[switch]$Quick,[switch]$Review,[switch]$Polish)
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4a/$Trial"))
New-Item -ItemType Directory -Path $folder -ErrorAction Stop | Out-Null
function Save-Utility($name,$page,$index=0,$size="--fixture-size",$samples=$false){
 $base=Join-Path $folder $name
 $envs=@{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";PROBE_OUT=$base;PROBE_SECONDS="1";UTILITY_PAGE=$page;UTILITY_INDEX="$index";UTILITY_SAMPLES=$null;HUD_POSE="5"}
 if($name -eq "chart-b"){$envs.HUD_POSE="7"}
 if($samples){$envs.UTILITY_SAMPLES="1"}
 $p=Start-Process $exe -ArgumentList "--shell",$size -WindowStyle Hidden -PassThru -Environment $envs -RedirectStandardError "$base.stderr"
 try{
 if($name -eq "scrolled"){
 $h=Wait-ProbeWindow $p
 Start-Sleep -Milliseconds 1500
 [ProbeWindow]::Key($h,34,81)
 }
 if(!$p.WaitForExit(25000) -or $p.ExitCode -ne 0 -or !(Test-Path "$base.png")){throw "Failed $name"}
 "$name complete"
 }finally{if(!$p.HasExited){$p.Kill()}}
}
if($Polish){
 Save-Utility phone PHONE 0 --wide
 Save-Utility NEW-DEVICE PHONE 1
 Save-Utility small-phone PHONE 1 --minimum
 Save-Utility settings-api-keys SETTINGS 4 --wide
 return
}
if($Review){
 Save-Utility settings-appearance SETTINGS 1 --wide
 Save-Utility small SETTINGS 1 --minimum
 Save-Utility chart-b 'TASK MANAGER' 1 --fixture-size $true
 Save-Utility scrolled Apps 0 --fixture-size $true
 return
}
Save-Utility settings-general SETTINGS 0 --wide
Save-Utility Performance 'TASK MANAGER' 1
Save-Utility Create-Manual-Note NOTES 1
Save-Utility NEW-DEVICE PHONE 1
Save-Utility qr GALLERY 3 --fixture-size $true
Save-Utility apps Apps 0 --wide
Save-Utility gallery GALLERY 0 --wide
if($Quick){return}
Save-Utility notes NOTES 0 --wide
Save-Utility phone PHONE 0 --wide
Save-Utility task-manager 'TASK MANAGER' 0 --wide
$sections='general','appearance','ai-parameters','behaviors','api-keys','permissions','security','about'
foreach($i in 1..7){Save-Utility ("settings-"+$sections[$i]) SETTINGS $i --wide}
$tasks='Processes','Performance','Startup-Apps','Users','Details','Services'
foreach($i in 2..5){Save-Utility $tasks[$i] 'TASK MANAGER' $i}
Save-Utility chart 'TASK MANAGER' 1 --fixture-size $true
Save-Utility app-list Apps 0 --fixture-size $true
Save-Utility images GALLERY 0 --fixture-size $true
Save-Utility ridge GALLERY 1 --fixture-size $true
Save-Utility night GALLERY 2 --fixture-size $true
Save-Utility small SETTINGS 1 --minimum
Save-Utility small-phone PHONE 1 --minimum
