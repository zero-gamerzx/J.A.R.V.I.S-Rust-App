param([ValidatePattern("^[a-z0-9-]+$")][string]$Trial="poses")
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-3/$Trial"))
New-Item -ItemType Directory -Path $folder -ErrorAction Stop | Out-Null
function Save-HudPose($name,$state="IDLE",$widget=0,$layer=0,$pose="5"){
 $base=Join-Path $folder $name
 $envs=@{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";PROBE_OUT=$base;PROBE_SECONDS="1";HUD_POSE="$pose";HUD_STATE="$state";HUD_WIDGET="$widget";HUD_LAYER="$layer";SHELL_EPHEMERAL="1"}
 $options=@("--shell")
 if($widget -or $name -eq "focus" -or $name -like "motion-*"){$options+="--fixture-size"}
 if($name -eq "focus"){$options+="--focus"}
 if($name -eq "minimum"){$options+="--minimum"}
 $p=Start-Process $exe -ArgumentList $options -WindowStyle Hidden -PassThru -Environment $envs -RedirectStandardError "$base.stderr"
 try{
 if(!$p.WaitForExit(25000) -or $p.ExitCode -ne 0 -or !(Test-Path "$base.png")){throw "Failed $name"}
 "$name complete"
 }finally{if(!$p.HasExited){$p.Kill()}}
}
foreach($state in "IDLE","LISTENING","THINKING","SPEAKING","WEB_SEARCH","DEEP_RESEARCH","CODING","VISION_SCAN","MEMORY_SYNC","EXECUTING_TOOL","ALERT"){Save-HudPose $state $state}
foreach($n in 1..9){Save-HudPose "widget-$n" IDLE $n}
foreach($n in 1..4){Save-HudPose "layer-$n" VISION_SCAN 0 $n}
foreach($t in "0","0.225","0.45"){Save-HudPose "motion-$t" THINKING 0 0 $t}
Save-HudPose focus
Save-HudPose minimum
Save-HudPose repeat

$base=Join-Path $folder "sequence"
$p=Start-Process $exe -ArgumentList "--shell","--record-hud" -PassThru -WindowStyle Hidden -Environment @{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";PROBE_OUT=$base;HUD_STATE="IDLE";SHELL_EPHEMERAL="1"} -RedirectStandardError "$base.stderr"
try{
 if(!$p.WaitForExit(45000) -or $p.ExitCode -ne 0 -or !(Test-Path "$base.csv")){throw "Motion capture failed"}
}finally{if(!$p.HasExited){$p.Kill()}}
