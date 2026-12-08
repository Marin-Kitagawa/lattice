param([string]$In, [string]$Out)
Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile($In)
$bmp = New-Object System.Drawing.Bitmap($img.Width, $img.Height)
$bmp.SetResolution(96, 96)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
$g.DrawImage($img, (New-Object System.Drawing.Rectangle(0, 0, $img.Width, $img.Height)))
$pen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(110, 255, 0, 128), 1)
$font = New-Object System.Drawing.Font("Consolas", 18)
$brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 255, 0, 128))
for ($x = 0; $x -lt $img.Width; $x += 100) {
    $g.DrawLine($pen, $x, 0, $x, $img.Height)
    if ($x % 200 -eq 0) { $g.DrawString("$x", $font, $brush, ($x + 2), 2) }
}
for ($y = 0; $y -lt $img.Height; $y += 100) {
    $g.DrawLine($pen, 0, $y, $img.Width, $y)
    if ($y % 200 -eq 0) { $g.DrawString("$y", $font, $brush, 2, ($y + 2)) }
}
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $img.Dispose()
Write-Output "grid saved $($img.Width)x$($img.Height)"
