. "$PSScriptRoot/probe-window.ps1"
if(!('EditProbe' -as [type])){
 Add-Type -CompilerOptions "/nowarn:1701" -ReferencedAssemblies Accessibility -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using Accessibility;
public static class EditProbe {
 [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
 [DllImport("oleacc.dll")] static extern int AccessibleObjectFromWindow(IntPtr h,uint obj,ref Guid iid,[MarshalAs(UnmanagedType.Interface)] out IAccessible result);
 public static string Verify(IntPtr child,string sample){
  if(child==IntPtr.Zero)throw new Exception("Missing edit field");
  Guid iid=typeof(IAccessible).GUID;
  IAccessible field;
  Marshal.ThrowExceptionForHR(AccessibleObjectFromWindow(child,0xfffffffc,ref iid,out field));
  field.set_accValue(0,sample);
  if(field.get_accValue(0)!=sample)throw new Exception("Value round trip failed");
  return "MSAA name "+field.get_accName(0)+", role "+field.get_accRole(0)+", value round trip passed";
 }
}
"@
}
$p=Start-Process $exe -PassThru -WindowStyle Hidden -RedirectStandardError "$PSScriptRoot/../../.data/native-errors.txt"
try {
 Start-Sleep -Seconds 3
 $p.Refresh()
 $h=Wait-ProbeWindow $p
 [void][ProbeWindow]::SetForegroundWindow($h)
 Start-Sleep -Milliseconds 400
 [ProbeWindow]::Key($h,115,62)
 Start-Sleep -Seconds 1
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 $all=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition)
 $edits=@($all | Where-Object {$_.Current.ClassName -eq 'Edit'})
 "UI Automation edit controls: $($edits.Count)"
 if($edits.Count -ne 2){throw 'Expected two edit fields'}
 if(($edits | ForEach-Object {$_.Current.AutomationId} | Sort-Object) -join ',' -ne '202,204'){throw 'Unexpected or duplicate edit IDs'}
 foreach($e in $edits){
  $id=[int]$e.Current.AutomationId
  $sample=if($id -eq 204){"abc`r`nবাংলা 日本語"}else{'abc'}
  $name=if($id -eq 204){'Multiline'}else{'Single line'}
  if($e.Current.Name -cne $name -or !$e.Current.IsEnabled -or !$e.Current.IsKeyboardFocusable){
   throw "Expected enabled, keyboard-focusable $name field, got '$($e.Current.Name)'"
  }
  [EditProbe]::Verify([EditProbe]::GetDlgItem($h,$id),$sample)
  if($id -eq 204){
   # Windows multiline EDIT exposes document text through TextPattern.
   $text=$e.GetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern)
   $actual=$text.DocumentRange.GetText(-1)
   if($actual.Replace("`r`n","`n") -cne $sample.Replace("`r`n","`n")){
    throw "Multiline document mismatch: $($actual.Length) characters"
   }
   "ID $id UI Automation TextPattern multiline Unicode read passed"
  }else{
   $value=$e.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
   if($value.Current.IsReadOnly -or $value.Current.Value -cne $sample){throw 'Single-line UIA read failed'}
   $value.SetValue('日本語 বাংলা')
   if($value.Current.Value -cne '日本語 বাংলা'){throw 'Single-line UIA write failed'}
   "ID $id UI Automation ValuePattern Unicode round trip passed"
  }
 }
} finally { if(!$p.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0);[void]$p.WaitForExit(3000)} }

