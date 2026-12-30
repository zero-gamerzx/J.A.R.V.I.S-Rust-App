param([ValidatePattern("^[a-z0-9-]+$")][string]$Trial="visual")
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4d/$Trial"))
New-Item -ItemType Directory $folder -ErrorAction Stop|Out-Null
$names=@("Text-to-Speech","Speech-to-Text","Translator","Digital-Documentation")
foreach($name in ($names+@("min-Text-to-Speech","min-Speech-to-Text","min-Translator","min-Digital-Documentation","notes"))){
 $index=$names.IndexOf($name.Replace("min-",""))
 if($name -eq "notes"){$index=3}
 $base=Join-Path $folder $name
 $size=if($name.StartsWith("min-")){"--minimum"}else{"--wide"}
 $vars=@{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";PROBE_OUT=$base;PROBE_SECONDS="1";MODULE_INDEX="$index";MODULE_NOTES=$null;HUD_POSE="5"}
 if($name -eq "notes"){$vars.MODULE_NOTES="1"}
 $p=Start-Process $exe -ArgumentList "--shell",$size -WindowStyle Hidden -PassThru -Environment $vars -RedirectStandardError "$base.stderr"
 try{
 if(!$p.WaitForExit(25000) -or $p.ExitCode -ne 0 -or !(Test-Path "$base.png")){throw "Failed $name"}
 "$name complete"
 }finally{if(!$p.HasExited){$p.Kill()}}
}
