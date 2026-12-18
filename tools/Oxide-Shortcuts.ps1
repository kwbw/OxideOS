#Requires -Version 5.1
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('Create','Remove')][string]$Action,
 [Parameter(Mandatory)][string]$Package,
 [string]$Destination=[Environment]::GetFolderPath('DesktopDirectory'),
 [ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$ExpectedHash
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
$bundle=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Package)
$folder=Get-Item -LiteralPath $Destination
if (!$folder.PSIsContainer -or $folder.PSProvider.Name -ne 'FileSystem') {throw 'Select a local folder'}
if($Action -eq 'Create'){
 if(!$ExpectedHash -or (Get-FileHash -LiteralPath (Join-Path $bundle 'PACKAGE.sha256')).Hash -ne $ExpectedHash){throw 'Check the hash from the GitHub run'}
 $manifest=Get-Content -LiteralPath (Join-Path $bundle 'PACKAGE.sha256') -Encoding UTF8
}
$wsh=New-Object -ComObject WScript.Shell
$plan=foreach($name in 'Files','Photos','Writer','Browser','Monitor','Crystal Dock'){
 $dock=$name -eq 'Crystal Dock'
 $exe=if($dock){'oxide-start.exe'}else{"oxide-$($name.ToLowerInvariant()).exe"}
 $target=Join-Path $bundle $exe
 $arguments=if($dock){'--dock'}else{''}
 $path=Join-Path $folder.FullName "Oxide $name.lnk"
 $desc="OxideOS Crystal - $name"
 if($Action -eq 'Create'){
  $digest=(Get-FileHash -LiteralPath $target).Hash
  if($manifest -cnotcontains "$digest  $exe"){throw "Checksum mismatch: $exe"}
 }
 $exists=Test-Path -LiteralPath $path
 if($exists){
  if((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Unexpected link'}
  $old=$wsh.CreateShortcut($path)
  if($old.TargetPath -ne $target -or $old.Arguments -ne $arguments -or $old.Description -ne $desc -or $old.WorkingDirectory -ne $bundle){
   throw "Preserving an unrelated shortcut: $path"
  }
 }
 [pscustomobject]@{Path=$path;Target=$target;Args=$arguments;Description=$desc;Exists=$exists}
}
foreach($entry in $plan){
 if($Action -eq 'Create' -and !$entry.Exists){
  $shortcut=$wsh.CreateShortcut($entry.Path)
  $shortcut.TargetPath=$entry.Target
  $shortcut.Arguments=$entry.Args
  $shortcut.WorkingDirectory=$bundle
  $shortcut.IconLocation=$entry.Target+',0'
  $shortcut.Description=$entry.Description
  $shortcut.Save()
 }elseif($Action -eq 'Remove' -and $entry.Exists){
  Remove-Item -LiteralPath $entry.Path
 }
}
"Oxide shortcuts: $Action completed"
