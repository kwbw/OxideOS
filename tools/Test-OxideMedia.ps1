param([string]$Bundle='portable')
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
$build=Join-Path $PSScriptRoot Build-OxideMedia.ps1
$dest=Join-Path $root 'staged'
'ignore'|Set-Content (Join-Path $package 'private.txt')
& $build -Media $media -Package $package -OutputDirectory $dest -StageOnly
$guest=Join-Path $dest 'Media\sources\$OEM$\$1\OxideOS'
if (!(Test-Path -LiteralPath (Join-Path $guest 'oxide-start.exe')) -or (Test-Path -LiteralPath (Join-Path $guest 'private.txt'))){throw 'Incorrect payload'}
if (Test-Path -LiteralPath (Join-Path $media 'sources\$OEM$')){throw 'Source was changed'}
function Assert-Rejection([string]$out,[string]$message){
 try{& $build -Media $media -Package $package -OutputDirectory $out -StageOnly}
 catch{if($_.Exception.Message -like "*$message*"){return};throw}
 throw "Missing rejection: $message"
}
Assert-Rejection $dest 'new output'
Assert-Rejection (Join-Path $media 'inside') 'outside inputs'
'modified'|Add-Content (Join-Path $package 'oxide-monitor.exe')
Assert-Rejection (Join-Path $root 'changed') 'Checksum mismatch'
New-Item -ItemType Directory -Path (Join-Path $media 'sources\$OEM$')|Out-Null
Assert-Rejection (Join-Path $root 'nonclean') 'clean Microsoft'
'Staging verified with fixtures. No boot test.'
