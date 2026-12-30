# A private, loopback-only model server for a single request. Never pull models.
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$reader=[IO.StreamReader]::new([Console]::OpenStandardInput(),[Text.Encoding]::UTF8)
$payload=$reader.ReadLine()
$exe=Join-Path $env:USERPROFILE 'AppData/Local/Programs/Ollama/ollama.exe'
if(!(Test-Path -LiteralPath $exe)){exit 3}
$listener=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
$listener.Start()
$port=$listener.LocalEndpoint.Port
$listener.Stop()
$env:OLLAMA_HOST="127.0.0.1:$port"
$env:OLLAMA_NO_CLOUD='1'
$env:OLLAMA_NUM_PARALLEL='1'
$env:OLLAMA_DEBUG='0'
$env:LOCALAPPDATA=Join-Path $env:USERPROFILE 'AppData/Local'
Add-Type -AssemblyName System.Net.Http
$handler=[Net.Http.HttpClientHandler]::new()
$handler.UseProxy=$false
$handler.AllowAutoRedirect=$false
$client=[Net.Http.HttpClient]::new($handler)
$client.Timeout=[TimeSpan]::FromSeconds(360)
$url="http://127.0.0.1:$port/api"
$server=Start-Process $exe -ArgumentList 'serve' -WindowStyle Hidden -PassThru
try{
 $tags=$null
 for($i=0;$i -lt 40 -and !$server.HasExited;$i++){
  try{$tags=$client.GetStringAsync("$url/tags").GetAwaiter().GetResult()|ConvertFrom-Json;break}catch{Start-Sleep -Milliseconds 150}
 }
 if($server.HasExited -or !$tags){exit 5}
 if('qwen3:4b' -notin $tags.models.name){exit 4}
 while($null -ne $payload -and !$server.HasExited){
 $body=[Net.Http.StringContent]::new($payload,[Text.Encoding]::UTF8,'application/json')
 $response=$client.PostAsync("$url/generate",$body).GetAwaiter().GetResult()
 if(!$response.IsSuccessStatusCode){exit 6}
 [Console]::WriteLine($response.Content.ReadAsStringAsync().GetAwaiter().GetResult())
 $response.Dispose()
 $body.Dispose()
 $payload=$reader.ReadLine()
 }
}finally{
 $client.Dispose()
 if(!$server.HasExited){
  # This child was started above on a dedicated port. Include only its own runners.
  & "$env:SystemRoot\System32\taskkill.exe" /PID $server.Id /T /F | Out-Null
  [void]$server.WaitForExit(5000)
 }
}
