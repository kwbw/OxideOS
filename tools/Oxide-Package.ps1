#Requires -Version 5.1
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('Install','Rollback','Status','Launch')][string]$Action,
 [string]$Package,
 [ValidatePattern('^[a-fA-F0-9]{64}$')][string]$ExpectedHash,
 [string]$Root=(Join-Path $env:LOCALAPPDATA 'OxideOS\Packages')
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
$base=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Root)
$pointer=Join-Path $base 'active.json'
$legacy=@('oxide-files.exe','oxide-monitor.exe','oxide-photos.exe','oxide-start.exe')
$apps=$legacy+@('oxide-writer.exe','oxide-browser.exe')
$extras=@('PRUEBA-VM.md','VERSION.txt','SHA256SUMS.txt','Muestras\01 - Horizonte.png','Muestras\02 - Vertical.png',('Muestras\Subcarpeta\03 - Cuadr'+[char]0xED+'cula.png'))
function Assert-PlainItem([string]$Path){
 $file=Get-Item -LiteralPath $Path -Force
 if ($file.Attributes -band [IO.FileAttributes]::ReparsePoint){throw "No links allowed: $Path"}
}
function Assert-Release([string]$Path,[string]$Digest,[switch]$Full){
 if($Digest -notmatch '^[0-9A-Fa-f]{64}$'){throw 'Invalid digest'}
 Assert-PlainItem $Path
 $manifest=Join-Path $Path 'PACKAGE.sha256'
 Assert-PlainItem $manifest
 if((Get-FileHash -LiteralPath $manifest).Hash -ne $Digest){throw 'Manifest does not match the trusted hash'}
 $lines=@(Get-Content -LiteralPath $manifest -Encoding UTF8)
 if(!$Full -and $lines.Count -eq ($legacy.Count+$extras.Count)){$apps=$legacy}
 if(!$Full -and $lines.Count -eq ($legacy.Count+$extras.Count+1)){$apps=$legacy+@('oxide-writer.exe')}
 if($lines.Count -ne ($apps.Count+$extras.Count)){throw 'Unexpected manifest length'}
 $targets=$apps
 if ($Full){$targets=$apps+$extras}
 foreach ($name in $targets){
  $file=Join-Path $Path $name
  Assert-PlainItem $file
  $hash=(Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
  if($lines -cnotcontains "$hash  $name"){throw "Checksum mismatch: $name"}
 }
}
function Get-ActiveState {
 if(!(Test-Path -LiteralPath $pointer)){return [pscustomobject]@{current='';previous=''}}
 Assert-PlainItem $pointer
 $v=Get-Content -LiteralPath $pointer -Raw|ConvertFrom-Json
 if ($v.current -notmatch '^[0-9A-Fa-f]{64}$' -or ($v.previous -and $v.previous -notmatch '^[0-9A-Fa-f]{64}$')){throw 'Invalid package state'}
 $v
}
function Set-ActiveState([string]$Current,[string]$Previous){
 $tmp=Join-Path $base ([guid]::NewGuid().ToString()+'.tmp')
 $state=[ordered]@{current=$Current;previous=$Previous}
 [IO.File]::WriteAllText($tmp,($state|ConvertTo-Json -Compress))
 if(Test-Path -LiteralPath $pointer){
  [IO.File]::Replace($tmp,$pointer,(Join-Path $base ([guid]::NewGuid().ToString()+'.backup')))
 }else{[IO.File]::Move($tmp,$pointer)}
}
if ($Action -eq 'Install'){
 if(!$Package -or !$ExpectedHash){throw 'Install requires Package and ExpectedHash from the trusted workflow summary'}
 $inputDir=(Get-Item -LiteralPath $Package).FullName
 Assert-Release $inputDir $ExpectedHash -Full
 if(!(Test-Path -LiteralPath $base)){[IO.Directory]::CreateDirectory($base)|Out-Null}
}
if(!(Test-Path -LiteralPath $base)){throw 'No installation found'}
Assert-PlainItem $base
$lock=[IO.File]::Open((Join-Path $base '.lock'),[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
try {
 $v=Get-ActiveState
 switch ($Action){
  'Install'{
   $id=$ExpectedHash.ToUpperInvariant()
   $dest=Join-Path $base $id
   if(!(Test-Path -LiteralPath $dest)){
    $tmp=Join-Path $base ('staging-'+[guid]::NewGuid())
    [IO.Directory]::CreateDirectory((Join-Path $tmp 'Muestras\Subcarpeta'))|Out-Null
    foreach ($rel in ($apps+$extras+@('PACKAGE.sha256'))){
     [IO.File]::Copy((Join-Path $inputDir $rel),(Join-Path $tmp $rel),$false)
    }
    Assert-Release $tmp $id -Full
    [IO.Directory]::Move($tmp,$dest)
   }
   Assert-Release $dest $id
   if($v.current -ne $id){Set-ActiveState $id $v.current}
  }
  'Rollback' {
   if(!$v.previous){throw 'No previous version available'}
   Assert-Release (Join-Path $base $v.previous) $v.previous
   Set-ActiveState $v.previous $v.current
  }
  'Launch' {
   if(!$v.current){throw 'No active version'}
   $dir=Join-Path $base $v.current
   Assert-Release $dir $v.current
   Start-Process -FilePath (Join-Path $dir 'oxide-start.exe') -WorkingDirectory $dir -WindowStyle Normal
  }
  'Status' {
   if($v.current){Assert-Release (Join-Path $base $v.current) $v.current}
  }
 }
 Get-ActiveState
}finally{$lock.Dispose()}
