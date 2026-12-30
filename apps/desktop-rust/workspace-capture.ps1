param([ValidatePattern("^[a-z0-9-]+$")][string]$Trial="review",[switch]$RestoreOnly)
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4b/$Trial"))
New-Item -ItemType Directory -Path $folder -ErrorAction Stop | Out-Null
function Save-Workspace($name,$page,$index=0,$size="--fixture-size",$samples=$false){
 $base=Join-Path $folder $name
 $envs=@{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";PROBE_OUT=$base;PROBE_SECONDS="1";WORKSPACE_MODE="$page";CHAT_SAMPLE=$null;HUD_POSE="5"}

 if($name -eq "restored"){$envs.PROBE_SECONDS="8"}
 if($samples){$envs.CHAT_SAMPLE="1"}
 $p=Start-Process $exe -ArgumentList "--shell",$size -WindowStyle Hidden -PassThru -Environment $envs -RedirectStandardError "$base.stderr"
 try{
 if($name -in "scrolled","bottom","restored","source"){
 $h=Wait-ProbeWindow $p
 Start-Sleep -Milliseconds 1500
 if($name -eq "scrolled"){[ProbeWindow]::Key($h,34,81)}
 elseif($name -eq "source"){[ProbeWindow]::Key($h,116,63)}
 else{
 [ProbeWindow]::Key($h,35,79)
 if($name -eq "restored"){
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 foreach($target in "scroll 100%","Code Workspace","Cowork","Normal Chat"){
 if($target -ne "scroll 100%"){[ProbeWindow]::Key($h,115,62)}
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{Start-Sleep -Milliseconds 100;$title=$root.Current.Name}until($title.Contains($target) -or $timer.Elapsed.TotalSeconds -gt 2)
 if(!$title.Contains($target)){throw "Expected $target in $title"}
 $title|Add-Content "$base-states.txt"
 }
 }
 }
 }
 if(!$p.WaitForExit(25000) -or $p.ExitCode -ne 0 -or !(Test-Path "$base.png")){throw "Failed $name"}
 "$name complete"
 }finally{if(!$p.HasExited){$p.Kill()}}
}
if($RestoreOnly){Save-Workspace restored 0 0 --wide $true;return}
foreach($mode in 0..2){
 Save-Workspace @("Normal-Chat","Code-Workspace","Cowork")[$mode] $mode 0 --wide
 Save-Workspace "min-$mode" $mode 0 --minimum
}
Save-Workspace history 0 0 --wide $true
Save-Workspace scrolled 0 0 --wide $true
foreach($name in "bottom","restored","source"){Save-Workspace $name 0 0 --wide $true}
