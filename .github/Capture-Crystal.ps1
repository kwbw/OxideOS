# Disposable GitHub-hosted Windows VM only. Never run on a workstation.
$ErrorActionPreference='Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') { throw 'Hosted Windows VM required' }
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class CrystalGuest {
 [DllImport("user32.dll")]
 public static extern bool IsWindowVisible(IntPtr window);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]
 public static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32.dll",EntryPoint="FindWindowW",CharSet=CharSet.Unicode)]
 public static extern IntPtr FindByClass(string cls,IntPtr title);
 [DllImport("user32.dll")]
 public static extern bool ShowWindow(IntPtr window,int mode);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]
 public static extern bool SystemParametersInfo(int action,int n,string value,int flags);
 [DllImport("user32.dll")]
 public static extern bool SetProcessDPIAware();
}
"@
[void][CrystalGuest]::SetProcessDPIAware()
function Save-Preview([string]$name) {
 $bounds=[Windows.Forms.Screen]::PrimaryScreen.Bounds
 $screen=[Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
 $g=[Drawing.Graphics]::FromImage($screen)
 try {
  $g.CopyFromScreen($bounds.Location,[Drawing.Point]::Empty,$bounds.Size)
  $screen.Save((Join-Path $pwd "captures/$name.png"),[Drawing.Imaging.ImageFormat]::Png)
  $width=[Math]::Min(1100,$screen.Width)
  $small=[Drawing.Bitmap]::new($screen,$width,[int]($width*$screen.Height/$screen.Width))
  $mem=[IO.MemoryStream]::new()
  try {
   $small.Save($mem,[Drawing.Imaging.ImageFormat]::Jpeg)
   $b64=[Convert]::ToBase64String($mem.ToArray())
   for ($i=0; $i -lt $b64.Length; $i+=3000) {
    Write-Output "PREVIEW-$name $($b64.Substring($i,[Math]::Min(3000,$b64.Length-$i)))"
   }
  } finally { $mem.Dispose(); $small.Dispose() }
 } finally { $g.Dispose(); $screen.Dispose() }
}
$bundle=(Get-Item portable).FullName
$argsLinks=@{Package=$bundle;ExpectedHash=(Get-FileHash portable/PACKAGE.sha256).Hash}
$old=(Get-ItemProperty 'HKCU:\Control Panel\Desktop').WallPaper
$apps=@()
$taskbar=[CrystalGuest]::FindByClass('Shell_TrayWnd',[IntPtr]::Zero)
if(![CrystalGuest]::IsWindowVisible($taskbar)){throw 'Expected native taskbar at startup'}
# Keep the runner's pre-existing System Properties dialog out of the frame.
$dialog=[CrystalGuest]::FindWindow('#32770','System Properties')
if($dialog -ne [IntPtr]::Zero){[void][CrystalGuest]::ShowWindow($dialog,0)}
try {
 ./tools/Oxide-Shortcuts.ps1 Create @argsLinks
 [void][CrystalGuest]::SystemParametersInfo(20,0,(Get-Item crystal.bmp).FullName,2)
 $shell=New-Object -ComObject Shell.Application
 $shell.MinimizeAll()
 Start-Sleep 1
 $dock=Start-Process -FilePath "$bundle\oxide-start.exe" -ArgumentList '--dock' -WindowStyle Normal -PassThru
 $apps+=$dock
 Start-Sleep 5
 if($dock.HasExited){throw 'Dock failed'}
 Save-Preview 'desktop'
 if([CrystalGuest]::IsWindowVisible($taskbar)){throw 'Native taskbar still visible'}
 $browser=Start-Process -FilePath "$bundle\oxide-browser.exe" -WindowStyle Normal -PassThru
 $apps+=$browser
 Start-Sleep 9
 if($browser.HasExited){throw 'Browser failed'}
 Save-Preview 'browser'
}finally{
 foreach($app in $apps){if(!$app.HasExited){[void]$app.CloseMainWindow();[void]$app.WaitForExit(4000)}}
 [void][CrystalGuest]::SystemParametersInfo(20,0,[string]$old,2)
 if($dialog -ne [IntPtr]::Zero){[void][CrystalGuest]::ShowWindow($dialog,8)}
 ./tools/Oxide-Shortcuts.ps1 Remove @argsLinks
 for($i=0;$i -lt 30 -and ![CrystalGuest]::IsWindowVisible($taskbar);$i++){Start-Sleep -Milliseconds 150}
 if(![CrystalGuest]::IsWindowVisible($taskbar)){throw 'Taskbar was not restored'}
}

# Exercise both the opt-out and recovery after abrupt termination.
foreach($mode in '--companion','--dock'){
 $instance=Start-Process -FilePath "$bundle\oxide-start.exe" -ArgumentList $mode -WindowStyle Normal -PassThru
 try{
  Start-Sleep 5
  if($instance.HasExited){throw "Unexpected exit in $mode"}
  $expectedVisible=$mode -eq '--companion'
  if([CrystalGuest]::IsWindowVisible($taskbar) -ne $expectedVisible){throw "Wrong visibility for $mode"}
 }finally{
  if(!$instance.HasExited){
   if($mode -eq '--dock'){$instance.Kill()}else{[void]$instance.CloseMainWindow()}
   if(!$instance.WaitForExit(5000)){throw 'Test Dock did not exit'}
  }
 }
 for($i=0;$i -lt 40 -and ![CrystalGuest]::IsWindowVisible($taskbar);$i++){Start-Sleep -Milliseconds 150}
 if(![CrystalGuest]::IsWindowVisible($taskbar)){throw "Recovery failed in $mode"}
 "Verified taskbar recovery for $mode"
}
