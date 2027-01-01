# Membuat file assets/mashell.ico multi-ukuran (16, 24, 32, 48, 256 px)
# dari file gambar (.svg, .png, .jpg, .jpeg, .webp, .bmp, .gif, .tiff, .ico).
#
# Pemakaian:
#   pwsh scripts/buat-ikon.ps1
#   pwsh scripts/buat-ikon.ps1 -InputFile assets\logo-2-monogram.svg
#   pwsh scripts/buat-ikon.ps1 -SourceDir folder_gambar -Auto

param(
    [string]$InputFile = '',
    [string]$SourceDir = 'assets',
    [string]$OutputFile = 'assets\mashell.ico',
    [switch]$Auto
)

$ErrorActionPreference = 'Stop'

$SupportedExtensions = @(
    '.svg', '.png', '.jpg', '.jpeg', '.webp', '.bmp', '.gif', '.tiff', '.tif', '.ico'
)

function Get-BackupPath {
    param([string]$TargetPath)

    $first = "$TargetPath.old"
    if (-not (Test-Path -LiteralPath $first)) {
        return $first
    }

    $index = 2
    while (Test-Path -LiteralPath "$TargetPath.old.$index") {
        $index++
    }
    return "$TargetPath.old.$index"
}

function Select-SourceImage {
    param([string]$FileArg, [string]$Folder, [string]$OutPath, [bool]$UseAuto)

    if ($FileArg) {
        if (-not (Test-Path -LiteralPath $FileArg)) {
            Write-Host "File gambar tidak ditemukan: '$FileArg'" -ForegroundColor Yellow
            Write-Host "Pastikan path file benar lalu coba lagi."
            return $null
        }
        $ext = [System.IO.Path]::GetExtension($FileArg).ToLowerInvariant()
        if ($SupportedExtensions -notcontains $ext) {
            Write-Host "Format file '$ext' belum didukung." -ForegroundColor Yellow
            Write-Host "Format yang didukung: $($SupportedExtensions -join ', ')"
            return $null
        }
        return (Resolve-Path -LiteralPath $FileArg).Path
    }

    if (-not (Test-Path -LiteralPath $Folder)) {
        Write-Host "Folder '$Folder' tidak ditemukan." -ForegroundColor Yellow
        Write-Host "Buat folder '$Folder' dan taruh file gambar logo di dalamnya, lalu jalankan ulang skrip ini."
        return $null
    }

    $outFull = [System.IO.Path]::GetFullPath($OutPath)
    $candidates = Get-ChildItem -LiteralPath $Folder -File | Where-Object {
        $ext = $_.Extension.ToLowerInvariant()
        $full = [System.IO.Path]::GetFullPath($_.FullName)
        ($SupportedExtensions -contains $ext) -and
        ($full -ne $outFull) -and
        ($_.Name -notlike '*.old*')
    } | Sort-Object Name

    if (-not $candidates -or $candidates.Count -eq 0) {
        Write-Host "Tidak ada file gambar sumber di folder '$Folder'." -ForegroundColor Yellow
        Write-Host "Format yang didukung: $($SupportedExtensions -join ', ')"
        Write-Host "Silakan taruh foto/logo di folder '$Folder' lalu jalankan ulang skrip ini."
        return $null
    }

    if ($candidates.Count -eq 1) {
        $picked = $candidates[0]
        Write-Host "Ditemukan 1 gambar (dipilih otomatis): $($picked.Name)" -ForegroundColor Cyan
        return $picked.FullName
    }

    if ($UseAuto) {
        $picked = $candidates[0]
        Write-Host "Mode otomatis memilih gambar pertama: $($picked.Name)" -ForegroundColor Cyan
        return $picked.FullName
    }

    Write-Host "Ditemukan $($candidates.Count) gambar di '$Folder':" -ForegroundColor Cyan
    for ($i = 0; $i -lt $candidates.Count; $i++) {
        $num = $i + 1
        Write-Host "  [$num] $($candidates[$i].Name)"
    }

    $raw = Read-Host "Pilih nomor gambar yang ingin dijadikan mashell.ico (Enter = 1)"
    if ([string]::IsNullOrWhiteSpace($raw)) {
        return $candidates[0].FullName
    }

    $choice = 0
    if (-not [int]::TryParse($raw.Trim(), [ref]$choice) -or $choice -lt 1 -or $choice -gt $candidates.Count) {
        Write-Host "Pilihan '$raw' tidak valid. Masukkan angka 1 sampai $($candidates.Count)." -ForegroundColor Yellow
        return $null
    }

    return $candidates[$choice - 1].FullName
}

$selectedPath = Select-SourceImage -FileArg $InputFile -Folder $SourceDir -OutPath $OutputFile -UseAuto:$Auto
if (-not $selectedPath) {
    return
}

$pythonCmd = Get-Command python -ErrorAction SilentlyContinue
if (-not $pythonCmd) {
    Write-Host "Python belum ditemukan di PATH." -ForegroundColor Yellow
    Write-Host "Pasang Python 3 + Pillow (pip install pillow) untuk mengonversi gambar ke .ico."
    return
}

$outFull = [System.IO.Path]::GetFullPath($OutputFile)
$outDir = [System.IO.Path]::GetDirectoryName($outFull)
if (-not (Test-Path -LiteralPath $outDir)) {
    New-Item -ItemType Directory -Path $outDir -Force | Out-Null
}

$tmpIco = Join-Path $env:TEMP ("mashell_ico_stage_" + [guid]::NewGuid().ToString('N') + ".ico")
$tmpSvgPng = Join-Path $env:TEMP ("mashell_svg_stage_" + [guid]::NewGuid().ToString('N') + ".png")

try {
    $ext = [System.IO.Path]::GetExtension($selectedPath).ToLowerInvariant()
    $rasterInput = $selectedPath

    if ($ext -eq '.svg') {
        $svgRendered = $false

        if (Get-Command magick -ErrorAction SilentlyContinue) {
            & magick -background none -density 384 $selectedPath -resize 256x256 $tmpSvgPng
            if ($LASTEXITCODE -eq 0 -and (Test-Path -LiteralPath $tmpSvgPng)) {
                $svgRendered = $true
            }
        }
        elseif (Get-Command resvg -ErrorAction SilentlyContinue) {
            & resvg --width 256 --height 256 $selectedPath $tmpSvgPng
            if ($LASTEXITCODE -eq 0 -and (Test-Path -LiteralPath $tmpSvgPng)) {
                $svgRendered = $true
            }
        }
        elseif (Get-Command inkscape -ErrorAction SilentlyContinue) {
            & inkscape $selectedPath --export-type=png --export-filename="$tmpSvgPng" -w 256 -h 256
            if ($LASTEXITCODE -eq 0 -and (Test-Path -LiteralPath $tmpSvgPng)) {
                $svgRendered = $true
            }
        }
        else {
            $pySvgScript = @'
import sys
src, dst = sys.argv[1], sys.argv[2]
try:
    import resvg_py
    png_bytes = resvg_py.svg_to_bytes(svg_path=src, width=256, height=256)
    with open(dst, "wb") as f:
        f.write(png_bytes)
    sys.exit(0)
except ImportError:
    pass
try:
    import cairosvg
    cairosvg.svg2png(url=src, write_to=dst, output_width=256, output_height=256)
    sys.exit(0)
except ImportError:
    pass
sys.exit(42)
'@
            $pySvgScript | & python - $selectedPath $tmpSvgPng
            if ($LASTEXITCODE -eq 0 -and (Test-Path -LiteralPath $tmpSvgPng)) {
                $svgRendered = $true
            }
            elseif ($LASTEXITCODE -ne 42) {
                Write-Host "Gagal merender file SVG '$selectedPath'." -ForegroundColor Yellow
                return
            }
        }

        if (-not $svgRendered) {
            Write-Host "File yang dipilih berformat .svg, tetapi renderer SVG belum terpasang di PC ini." -ForegroundColor Yellow
            Write-Host "Pilihan termudah:"
            Write-Host "  1. Pasang renderer ringan Python:  pip install resvg-py"
            Write-Host "  2. Atau simpan gambar sebagai .png/.jpg di folder '$SourceDir' lalu jalankan ulang skrip ini."
            return
        }

        $rasterInput = $tmpSvgPng
    }

    $pyIcoScript = @'
import sys
try:
    from PIL import Image
except ImportError:
    print("MISSING_PILLOW")
    sys.exit(43)

src, dst = sys.argv[1], sys.argv[2]
try:
    with Image.open(src) as im:
        rgba = im.convert("RGBA")
        w, h = rgba.size
        side = max(w, h, 256)
        canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
        scale = min(side / w, side / h)
        nw = max(1, round(w * scale))
        nh = max(1, round(h * scale))
        if (nw, nh) != (w, h):
            rgba = rgba.resize((nw, nh), Image.Resampling.LANCZOS)
        offset = ((side - nw) // 2, (side - nh) // 2)
        canvas.paste(rgba, offset, rgba)
        canvas.save(
            dst,
            format="ICO",
            sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (256, 256)],
        )
except Exception as exc:
    print(f"ICON_ERROR: {exc}")
    sys.exit(1)
'@

    $pyOutput = $pyIcoScript | & python - $rasterInput $tmpIco 2>&1
    if ($LASTEXITCODE -eq 43) {
        Write-Host "Modul Python 'Pillow' belum terpasang." -ForegroundColor Yellow
        Write-Host "Jalankan 'pip install pillow' lalu coba lagi."
        return
    }
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $tmpIco)) {
        Write-Host "Gagal mengonversi gambar '$selectedPath' menjadi .ico." -ForegroundColor Yellow
        if ($pyOutput) {
            Write-Host ($pyOutput | Out-String).Trim()
        }
        return
    }

    if (Test-Path -LiteralPath $outFull) {
        $backupPath = Get-BackupPath -TargetPath $outFull
        Move-Item -LiteralPath $outFull -Destination $backupPath
        Write-Host "Ikon lama dicadangkan ke: $backupPath" -ForegroundColor DarkGray
    }

    Move-Item -LiteralPath $tmpIco -Destination $outFull
    Write-Host "Berhasil membuat '$OutputFile' dari '$([System.IO.Path]::GetFileName($selectedPath))' (16, 24, 32, 48, 256 px)." -ForegroundColor Green
    Write-Host "Jalankan 'cargo build' atau 'cargo run' untuk menyematkan ikon baru ke mashell.exe."
}
finally {
    if (Test-Path -LiteralPath $tmpIco) {
        Remove-Item -LiteralPath $tmpIco -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $tmpSvgPng) {
        Remove-Item -LiteralPath $tmpSvgPng -Force -ErrorAction SilentlyContinue
    }
}
