param([string]$Bundle='portable',[switch]$NativeUEFI)
$ErrorActionPreference='Stop'
$root=Join-Path $env:RUNNER_TEMP ("oxide-"+[guid]::NewGuid())
$media=Join-Path $root 'source'
$package=Join-Path $root 'package'
New-Item -ItemType Directory $media -Force|Out-Null
Copy-Item -LiteralPath $Bundle -Destination $package -Recurse
foreach($file in @('sources\boot.wim','sources\install.esd','boot\etfsboot.com','efi\microsoft\boot\efisys.bin','setup.exe')){
 $full=Join-Path $media $file
 New-Item -ItemType Directory (Split-Path $full) -Force|Out-Null
 'Fixture only'|Set-Content -LiteralPath $full
}
if ($NativeUEFI){
 $bootFile=Join-Path $media 'efi\microsoft\boot\efisys.bin'
 $pattern=New-Object byte[] 1474560
 $pattern[0]=0x42
 $pattern[1]=0x43
 $pattern[2]=0x44
 [IO.File]::WriteAllBytes($bootFile,$pattern)
}
$build=Join-Path $PSScriptRoot Build-OxideMedia.ps1
$trusted=(Get-FileHash -LiteralPath (Join-Path $package 'PACKAGE.sha256')).Hash
$dest=Join-Path $root 'staged'
'ignore'|Set-Content (Join-Path $package 'private.txt')
& $build -ExpectedHash $trusted -Media $media -Package $package -OutputDirectory $dest -StageOnly
$guest=Join-Path $dest 'Media\sources\$OEM$\$1\OxideOS'
if (!(Test-Path -LiteralPath (Join-Path $guest 'oxide-start.exe')) -or (Test-Path -LiteralPath (Join-Path $guest 'private.txt'))){throw 'Incorrect payload'}
if ((Get-FileHash -LiteralPath (Join-Path $guest 'PACKAGE.sha256')).Hash -ne $trusted){throw 'Missing or changed manifest'}
if (Test-Path -LiteralPath (Join-Path $media 'sources\$OEM{throw 'Source was changed'}
function Assert-Rejection([string]$out,[string]$message){
 try{& $build -ExpectedHash $trusted -Media $media -Package $package -OutputDirectory $out -StageOnly}
 catch{if($_.Exception.Message -like "*$message*"){return};throw}
 throw "Missing rejection: $message"
}
Assert-Rejection $dest 'new output'
Assert-Rejection (Join-Path $media 'inside') 'outside inputs'
if ($NativeUEFI){
 $imageRoot=Join-Path $root 'built'
 & $build -ExpectedHash $trusted -Media $media -Package $package -OutputDirectory $imageRoot -NativeUEFI
 $iso=Join-Path $imageRoot 'OxideOS-VM.iso'
 $reader=[IO.File]::OpenRead($iso)
 try{
  $buffer=New-Object byte[] 2048
  $catalog=0
  foreach ($sector in 16..64){
   $reader.Position=2048*$sector
   if($reader.Read($buffer,0,2048) -ne 2048){break}
   if([Text.Encoding]::ASCII.GetString($buffer,7,23) -eq 'EL TORITO SPECIFICATION'){
    $catalog=[BitConverter]::ToUInt32($buffer,71);break
   }
  }
  if(!$catalog){throw 'Missing El Torito descriptor'}
  $reader.Position=2048*$catalog
  [void]$reader.Read($buffer,0,2048)
  "Catalog: $([BitConverter]::ToString($buffer,0,96))"
  if($buffer[1] -ne 239 -or $buffer[30] -ne 85 -or $buffer[31] -ne 170 -or $buffer[32] -ne 136){throw 'Invalid EFI boot catalog'}
  $reader.Position=2048*[BitConverter]::ToUInt32($buffer,40)
  [void]$reader.Read($buffer,0,3)
  if([BitConverter]::ToString($buffer,0,3) -ne '42-43-44'){throw 'Wrong EFI payload'}
 }finally{$reader.Dispose()}
 $mount=Mount-DiskImage -ImagePath $iso -PassThru -StorageType ISO -Access ReadOnly
 try{
  $drive=($mount|Get-Volume).DriveLetter
  if(!$drive){throw 'Missing virtual DVD'}
  $inside=Join-Path "$($drive):\" 'sources\$OEM$\$1\OxideOS\oxide-start.exe'
  if ((Get-FileHash -LiteralPath $inside).Hash -ne (Get-FileHash -LiteralPath (Join-Path $package 'oxide-start.exe')).Hash){throw 'Mounted payload mismatch'}
 }finally{Dismount-DiskImage -ImagePath $iso|Out-Null}
}
'modified'|Add-Content (Join-Path $package 'oxide-monitor.exe')
Assert-Rejection (Join-Path $root 'changed') 'Checksum mismatch'
'tamper'|Add-Content (Join-Path $package 'PACKAGE.sha256')
Assert-Rejection (Join-Path $root 'bad-digest') 'Untrusted manifest'
New-Item -ItemType Directory -Path (Join-Path $media 'sources\$OEM|Out-Null
Assert-Rejection (Join-Path $root 'nonclean') 'clean Microsoft'
'Staging verified with fixtures. No boot test.'
)){throw 'Source was changed'}
function Assert-Rejection([string]$out,[string]$message){
 try{& $build -ExpectedHash $trusted -Media $media -Package $package -OutputDirectory $out -StageOnly}
 catch{if($_.Exception.Message -like "*$message*"){return};throw}
 throw "Missing rejection: $message"
}
Assert-Rejection $dest 'new output'
Assert-Rejection (Join-Path $media 'inside') 'outside inputs'
if ($NativeUEFI){
 $imageRoot=Join-Path $root 'built'
 & $build -ExpectedHash $trusted -Media $media -Package $package -OutputDirectory $imageRoot -NativeUEFI
 $iso=Join-Path $imageRoot 'OxideOS-VM.iso'
 $reader=[IO.File]::OpenRead($iso)
 try{
  $buffer=New-Object byte[] 2048
  $catalog=0
  foreach ($sector in 16..64){
   $reader.Position=2048*$sector
   if($reader.Read($buffer,0,2048) -ne 2048){break}
   if([Text.Encoding]::ASCII.GetString($buffer,7,23) -eq 'EL TORITO SPECIFICATION'){
    $catalog=[BitConverter]::ToUInt32($buffer,71);break
   }
  }
  if(!$catalog){throw 'Missing El Torito descriptor'}
  $reader.Position=2048*$catalog
  [void]$reader.Read($buffer,0,2048)
  "Catalog: $([BitConverter]::ToString($buffer,0,96))"
  if($buffer[1] -ne 239 -or $buffer[30] -ne 85 -or $buffer[31] -ne 170 -or $buffer[32] -ne 136){throw 'Invalid EFI boot catalog'}
  $reader.Position=2048*[BitConverter]::ToUInt32($buffer,40)
  [void]$reader.Read($buffer,0,3)
  if([BitConverter]::ToString($buffer,0,3) -ne '42-43-44'){throw 'Wrong EFI payload'}
 }finally{$reader.Dispose()}
 $mount=Mount-DiskImage -ImagePath $iso -PassThru -StorageType ISO -Access ReadOnly
 try{
  $drive=($mount|Get-Volume).DriveLetter
  if(!$drive){throw 'Missing virtual DVD'}
  $inside=Join-Path "$($drive):\" 'sources\$OEM$\$1\OxideOS\oxide-start.exe'
  if ((Get-FileHash -LiteralPath $inside).Hash -ne (Get-FileHash -LiteralPath (Join-Path $package 'oxide-start.exe')).Hash){throw 'Mounted payload mismatch'}
 }finally{Dismount-DiskImage -ImagePath $iso|Out-Null}
}
'modified'|Add-Content (Join-Path $package 'oxide-monitor.exe')
Assert-Rejection (Join-Path $root 'changed') 'Checksum mismatch'
New-Item -ItemType Directory -Path (Join-Path $media 'sources\$OEM$')|Out-Null
Assert-Rejection (Join-Path $root 'nonclean') 'clean Microsoft'
'Staging verified with fixtures. No boot test.'
)|Out-Null
Assert-Rejection (Join-Path $root 'nonclean') 'clean Microsoft'
'Staging verified with fixtures. No boot test.'
)){throw 'Source was changed'}
function Assert-Rejection([string]$out,[string]$message){
 try{& $build -ExpectedHash $trusted -Media $media -Package $package -OutputDirectory $out -StageOnly}
 catch{if($_.Exception.Message -like "*$message*"){return};throw}
 throw "Missing rejection: $message"
}
Assert-Rejection $dest 'new output'
Assert-Rejection (Join-Path $media 'inside') 'outside inputs'
if ($NativeUEFI){
 $imageRoot=Join-Path $root 'built'
 & $build -ExpectedHash $trusted -Media $media -Package $package -OutputDirectory $imageRoot -NativeUEFI
 $iso=Join-Path $imageRoot 'OxideOS-VM.iso'
 $reader=[IO.File]::OpenRead($iso)
 try{
  $buffer=New-Object byte[] 2048
  $catalog=0
  foreach ($sector in 16..64){
   $reader.Position=2048*$sector
   if($reader.Read($buffer,0,2048) -ne 2048){break}
   if([Text.Encoding]::ASCII.GetString($buffer,7,23) -eq 'EL TORITO SPECIFICATION'){
    $catalog=[BitConverter]::ToUInt32($buffer,71);break
   }
  }
  if(!$catalog){throw 'Missing El Torito descriptor'}
  $reader.Position=2048*$catalog
  [void]$reader.Read($buffer,0,2048)
  "Catalog: $([BitConverter]::ToString($buffer,0,96))"
  if($buffer[1] -ne 239 -or $buffer[30] -ne 85 -or $buffer[31] -ne 170 -or $buffer[32] -ne 136){throw 'Invalid EFI boot catalog'}
  $reader.Position=2048*[BitConverter]::ToUInt32($buffer,40)
  [void]$reader.Read($buffer,0,3)
  if([BitConverter]::ToString($buffer,0,3) -ne '42-43-44'){throw 'Wrong EFI payload'}
 }finally{$reader.Dispose()}
 $mount=Mount-DiskImage -ImagePath $iso -PassThru -StorageType ISO -Access ReadOnly
 try{
  $drive=($mount|Get-Volume).DriveLetter
  if(!$drive){throw 'Missing virtual DVD'}
  $inside=Join-Path "$($drive):\" 'sources\$OEM$\$1\OxideOS\oxide-start.exe'
  if ((Get-FileHash -LiteralPath $inside).Hash -ne (Get-FileHash -LiteralPath (Join-Path $package 'oxide-start.exe')).Hash){throw 'Mounted payload mismatch'}
 }finally{Dismount-DiskImage -ImagePath $iso|Out-Null}
}
'modified'|Add-Content (Join-Path $package 'oxide-monitor.exe')
Assert-Rejection (Join-Path $root 'changed') 'Checksum mismatch'
New-Item -ItemType Directory -Path (Join-Path $media 'sources\$OEM$')|Out-Null
Assert-Rejection (Join-Path $root 'nonclean') 'clean Microsoft'
'Staging verified with fixtures. No boot test.'
