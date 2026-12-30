$ErrorActionPreference='Stop'
foreach ($pass in 'reference','repeat'){
  $dir="docs/phase-0/$pass"
  $started=Get-Date
  $argsList=@('docs/phase-0/capture.cjs')
  if($pass -eq 'repeat'){$argsList+='--repeat'}
  $proc=Start-Process -FilePath node_modules/electron/dist/electron.exe -ArgumentList $argsList -WindowStyle Hidden -PassThru -RedirectStandardError "docs/phase-0/$pass.log"
  $deadline=(Get-Date).AddSeconds(45)
  while ((!(Test-Path "$dir/pids.txt") -or (Get-Item "$dir/pids.txt").LastWriteTime -lt $started) -and !$proc.HasExited -and (Get-Date) -lt $deadline){Start-Sleep -Milliseconds 250}
  if(Test-Path "$dir/pids.txt"){
    $pattern='^pid_(' + ((Get-Content "$dir/pids.txt") -join '|') + ')_'
    try {
      (Get-Counter '\GPU Engine(*)\Utilization Percentage' -SampleInterval 1 -MaxSamples 9).CounterSamples | Where-Object {$_.InstanceName -match $pattern -and $_.CookedValue -gt 0} | Select-Object Timestamp,InstanceName,CookedValue | Export-Csv "$dir/gpu.csv" -NoTypeInformation
    } catch {Write-Warning $_}
  }
  $proc.WaitForExit()
  "$pass $($proc.ExitCode)"
  if ($proc.ExitCode -ne 0){break}
}

