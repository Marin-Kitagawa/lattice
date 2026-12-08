param([string]$In, [string]$Out, [int]$Left = 0, [int]$Top = 0, [int]$Width = 400, [int]$Height = 400, [int]$Step = 50)
Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile($In)
$rect = New-Object System.Drawing.Rectangle($Left, $Top, $Width, $Height)
$crop = $img.Clone($rect, $img.PixelFormat)
$g = [System.Drawing.Graphics]::FromImage($crop)
$g.PageUnit = [System.Drawing.GraphicsUnit]::Pixel
$pen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(110, 255, 0, 128), 1)
$font = New-Object System.Drawing.Font("Consolas", 11)
$brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 255, 0, 128))
for ($py = 0; $py -lt $Height; $py += $Step) {
    $g.DrawLine($pen, 0, $py, $Width, $py)
    $g.DrawString("$($py + $Top)", $font, $brush, 1, $py)
}
for ($px = 0; $px -lt $Width; $px += $Step) {
    $g.DrawLine($pen, $px, 0, $px, $Height)
    $g.DrawString("$($px + $Left)", $font, $brush, $px, 1)
}
$crop.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $crop.Dispose(); $img.Dispose()
Write-Output "crop saved"
