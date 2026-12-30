param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial="input",[ValidateSet('dx12','vulkan')][string]$Backend="dx12")
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-3/$Trial"))
New-Item -ItemType Directory -Path $folder -ErrorAction Stop | Out-Null
function Measure-HudChange($name,$key,$scan,$sample,$expected){
 Start-Sleep -Milliseconds 180
 [ProbeWindow]::Locate($h)
 $x=[ProbeWindow]::pt.x-15
 $y=[ProbeWindow]::pt.y-15
 $rect=[WindowCheck+Rect]::new()
 $before=[ProbeWindow]::GetPixel($dc,($x+237),($y+55))
 $watch=[Diagnostics.Stopwatch]::StartNew()
 [ProbeWindow]::Key($h,$key,$scan)
 do{
  if($sample -eq "header"){
   $value=[ProbeWindow]::GetPixel($dc,($x+237),($y+55))
   $ok=($value -ne $before -and $value -ne [uint32]::MaxValue)
  }elseif($sample -eq "weather"){
   $value=[ProbeWindow]::GetPixel($dc,($x+220),($y+225))
   $ok=($value -ne [uint32]::MaxValue -and (($value -shr 16) -gt 160) -eq $expected)
  }else{
   [void][WindowCheck]::GetClientRect($h,[ref]$rect)
   $ok=($rect.right -eq $expected)
  }
  if(!$ok){[Threading.Thread]::Sleep(1)}
 }until($ok -or $watch.ElapsedMilliseconds -gt 1600)
 $ms=$watch.Elapsed.TotalMilliseconds
 if(!$ok){throw "No $sample change for $name"}
 Start-Sleep -Milliseconds 100
 $p.Refresh()
 $title=$p.MainWindowTitle
 $want=switch($name){'tab'{'TASK MANAGER'} 'mini'{'Overlay'} 'open'{'Widget 1'} default{'DASHBOARD'}}
 if(!$title.Contains($want)){throw "Unexpected state $title for $name"}
 [pscustomobject]@{action=$name;metric=$sample;ms=$ms;title=$title} | Export-Csv -Append -NoTypeInformation "$folder/input.csv"
}
$p=Start-Process $exe -ArgumentList '--shell' -PassThru -WindowStyle Hidden -Environment @{SHELL_EPHEMERAL='1';WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync'} -RedirectStandardError "$folder/input.stderr"
try{
 $h=Wait-ProbeWindow $p
 Start-Sleep -Seconds 3
 [void][ProbeWindow]::SetWindowPos($h,[IntPtr](-1),0,0,0,0,3)
 $dc=[ProbeWindow]::GetDC([IntPtr]::Zero)
 try{
  foreach($i in 1..20){
   Measure-HudChange tab 117 64 header 0
   Measure-HudChange home 27 1 header 0
   Measure-HudChange open 118 65 weather $true
   Measure-HudChange close 27 1 weather $false
   Measure-HudChange mini 121 68 width 368
   Measure-HudChange restore 121 68 width 900
   [ProbeWindow]::Key($h,115,62)
  }
 }finally{[void][ProbeWindow]::ReleaseDC([IntPtr]::Zero,$dc)}
}finally{if(!$p.HasExited){[void]$p.CloseMainWindow();if(!$p.WaitForExit(5000)){$p.Kill();throw "Close timeout"}}}
