Add-Type -AssemblyName System.Drawing

# Create a bitmap
$bitmap = New-Object System.Drawing.Bitmap(32, 32)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)

# Set background and draw text
$graphics.Clear([System.Drawing.Color]::Navy)
$font = New-Object System.Drawing.Font("Arial", 12, [System.Drawing.FontStyle]::Bold)
$brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::White)
$graphics.DrawString("NP", $font, $brush, 5, 8)

# Create icon from bitmap - use proper Windows API
$icon = [System.Drawing.Icon]::FromHandle($bitmap.GetHicon())

# Save as proper ICO format
$fileStream = [System.IO.File]::Create("icon.ico")
$icon.Save($fileStream)
$fileStream.Close()

# Cleanup
$graphics.Dispose()
$bitmap.Dispose()
$font.Dispose()
$brush.Dispose()
$icon.Dispose()

Write-Host "Icon created successfully with proper Windows ICO format"