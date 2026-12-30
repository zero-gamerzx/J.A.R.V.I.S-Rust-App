# Read one JSON request as data. Do not evaluate the text or interpret it as markup.
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$reader=[IO.StreamReader]::new([Console]::OpenStandardInput(),[Text.Encoding]::UTF8)
$request=$reader.ReadLine()|ConvertFrom-Json
Add-Type -AssemblyName System.Speech
$memory=$request.mode -eq 'test'
if($memory -or $request.mode -eq 'speak'){
 $voice=New-Object System.Speech.Synthesis.SpeechSynthesizer
 try{
  $installed=@($voice.GetInstalledVoices()|Where-Object Enabled|ForEach-Object VoiceInfo)
  $selected=$installed|Where-Object {$_.Name -eq $request.voice -or $_.Name -eq ($request.voice+' Desktop')}|Select-Object -First 1
  if(!$selected -and $request.language){
   $selected=$installed|Where-Object {$_.Culture.TwoLetterISOLanguageName -eq $request.language}|Select-Object -First 1
  }
  if(!$selected){exit 3}
  $voice.SelectVoice($selected.Name)
  $voice.Rate=$request.rate
  $voice.Volume=$request.volume
  $text=[Security.SecurityElement]::Escape($request.text)
  $pitch=$request.pitch
  $xml="<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='$($selected.Culture.Name)'><prosody pitch='$pitch%'>$text</prosody></speak>"
  if($memory){
   $stream=[IO.MemoryStream]::new()
   $voice.SetOutputToWaveStream($stream)
   $voice.SpeakSsml($xml)
   $voice.SetOutputToNull()
   if($stream.Length -le 44){exit 5}
   $stream.Position=0
  }else{
   $voice.SetOutputToDefaultAudioDevice()
   $prompt=$voice.SpeakSsmlAsync($xml)
   [Console]::WriteLine('ready')
   $cmd=$reader.ReadLineAsync()
   while(!$prompt.IsCompleted){
    if($cmd.Wait(50)){
     if($null -eq $cmd.Result){break}
     if($cmd.Result -eq 'pause'){$voice.Pause()}
     if($cmd.Result -eq 'resume'){$voice.Resume()}
     $cmd=$reader.ReadLineAsync()
    }
   }
   exit 0
  }
 }finally{$voice.Dispose()}
}
$recognizer=[System.Speech.Recognition.SpeechRecognitionEngine]::InstalledRecognizers()|Where-Object {$_.Culture.Name -eq $request.dialect}|Select-Object -First 1
if(!$recognizer){exit 4}
$engine=[System.Speech.Recognition.SpeechRecognitionEngine]::new($recognizer)
try{
 $engine.LoadGrammar([System.Speech.Recognition.DictationGrammar]::new())
 if($memory){$engine.SetInputToWaveStream($stream)}elseif($request.mode -eq 'listen'){$engine.SetInputToDefaultAudioDevice()}else{exit 5}
 [Console]::WriteLine('ready')
 $closed=$reader.ReadLineAsync()
 do{
  $result=$engine.Recognize([TimeSpan]::FromSeconds(8))
  if($result){[Console]::WriteLine('text '+$result.Text)}
 }while($request.continuous -and !$memory -and !$closed.IsCompleted)
}finally{$engine.Dispose()}
