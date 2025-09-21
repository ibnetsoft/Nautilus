Add-Type -AssemblyName System.Drawing
$bitmap = New-Object System.Drawing.Bitmap(32, 32)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.Clear([System.Drawing.Color]::FromArgb(0, 120, 215))
$font = New-Object System.Drawing.Font("Arial", 10, [System.Drawing.FontStyle]::Bold)
$graphics.DrawString("NP", $font, [System.Drawing.Brushes]::White, 6, 9)
$bitmap.Save("icon.ico", [System.Drawing.Imaging.ImageFormat]::Icon)
$graphics.Dispose()
$bitmap.Dispose()
Write-Host "Icon created successfully"