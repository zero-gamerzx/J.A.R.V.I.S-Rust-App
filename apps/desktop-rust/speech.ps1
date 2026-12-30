# Exercise the Windows speech engine entirely in memory. No playback or microphone.
$ErrorActionPreference='Stop'
$voice=New-Object -ComObject SAPI.SpVoice
$stream=New-Object -ComObject SAPI.SpMemoryStream
$voice.AudioOutputStream=$stream
[void]$voice.Speak('Local rendering test',0)
$bytes=$stream.GetData().Length
if(!$bytes){throw 'Speech stream was empty'}
"Installed voices $($voice.GetVoices().Count)"
"Synthetic speech bytes $bytes"
"Installed recognizers $((New-Object -ComObject SAPI.SpInprocRecognizer).GetRecognizers().Count)"
