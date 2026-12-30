param([ValidatePattern("^[a-z0-9-]+$")][string]$Trial="visual",[switch]$MinimumFiles)
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4c/$Trial"))
New-Item -ItemType Directory $folder -ErrorAction Stop|Out-Null
foreach($name in "terminal","menu","burst","files","feed","min-files","min-feed","min-burst"){
 if($MinimumFiles -and $name -ne "min-files"){continue}
 $base=Join-Path $folder $name
 $size=if($name.StartsWith("min-")){"--minimum"}else{"--wide"}
 $vars=@{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";PROBE_OUT=$base;PROBE_SECONDS="1";PANEL_SAMPLE=$name.Replace("min-","");HUD_POSE="5"}
 $p=Start-Process $exe -ArgumentList "--shell",$size -WindowStyle Hidden -PassThru -Environment $vars -RedirectStandardError "$base.stderr"
 try{
 if(!$p.WaitForExit(25000) -or $p.ExitCode -ne 0 -or !(Test-Path "$base.png")){throw "Failed $name"}
 "$name complete"
 }finally{if(!$p.HasExited){$p.Kill()}}
}
