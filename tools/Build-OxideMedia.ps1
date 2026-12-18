#Requires -Version 5.1
[CmdletBinding(DefaultParameterSetName='Iso')]
param(
 [Parameter(Mandatory)][string]$Media,
 [Parameter(Mandatory)][string]$Package,
 [Parameter(Mandatory)][string]$OutputDirectory,
 [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}
 [Parameter(ParameterSetName='Stage',Mandatory)][switch]$StageOnly,
 [Parameter(ParameterSetName='Native',Mandatory)][switch]$NativeUEFI,
 [Parameter(ParameterSetName='Iso')][string]$Oscdimg
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
function Resolve-OxideFolder([string]$Path) {
 $item=Get-Item -LiteralPath $Path
 if (!$item.PSIsContainer -or $item.PSProvider.Name -ne 'FileSystem') { throw "Expected a folder: $Path" }
 $item.FullName
}
function Assert-OxideFile([string]$Folder,[string]$Relative) {
 $file=Get-Item -LiteralPath (Join-Path $Folder $Relative)
 if ($file.PSIsContainer -or $file.Length -eq 0 -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Invalid file: $Relative" }
}
$source=Resolve-OxideFolder $Media
$bundle=Resolve-OxideFolder $Package
$out=[IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory))
foreach ($path in @($source,$bundle)) {
 $root=$path.TrimEnd('\')+'\'
 if (($out.TrimEnd('\')+'\').StartsWith($root,[StringComparison]::OrdinalIgnoreCase)) { throw 'Output must be outside inputs' }
}
if (Test-Path -LiteralPath $out) { throw 'Choose a new output directory' }
$bios='boot\etfsboot.com'
$efi='efi\microsoft\boot\efisys.bin'
foreach ($f in @('setup.exe','sources\boot.wim',$bios,$efi)) { Assert-OxideFile $source $f }
$install=@('sources\install.wim','sources\install.esd','sources\install.swm') | Where-Object { Test-Path -LiteralPath (Join-Path $source $_) }
if (!$install) { throw 'Missing Windows installation image' }
foreach ($file in $install){Assert-OxideFile $source $file}
foreach ($rel in @('sources\$OEM$','autounattend.xml','sources\unattend.xml')) {
 if (Test-Path -LiteralPath (Join-Path $source $rel)) { throw 'Use clean Microsoft installation media' }
}
$programs=@('oxide-start.exe','oxide-files.exe','oxide-photos.exe','oxide-monitor.exe','oxide-writer.exe','oxide-browser.exe')
$other=@('SHA256SUMS.txt','VERSION.txt','PRUEBA-VM.md','Muestras\01 - Horizonte.png','Muestras\02 - Vertical.png',('Muestras\Subcarpeta\03 - Cuadr'+[char]0xED+'cula.png'))
Assert-OxideFile $bundle 'PACKAGE.sha256'
$index=Join-Path $bundle 'PACKAGE.sha256'
if((Get-FileHash -LiteralPath $index).Hash -ne $ExpectedHash){throw 'Untrusted manifest'}
$records=@(Get-Content -LiteralPath $index -Encoding UTF8)
if($records.Count -ne ($programs.Count+$other.Count)){throw 'Unexpected package length'}
foreach($f in ($programs+$other)){
 Assert-OxideFile $bundle $f
 $digest=(Get-FileHash -LiteralPath (Join-Path $bundle $f)).Hash
 if($records -cnotcontains "$digest  $f"){throw "Checksum mismatch: $f"}
}
$other+='PACKAGE.sha256'
$manifest=Get-Content -LiteralPath (Join-Path $bundle 'SHA256SUMS.txt')
foreach ($exe in $programs){
 $hash=(Get-FileHash -LiteralPath (Join-Path $bundle $exe) -Algorithm SHA256).Hash
 if ($manifest -notcontains "$hash  $exe"){ throw "Checksum mismatch: $exe" }
}
if (!$StageOnly -and !$NativeUEFI){
 if (!$Oscdimg) {
  $Oscdimg=Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe'
 }
 $Oscdimg=(Get-Item -LiteralPath $Oscdimg).FullName
 if ((Get-AuthenticodeSignature -LiteralPath $Oscdimg).Status -ne 'Valid'){ throw 'Check ADK signature' }
 if ($out -match '[#\s]'){ throw 'Use an output path without spaces or # for Oscdimg boot entries' }
}
$tree=Join-Path $out 'Media'
$guest=Join-Path $tree 'sources\$OEM$\$1\OxideOS'
New-Item -ItemType Directory -Path $out | Out-Null
New-Item -ItemType Directory -Path $tree | Out-Null
foreach ($item in Get-ChildItem -LiteralPath $source -Force){
 if ($item.Name -in @('System Volume Information','$RECYCLE.BIN')){ continue }
 Copy-Item -LiteralPath $item.FullName -Destination $tree -Recurse -Force
}
New-Item -ItemType Directory -Path (Join-Path $guest 'Muestras\Subcarpeta') -Force | Out-Null
foreach ($f in ($programs+$other)){
 $from=Join-Path $bundle $f
 $to=Join-Path $guest $f
 Copy-Item -LiteralPath $from -Destination $to
 if ((Get-FileHash -LiteralPath $from).Hash -ne (Get-FileHash -LiteralPath $to).Hash){ throw "Copy verification failed: $f" }
}
if ($StageOnly){Write-Output $tree;return}
$iso=Join-Path $out 'OxideOS-VM.iso'
if ($NativeUEFI){
 & (Join-Path $PSScriptRoot 'Write-UefiMedia.ps1') -Tree $tree -Iso $iso
}else{
$boot="-bootdata:2#p0,e,b$(Join-Path $tree $bios)#pEF,e,b$(Join-Path $tree $efi)"
& $Oscdimg '-m' '-o' '-u2' '-udfver102' '-lOXIDE_VM' $boot $tree $iso
if ($LASTEXITCODE -ne 0){throw "Oscdimg failed: $LASTEXITCODE"}
}
Assert-OxideFile $out 'OxideOS-VM.iso'
Get-FileHash -LiteralPath $iso -Algorithm SHA256
)][string]$ExpectedHash,
 [Parameter(ParameterSetName='Stage',Mandatory)][switch]$StageOnly,
 [Parameter(ParameterSetName='Native',Mandatory)][switch]$NativeUEFI,
 [Parameter(ParameterSetName='Iso')][string]$Oscdimg
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
function Resolve-OxideFolder([string]$Path) {
 $item=Get-Item -LiteralPath $Path
 if (!$item.PSIsContainer -or $item.PSProvider.Name -ne 'FileSystem') { throw "Expected a folder: $Path" }
 $item.FullName
}
function Assert-OxideFile([string]$Folder,[string]$Relative) {
 $file=Get-Item -LiteralPath (Join-Path $Folder $Relative)
 if ($file.PSIsContainer -or $file.Length -eq 0 -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Invalid file: $Relative" }
}
$source=Resolve-OxideFolder $Media
$bundle=Resolve-OxideFolder $Package
$out=[IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory))
foreach ($path in @($source,$bundle)) {
 $root=$path.TrimEnd('\')+'\'
 if (($out.TrimEnd('\')+'\').StartsWith($root,[StringComparison]::OrdinalIgnoreCase)) { throw 'Output must be outside inputs' }
}
if (Test-Path -LiteralPath $out) { throw 'Choose a new output directory' }
$bios='boot\etfsboot.com'
$efi='efi\microsoft\boot\efisys.bin'
foreach ($f in @('setup.exe','sources\boot.wim',$bios,$efi)) { Assert-OxideFile $source $f }
$install=@('sources\install.wim','sources\install.esd','sources\install.swm') | Where-Object { Test-Path -LiteralPath (Join-Path $source $_) }
if (!$install) { throw 'Missing Windows installation image' }
foreach ($file in $install){Assert-OxideFile $source $file}
foreach ($rel in @('sources\$OEM$','autounattend.xml','sources\unattend.xml')) {
 if (Test-Path -LiteralPath (Join-Path $source $rel)) { throw 'Use clean Microsoft installation media' }
}
$programs=@('oxide-start.exe','oxide-files.exe','oxide-photos.exe','oxide-monitor.exe','oxide-writer.exe','oxide-browser.exe')
$other=@('SHA256SUMS.txt','VERSION.txt','PRUEBA-VM.md','Muestras\01 - Horizonte.png','Muestras\02 - Vertical.png',('Muestras\Subcarpeta\03 - Cuadr'+[char]0xED+'cula.png'))
foreach($f in ($programs+$other)){ Assert-OxideFile $bundle $f }
$manifest=Get-Content -LiteralPath (Join-Path $bundle 'SHA256SUMS.txt')
foreach ($exe in $programs){
 $hash=(Get-FileHash -LiteralPath (Join-Path $bundle $exe) -Algorithm SHA256).Hash
 if ($manifest -notcontains "$hash  $exe"){ throw "Checksum mismatch: $exe" }
}
if (!$StageOnly -and !$NativeUEFI){
 if (!$Oscdimg) {
  $Oscdimg=Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe'
 }
 $Oscdimg=(Get-Item -LiteralPath $Oscdimg).FullName
 if ((Get-AuthenticodeSignature -LiteralPath $Oscdimg).Status -ne 'Valid'){ throw 'Check ADK signature' }
 if ($out -match '[#\s]'){ throw 'Use an output path without spaces or # for Oscdimg boot entries' }
}
$tree=Join-Path $out 'Media'
$guest=Join-Path $tree 'sources\$OEM$\$1\OxideOS'
New-Item -ItemType Directory -Path $out | Out-Null
New-Item -ItemType Directory -Path $tree | Out-Null
foreach ($item in Get-ChildItem -LiteralPath $source -Force){
 if ($item.Name -in @('System Volume Information','$RECYCLE.BIN')){ continue }
 Copy-Item -LiteralPath $item.FullName -Destination $tree -Recurse -Force
}
New-Item -ItemType Directory -Path (Join-Path $guest 'Muestras\Subcarpeta') -Force | Out-Null
foreach ($f in ($programs+$other)){
 $from=Join-Path $bundle $f
 $to=Join-Path $guest $f
 Copy-Item -LiteralPath $from -Destination $to
 if ((Get-FileHash -LiteralPath $from).Hash -ne (Get-FileHash -LiteralPath $to).Hash){ throw "Copy verification failed: $f" }
}
if ($StageOnly){Write-Output $tree;return}
$iso=Join-Path $out 'OxideOS-VM.iso'
if ($NativeUEFI){
 & (Join-Path $PSScriptRoot 'Write-UefiMedia.ps1') -Tree $tree -Iso $iso
}else{
$boot="-bootdata:2#p0,e,b$(Join-Path $tree $bios)#pEF,e,b$(Join-Path $tree $efi)"
& $Oscdimg '-m' '-o' '-u2' '-udfver102' '-lOXIDE_VM' $boot $tree $iso
if ($LASTEXITCODE -ne 0){throw "Oscdimg failed: $LASTEXITCODE"}
}
Assert-OxideFile $out 'OxideOS-VM.iso'
Get-FileHash -LiteralPath $iso -Algorithm SHA256
