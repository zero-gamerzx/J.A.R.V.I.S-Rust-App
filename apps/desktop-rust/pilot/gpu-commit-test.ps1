# Check both growth limits independently. A missing sample must never pass.
. "$PSScriptRoot/gpu-commit.ps1"
$initial=@{Committed=1MB;Usage=1MB}
Assert-GpuGrowth $initial @{Committed=513MB;Usage=513MB}
foreach($key in 'Committed','Usage'){
 foreach($invalid in 0,($initial[$key]+512MB+1)){
  $current=$initial.Clone()
  $current[$key]=$invalid
  $caught=$false
  try{Assert-GpuGrowth $initial $current}catch{
   if($_.Exception.Message -notlike "*$key*"){throw}
   $caught=$true
  }
  if(!$caught){throw "Accepted invalid $key $invalid"}
 }
}
'Both limits and missing readings checked'
