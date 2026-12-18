param([string]$Package='portable')
$ErrorActionPreference='Stop'
$folder=(Get-Item -LiteralPath $Package).FullName
$records=Get-ChildItem -LiteralPath $folder -File -Recurse|Where-Object {$_.Name -ne 'PACKAGE.sha256'}|Sort-Object FullName|ForEach-Object {
 $name=$_.FullName.Substring($folder.Length+1)
 "$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash)  $name"
}
$target=Join-Path $folder 'PACKAGE.sha256'
[IO.File]::WriteAllLines($target,[string[]]$records,[Text.UTF8Encoding]::new($false))
(Get-FileHash -LiteralPath $target).Hash
