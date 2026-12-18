param([string]$Bundle='portable')
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
$tool=Join-Path $PSScriptRoot 'Oxide-Package.ps1'
$make=Join-Path $PSScriptRoot 'New-OxideManifest.ps1'
$test=Join-Path $env:RUNNER_TEMP ('package-check-'+[guid]::NewGuid())
$root=Join-Path $test 'local install'
$second=Join-Path $test 'modified'
[IO.Directory]::CreateDirectory($test)|Out-Null
Copy-Item -LiteralPath $Bundle -Destination $second -Recurse
$hash=(Get-FileHash -LiteralPath (Join-Path $Bundle 'PACKAGE.sha256')).Hash
$first=& $tool -Action Install -Package $Bundle -ExpectedHash $hash -Root $root
if($first.current -ne $hash -or $first.previous){throw 'Unexpected initial state'}
'fixture next'|Set-Content -LiteralPath (Join-Path $second 'VERSION.txt')
$hash2=& $make -Package $second
if($hash2 -eq $hash){throw 'Unchanged fixture'}
function Expect-Failure([scriptblock]$step,[string]$reason){
 try {& $step}
 catch{if($_.Exception.Message -like "*$reason*"){return};throw}
 throw "Did not reject: $reason"
}
Expect-Failure {& $tool -Action Install -Package $second -ExpectedHash $hash -Root $root} 'trusted hash'
$next=& $tool -Action Install -Package $second -ExpectedHash $hash2 -Root $root
if($next.previous -ne $hash -or $next.current -ne $hash2){throw 'Activation failed'}
$again=& $tool -Action Install -Package $second -ExpectedHash $hash2 -Root $root
if($again.previous -ne $hash){throw 'Idempotence failed'}
'corrupted'|Add-Content -LiteralPath (Join-Path $root "$hash2\oxide-photos.exe")
Expect-Failure {& $tool -Action Status -Root $root} 'Checksum mismatch'
$restored=& $tool -Action Rollback -Root $root
if($restored.current -ne $hash){throw 'Failed to restore'}
Expect-Failure {& $tool -Action Rollback -Root $root} 'Checksum mismatch'
$after=& $tool -Action Status -Root $root
if($after.current -ne $hash){throw 'Bad rollback changed state'}
'Install, update, repeat, mismatch and rollback passed'
