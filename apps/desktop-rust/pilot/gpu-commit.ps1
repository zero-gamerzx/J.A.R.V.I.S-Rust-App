function Initialize-GpuSampler {
 cargo build --locked --offline --manifest-path "$PSScriptRoot/vk-probe/Cargo.toml" --target-dir "$PSScriptRoot/../target/vkprobe" --bin gpu-usage
 if($LASTEXITCODE){throw 'GPU sampler build failed'}
}
# Use kernel accounting only when all active GPU instances match the queried adapter.
function Read-GpuCommit($Process,$Memory) {
 $line=& "$PSScriptRoot/../target/vkprobe/debug/gpu-usage.exe" $Process.Id
 if($LASTEXITCODE -or $line -notmatch '^([1-9][0-9]*),([1-9][0-9]*),(luid_0x[0-9a-f]{8}_0x[0-9a-f]{8})$'){throw 'Missing kernel GPU sample'}
 $luid=$Matches[3]
 $result=@{Committed=[long]$Matches[1];Usage=[long]$Matches[2]}
 if(!$Memory -or @($Memory|Where-Object {$_.Name -notlike "pid_$($Process.Id)_${luid}_phys_0"}).Count){throw 'GPU adapter mismatch'}
 return $result
}
function Assert-GpuGrowth($Initial,$Current) {
 foreach($key in 'Committed','Usage'){
  if(!$Initial[$key] -or !$Current[$key]){throw "Missing GPU $key"}
  if($Current[$key]-$Initial[$key] -gt 512MB){throw "GPU $key growth exceeded 512 MiB"}
 }
}
