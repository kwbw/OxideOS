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
