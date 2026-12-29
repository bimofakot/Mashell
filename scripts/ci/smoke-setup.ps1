# Uji asap installer di runner CI: pasang senyap, cek berkas, copot senyap, cek bersih.
$ErrorActionPreference = 'Stop'
$app = Join-Path $env:LOCALAPPDATA 'Programs\Mashell'
$exe = Join-Path $app 'mashell.exe'

function Invoke-Exe([string]$path) {
    # WaitForExit hanya menunggu proses itu, bukan Mashell yang dijalankan installer.
    $p = Start-Process -FilePath $path -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -PassThru
    if (-not $p.WaitForExit(120000)) { throw "Waktu habis: $path" }
    if ($p.ExitCode -ne 0) { throw "Kode keluar $($p.ExitCode): $path" }
}

Invoke-Exe (Resolve-Path 'dist\Mashell-Setup.exe').Path
if (-not (Test-Path -LiteralPath $exe)) { throw "Tidak terpasang: $exe" }
# Pasang ulang di atasnya (Mashell mungkin sedang berjalan).
Invoke-Exe (Resolve-Path 'dist\Mashell-Setup.exe').Path

Invoke-Exe (Join-Path $app 'unins000.exe')
# Uninstaller melanjutkan kerja di proses salinan, jadi ditunggu.
foreach ($i in 1..60) {
    if (-not (Test-Path -LiteralPath $app)) { break }
    Start-Sleep -Seconds 1
}
if (Test-Path -LiteralPath $exe) { throw "Masih ada setelah dicopot: $exe" }
if (Get-Process -Name mashell -ErrorAction SilentlyContinue) { throw 'Proses mashell masih berjalan' }
Write-Output 'Uji pasang, pasang ulang, dan copot: lulus'
