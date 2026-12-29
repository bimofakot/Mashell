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

# Keluar rapi: instance dari [Run] harus berhenti sendiri lewat --quit dan menulis "Mashell selesai".
Start-Sleep -Seconds 5
if (-not (Get-Process -Name mashell -ErrorAction SilentlyContinue)) { throw 'Mashell tidak berjalan setelah dipasang' }
$q = Start-Process -FilePath $exe -ArgumentList '--quit' -PassThru
if (-not $q.WaitForExit(15000)) { throw '--quit tidak selesai' }
if ($q.ExitCode -ne 0) { throw "--quit gagal, kode $($q.ExitCode)" }
foreach ($i in 1..30) {
    if (-not (Get-Process -Name mashell -ErrorAction SilentlyContinue)) { break }
    Start-Sleep -Seconds 1
}
if (Get-Process -Name mashell -ErrorAction SilentlyContinue) { throw 'Mashell masih berjalan setelah --quit' }
$log = Join-Path $env:LOCALAPPDATA 'Mashell\mashell.log'
if (-not (Select-String -LiteralPath $log -SimpleMatch 'Mashell selesai' -Quiet)) { throw 'Keluar tidak lewat jalur normal' }

Invoke-Exe (Join-Path $app 'unins000.exe')
# Uninstaller melanjutkan kerja di proses salinan, jadi ditunggu.
foreach ($i in 1..60) {
    if (-not (Test-Path -LiteralPath $app)) { break }
    Start-Sleep -Seconds 1
}
if (Test-Path -LiteralPath $exe) { throw "Masih ada setelah dicopot: $exe" }
if (Get-Process -Name mashell -ErrorAction SilentlyContinue) { throw 'Proses mashell masih berjalan' }
Write-Output 'Uji pasang, pasang ulang, dan copot: lulus'
