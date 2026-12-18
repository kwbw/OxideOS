param([Parameter(Mandatory)][string]$WinRust, [Parameter(Mandatory)][string]$WordCraft)
$ErrorActionPreference = 'Stop'
function Test-RustModule($Root, $Revision, $Source) {
    if ((git -C $Root rev-parse HEAD) -ne $Revision) { throw "Revisión inesperada en $Root" }
    if (git -C $Root status --porcelain -- $Source) { throw "Archivo modificado $Source" }
    $exe = Join-Path ([IO.Path]::GetTempPath()) ("oxide-" + [guid]::NewGuid() + ".exe")
    try {
        rustc --edition 2024 --test (Join-Path $Root $Source) -o $exe
        if ($LASTEXITCODE) { throw "Error de compilación en $Source" }
        & $exe
        if ($LASTEXITCODE) { throw "Fallaron pruebas en $Source" }
    } finally { if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe } }
}
Test-RustModule $WinRust '929081cf3b1c0ba4fa866b2d5e95cd5f94d9eba6' 'common/src/journal.rs'
Test-RustModule $WordCraft '7ba58e890c8dbc48b57de9e65a140de6851d90c4' 'crates/geom/src/pixels.rs'
