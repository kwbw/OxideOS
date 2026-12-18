$ErrorActionPreference='Stop'
$dest=Join-Path $env:RUNNER_TEMP ("Crystal Desktop "+[guid]::NewGuid())
New-Item -ItemType Directory -Path $dest|Out-Null
$test=@{Package=(Get-Item portable).FullName;Destination=$dest;ExpectedHash=$env:EXPECTED}
$tool=Join-Path $PSScriptRoot Oxide-Shortcuts.ps1
& $tool Create @test
& $tool Create @test
$all=@(Get-ChildItem -LiteralPath $dest -Filter '*.lnk')
if($all.Count -ne 6){throw 'Expected six shortcuts'}
$wsh=New-Object -ComObject WScript.Shell
foreach($item in $all){
 $link=$wsh.CreateShortcut($item.FullName)
 if(!(Test-Path -LiteralPath $link.TargetPath) -or $link.IconLocation -notlike '*.exe*'){throw 'Invalid shortcut'}
 if($item.Name -eq 'Oxide Crystal Dock.lnk' -and $link.Arguments -ne '--dock'){throw 'Invalid dock'}
}
& $tool Remove @test
if(@(Get-ChildItem -LiteralPath $dest).Count){throw 'Shortcut left behind'}
$other=$wsh.CreateShortcut((Join-Path $dest 'Oxide Writer.lnk'))
$other.TargetPath=(Join-Path $env:WINDIR 'explorer.exe')
$other.Save()
foreach($operation in 'Create','Remove'){
 try {& $tool $operation @test;throw 'Expected conflict'}
 catch{if($_.Exception.Message -notlike 'Preserving an unrelated shortcut*'){throw}}
 if(@(Get-ChildItem -LiteralPath $dest).Count -ne 1){throw 'Conflict changed folder'}
}
'Verified six shortcuts, repeat creation, removal and conflicts'
