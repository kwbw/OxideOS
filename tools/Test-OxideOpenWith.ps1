$ErrorActionPreference='Stop'
$tool=Join-Path $PSScriptRoot 'Oxide-OpenWith.ps1'
$bundle=(Get-Item portable).FullName
$exts=@('.jpg','.jpeg','.png','.webp','.gif','.bmp')
function Get-OxideSnapshot{
 foreach($ext in $exts){
  foreach($key in @("Software\Classes\$ext","Software\Classes\$ext\OpenWithProgids","Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\$ext\UserChoice")){
   $k=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($key)
   if($k){try{$key;foreach($n in $k.GetValueNames()|Sort-Object){"$n=$($k.GetValue($n))"}}finally{$k.Dispose()}}
  }
 }
}
$before=@(Get-OxideSnapshot)
& $tool Register $bundle
try{
 if(!(& $tool Status $bundle).Registered){throw 'Registration incomplete'}
 foreach($ext in $exts){
  $k=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Software\Classes\$ext\OpenWithProgids")
  try{if($k.GetValueNames() -notcontains 'OxideOS.Photos.1'){throw "Missing $ext"}}finally{$k.Dispose()}
 }
 $cmd=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Classes\OxideOS.Photos.1\shell\open\command')
 try{if($cmd.GetValue('') -ne ('"'+$bundle+'\oxide-photos.exe" "%1"')){throw 'Invalid command'}}finally{$cmd.Dispose()}
}finally{& $tool Remove $bundle}
$after=@(Get-OxideSnapshot)
if(($before -join '|') -cne ($after -join '|')){throw 'Registry not restored'}
if((& $tool Status $bundle).Registered){throw 'Still registered'}
if(Test-Path 'HKCU:\Software\Classes\OxideOS.Photos.1'){throw 'Unexpected ProgID'}
'Verified all six extensions and removal'

# Inject a throw in a disposable copy only. The original rollback handler runs.
$source=Get-Content -LiteralPath $tool -Raw
$statement='Set-OxideValue "$base\$path" $pair[0] $pair[1]'
foreach($n in 1,4,8){
 $probe=Join-Path $env:RUNNER_TEMP "partial-$n.ps1"
 $fault=$statement+'; $count++; if($count -eq '+$n+'){throw "Injected write failure"}'
 $source.Replace($statement,$fault).Replace('Set-OxideValue $journal',' $count=0; Set-OxideValue $journal') | Set-Content -LiteralPath $probe
 try{& $probe Register $bundle;throw 'Missing failure'}
 catch{if($_.Exception.Message -ne 'Injected write failure'){throw}}
 if(($before -join '|') -cne (@(Get-OxideSnapshot) -join '|')){throw 'Partial registry state'}
 if(Test-Path 'HKCU:\Software\Classes\OxideOS.Photos.1'){throw 'Leftover ProgID'}
 & $tool Register $bundle
 & $tool Remove $bundle
 "Recovered after $n writes"
}
