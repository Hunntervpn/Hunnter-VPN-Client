<#
.SYNOPSIS
Extracts the exact official Hunnter_VPN turquoise/cyan H symbol from Image 2
(preserving its exact shape, curves, proportions, and cyan/turquoise gradient)
and generates:
  - src/assets/hunnter-logo.png (clean transparent-background official H logo)
  - src-tauri/icons/icon.ico (genuine multi-resolution Windows ICO: 16,24,32,48,64,128,256)
  - src-tauri/icons/32x32.png, 128x128.png, 128x128@2x.png, icon.png
  - src-tauri/icons/tray-idle.png, tray-connected.png, tray-connecting.png, tray-error.png
#>
param(
    [string]$SourceImage = ""
)
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing

$RepoRoot = Split-Path -Parent $PSScriptRoot
$AssetDir = Join-Path $RepoRoot "src\assets"
$IconsDir = Join-Path $RepoRoot "src-tauri\icons"
$LogoRef  = Join-Path $RepoRoot "src-tauri\assets\official-h-logo.jpg"
New-Item -ItemType Directory -Force -Path $AssetDir, $IconsDir, (Split-Path $LogoRef) | Out-Null

if ($SourceImage -and (Test-Path $SourceImage)) {
    Copy-Item -Force $SourceImage $LogoRef
}
if (-not (Test-Path $LogoRef)) {
    throw "Official logo reference image not found at $LogoRef"
}

$srcBmp = [System.Drawing.Bitmap]::new($LogoRef)
$W = $srcBmp.Width
$H = $srcBmp.Height
Write-Host "Loaded official H logo reference: ${W}x${H}"

# Sample exact uniform dark-navy background from corners
$corners = @(
    $srcBmp.GetPixel(4, 4),
    $srcBmp.GetPixel($W - 5, 4),
    $srcBmp.GetPixel(4, $H - 5),
    $srcBmp.GetPixel($W - 5, $H - 5)
)
$bgR = ($corners | Measure-Object R -Average).Average
$bgG = ($corners | Measure-Object G -Average).Average
$bgB = ($corners | Measure-Object B -Average).Average
Write-Host ("Detected background RGB: ({0:F1}, {1:F1}, {2:F1})" -f $bgR, $bgG, $bgB)

# 1. Extract exact H symbol with smooth anti-aliased alpha matting & color un-premultiplication
$transparentFull = New-Object System.Drawing.Bitmap($W, $H, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$minX = $W; $minY = $H; $maxX = 0; $maxY = 0

for ($y = 0; $y -lt $H; $y++) {
    for ($x = 0; $x -lt $W; $x++) {
        $px = $srcBmp.GetPixel($x, $y)
        # Chroma & Euclidean distance from dark navy background
        $dr = $px.R - $bgR
        $dg = $px.G - $bgG
        $db = $px.B - $bgB
        $dist = [Math]::Sqrt($dr*$dr + $dg*$dg + $db*$db)
        # Cyan/turquoise signal: high G+B relative to dark bg
        $signal = [Math]::Max($px.G - $bgG, $px.B - $bgB)

        # Smooth ramp eliminates JPEG halo artifacts & dark outline fringe on light backgrounds
        $lo = 28.0
        $hi = 105.0
        if ($dist -le $lo -or $signal -le 18.0) {
            $alpha = 0.0
        } elseif ($dist -ge $hi) {
            $alpha = 1.0
        } else {
            $alpha = ($dist - $lo) / ($hi - $lo)
            $alpha = $alpha * $alpha * (3.0 - 2.0 * $alpha) # smoothstep
        }

        if ($alpha -gt 0.02) {
            # Recover clean cyan/turquoise foreground color without dark halo contamination
            if ($alpha -lt 0.99) {
                $effA = [Math]::Max(0.35, $alpha)
                $r = [Math]::Min(255, [Math]::Max(0, [int](($px.R - (1.0 - $effA) * $bgR) / $effA)))
                $g = [Math]::Min(255, [Math]::Max(180, [int](($px.G - (1.0 - $effA) * $bgG) / $effA)))
                $b = [Math]::Min(255, [Math]::Max(195, [int](($px.B - (1.0 - $effA) * $bgB) / $effA)))
            } else {
                $r = $px.R; $g = $px.G; $b = $px.B
            }
            $aInt = [int][Math]::Round($alpha * 255)
            $transparentFull.SetPixel($x, $y, [System.Drawing.Color]::FromArgb($aInt, $r, $g, $b))
            if ($alpha -gt 0.25) {
                if ($x -lt $minX) { $minX = $x }
                if ($y -lt $minY) { $minY = $y }
                if ($x -gt $maxX) { $maxX = $x }
                if ($y -gt $maxY) { $maxY = $y }
            }
        } else {
            $transparentFull.SetPixel($x, $y, [System.Drawing.Color]::FromArgb(0, 0, 0, 0))
        }
    }
}

$symW = $maxX - $minX + 1
$symH = $maxY - $minY + 1
Write-Host "Extracted exact H symbol bounding box: (${minX},${minY}) size ${symW}x${symH}"

# Crop tightly (with 4px breathing room) into square transparent official brand PNG (512x512)
$cropPad = 6
$cx0 = [Math]::Max(0, $minX - $cropPad)
$cy0 = [Math]::Max(0, $minY - $cropPad)
$cw  = [Math]::Min($W - $cx0, $symW + 2 * $cropPad)
$ch  = [Math]::Min($H - $cy0, $symH + 2 * $cropPad)
$cropRect = New-Object System.Drawing.Rectangle($cx0, $cy0, $cw, $ch)

function New-SquareTransparentLogo([int]$size, [double]$fillRatio = 0.88) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)

    $scale = [Math]::Min(($size * $fillRatio) / $cw, ($size * $fillRatio) / $ch)
    $dw = $cw * $scale
    $dh = $ch * $scale
    $dx = ($size - $dw) / 2.0
    $dy = ($size - $dh) / 2.0
    $destRect = New-Object System.Drawing.RectangleF($dx, $dy, $dw, $dh)
    $g.DrawImage($transparentFull, $destRect, [System.Drawing.RectangleF]$cropRect, [System.Drawing.GraphicsUnit]::Pixel)
    $g.Dispose()
    return $bmp
}

# Save high-res transparent official H logo for in-app branding (header, globe, lock screen, about)
$uiLogo = New-SquareTransparentLogo 512 0.92
$uiLogo.Save((Join-Path $AssetDir "hunnter-logo.png"), [System.Drawing.Imaging.ImageFormat]::Png)
$uiLogo.Dispose()

# Helper: Create dark-navy rounded-square Windows App Icon with exact centered turquoise H logo
function New-AppIconBitmap([int]$size, [System.Drawing.Color]$statusDot = [System.Drawing.Color]::Empty, [bool]$transparentTray = $false) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)

    if (-not $transparentTray) {
        # Rounded dark navy / near-black app icon tile with subtle cyan-navy sheen and crisp edge
        $padVal = if ($size -le 24) { 0.5 } else { [Math]::Max(1.0, $size * 0.03) }
        $pad = [float]$padVal
        $rw  = [float]($size - (2.0 * $pad))
        $rect = [System.Drawing.RectangleF]::new($pad, $pad, $rw, $rw)
        $rad  = [float]([Math]::Max(2.5, $size * 0.20))
        $path = New-Object System.Drawing.Drawing2D.GraphicsPath
        $d = [float]($rad * 2.0)
        $path.AddArc($rect.X, $rect.Y, $d, $d, 180, 90)
        $path.AddArc($rect.Right - $d, $rect.Y, $d, $d, 270, 90)
        $path.AddArc($rect.Right - $d, $rect.Bottom - $d, $d, $d, 0, 90)
        $path.AddArc($rect.X, $rect.Bottom - $d, $d, $d, 90, 90)
        $path.CloseFigure()

        $bgBrush = [System.Drawing.Drawing2D.LinearGradientBrush]::new(
            [System.Drawing.PointF]::new(0.0, 0.0),
            [System.Drawing.PointF]::new([float]$size, [float]$size),
            [System.Drawing.Color]::FromArgb(255, 16, 22, 34),
            [System.Drawing.Color]::FromArgb(255, 7, 10, 17)
        )
        $g.FillPath($bgBrush, $path)
        $bgBrush.Dispose()

        # Subtle outer rim highlight so the icon pops cleanly on dark & light Windows taskbars/Explorer
        $bwVal = if ($size -le 24) { 1.0 } else { [Math]::Max(1.2, $size * 0.022) }
        $borderWidth = [float]$bwVal
        $borderPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(115, 28, 226, 226), $borderWidth)
        $g.DrawPath($borderPen, $path)
        $borderPen.Dispose()
        $path.Dispose()
    }

    # Draw exact turquoise/cyan H symbol centered with proper padding (exact aspect ratio preserved!)
    $fill = if ($transparentTray) { 0.88 } elseif ($size -le 24) { 0.78 } else { 0.72 }
    $scale = [Math]::Min(($size * $fill) / $cw, ($size * $fill) / $ch)
    $dw = [float]($cw * $scale)
    $dh = [float]($ch * $scale)
    $dx = [float](($size - $dw) / 2.0)
    $dy = [float](($size - $dh) / 2.0)
    $destRect = [System.Drawing.RectangleF]::new($dx, $dy, $dw, $dh)
    $g.DrawImage($transparentFull, $destRect, [System.Drawing.RectangleF]$cropRect, [System.Drawing.GraphicsUnit]::Pixel)

    # Optional status dot for system tray icons
    if (-not $statusDot.IsEmpty) {
        $dotR = [float]([Math]::Max(4.0, $size * 0.16))
        $cx = [float]($size - $dotR - 1.2)
        $cy = [float]($size - $dotR - 1.2)
        $ringBrush = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 8, 12, 20))
        $g.FillEllipse($ringBrush, [float]($cx - $dotR - 1.5), [float]($cy - $dotR - 1.5), [float](($dotR + 1.5)*2.0), [float](($dotR + 1.5)*2.0))
        $ringBrush.Dispose()
        $dotBrush = [System.Drawing.SolidBrush]::new($statusDot)
        $g.FillEllipse($dotBrush, [float]($cx - $dotR), [float]($cy - $dotR), [float]($dotR*2.0), [float]($dotR*2.0))
        $dotBrush.Dispose()
    }

    $g.Dispose()
    return $bmp
}

function Convert-BitmapToPngBytes([System.Drawing.Bitmap]$bmp) {
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bytes = $ms.ToArray()
    $ms.Dispose()
    return $bytes
}

function Convert-BitmapToIcoDibBytes([System.Drawing.Bitmap]$bmp) {
    # Genuine 32-bit BGRA Windows ICO DIB (BITMAPINFOHEADER + bottom-up BGRA + AND mask)
    $w = $bmp.Width
    $h = $bmp.Height
    $ms = New-Object System.IO.MemoryStream
    $bw = New-Object System.IO.BinaryWriter($ms)
    # BITMAPINFOHEADER (40 bytes) — biHeight must be 2*h for ICO (XOR + AND)
    $bw.Write([uint32]40)           # biSize
    $bw.Write([int32]$w)            # biWidth
    $bw.Write([int32]($h * 2))      # biHeight
    $bw.Write([uint16]1)            # biPlanes
    $bw.Write([uint16]32)           # biBitCount
    $bw.Write([uint32]0)            # biCompression (BI_RGB)
    $bw.Write([uint32]($w * $h * 4))# biSizeImage
    $bw.Write([int32]0)             # biXPelsPerMeter
    $bw.Write([int32]0)             # biYPelsPerMeter
    $bw.Write([uint32]0)            # biClrUsed
    $bw.Write([uint32]0)            # biClrImportant

    # XOR image (bottom-up BGRA)
    for ($y = $h - 1; $y -ge 0; $y--) {
        for ($x = 0; $x -lt $w; $x++) {
            $c = $bmp.GetPixel($x, $y)
            $bw.Write([byte]$c.B)
            $bw.Write([byte]$c.G)
            $bw.Write([byte]$c.R)
            $bw.Write([byte]$c.A)
        }
    }

    # AND mask (1bpp, rows padded to 4 bytes, bottom-up; 1=transparent, 0=opaque)
    $rowBytes = [int]([Math]::Ceiling($w / 32.0) * 4)
    for ($y = $h - 1; $y -ge 0; $y--) {
        $row = New-Object byte[] $rowBytes
        for ($x = 0; $x -lt $w; $x++) {
            $c = $bmp.GetPixel($x, $y)
            if ($c.A -lt 128) {
                $byteIdx = [int][Math]::Floor($x / 8)
                $bitIdx  = 7 - ($x % 8)
                $row[$byteIdx] = $row[$byteIdx] -bor (1 -shl $bitIdx)
            }
        }
        $bw.Write($row)
    }

    $bw.Flush()
    $bytes = $ms.ToArray()
    $bw.Dispose(); $ms.Dispose()
    return $bytes
}

# 2. Generate all 7 required Windows ICO resolutions: 16, 24, 32, 48, 64, 128, 256
$icoSizes = @(16, 24, 32, 48, 64, 128, 256)
$entries = @()
$pngMap  = @{}

foreach ($sz in $icoSizes) {
    $bmp = New-AppIconBitmap $sz
    $pngMap[$sz] = Convert-BitmapToPngBytes $bmp
    # Use native 32-bit DIB for <= 64px (universal NSIS/Explorer compat) and PNG for 128 & 256px
    $icoPayload = if ($sz -le 64) { Convert-BitmapToIcoDibBytes $bmp } else { $pngMap[$sz] }
    $entries += [PSCustomObject]@{ Size = $sz; Data = $icoPayload }
    $bmp.Dispose()
}

# Write genuine multi-resolution Windows .ico file
$icoPath = Join-Path $IconsDir "icon.ico"
$fs = [System.IO.File]::Create($icoPath)
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([uint16]0)                 # idReserved
$bw.Write([uint16]1)                 # idType = 1 (ICON)
$bw.Write([uint16]$entries.Count)    # idCount = 7

$offset = 6 + ($entries.Count * 16)
foreach ($e in $entries) {
    $dim = if ($e.Size -ge 256) { [byte]0 } else { [byte]$e.Size }
    $bw.Write($dim)                  # bWidth
    $bw.Write($dim)                  # bHeight
    $bw.Write([byte]0)               # bColorCount
    $bw.Write([byte]0)               # bReserved
    $bw.Write([uint16]1)             # wPlanes
    $bw.Write([uint16]32)            # wBitCount
    $bw.Write([uint32]$e.Data.Length)# dwBytesInRes
    $bw.Write([uint32]$offset)       # dwImageOffset
    $offset += $e.Data.Length
}
foreach ($e in $entries) {
    $bytesArr = [byte[]]$e.Data
    $fs.Write($bytesArr, 0, $bytesArr.Length)
}
$bw.Flush(); $bw.Dispose(); $fs.Dispose()

# Save Tauri standard PNG icons
[System.IO.File]::WriteAllBytes((Join-Path $IconsDir "32x32.png"), $pngMap[32])
[System.IO.File]::WriteAllBytes((Join-Path $IconsDir "128x128.png"), $pngMap[128])
[System.IO.File]::WriteAllBytes((Join-Path $IconsDir "128x128@2x.png"), $pngMap[256])
[System.IO.File]::WriteAllBytes((Join-Path $IconsDir "icon.png"), $pngMap[256])

# Save System Tray Icons (32x32 crisp turquoise H with status dot)
$traySpecs = @{
    "tray-idle.png"       = [System.Drawing.Color]::Empty
    "tray-connected.png"  = [System.Drawing.Color]::FromArgb(255, 34, 211, 122)
    "tray-connecting.png" = [System.Drawing.Color]::FromArgb(255, 245, 185, 45)
    "tray-error.png"      = [System.Drawing.Color]::FromArgb(255, 239, 68, 68)
}
foreach ($kv in $traySpecs.GetEnumerator()) {
    $tbmp = New-AppIconBitmap 32 $kv.Value $true
    $tbmp.Save((Join-Path $IconsDir $kv.Key), [System.Drawing.Imaging.ImageFormat]::Png)
    $tbmp.Dispose()
}

$transparentFull.Dispose()
$srcBmp.Dispose()

Write-Host "`nGenerated official turquoise H icon suite:"
Get-ChildItem $IconsDir | Format-Table Name, Length
Get-Item (Join-Path $AssetDir "hunnter-logo.png") | Format-Table Name, Length
