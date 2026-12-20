# Rebuild the multi-resolution Windows icon and its light/dark size proof.
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$references=if($PSVersionTable.PSEdition -eq 'Core'){
 'System.Drawing.Common','System.Drawing.Primitives','System.Private.Windows.Core','System.Private.Windows.GdiPlus'
}else{'System.Drawing'}
Add-Type -Path (Join-Path $PSScriptRoot 'IconArt.cs') -ReferencedAssemblies $references
$sizes=16,20,24,32,40,48,64,96,128,256
$proof=[Drawing.Bitmap]::new(524,216)
$canvas=[Drawing.Graphics]::FromImage($proof)
$canvas.Clear([Drawing.Color]::FromArgb(245,245,243))
$canvas.FillRectangle([Drawing.Brushes]::Black,0,108,524,108)
$writer=[IO.BinaryWriter]::new([IO.MemoryStream]::new())
$writer.Write([uint16]0)
$writer.Write([uint16]1)
$writer.Write([uint16]$sizes.Count)
$offset=6+16*$sizes.Count
$x=16
$frames=foreach($size in $sizes){
 $bitmap=[IconArt]::Render($size)
 if($size -le 96){
  foreach($y in 54,162){$canvas.DrawImageUnscaled($bitmap,$x,($y-$size/2))}
  $x+=$size+18
 }
 $png=[IO.MemoryStream]::new()
 $bitmap.Save($png,[Drawing.Imaging.ImageFormat]::Png)
 $bitmap.Dispose()
 $edge=$size%256
 $writer.Write([byte[]]($edge,$edge,0,0))
 $writer.Write([uint16]1)
 $writer.Write([uint16]32)
 $writer.Write([uint32]$png.Length)
 $writer.Write([uint32]$offset)
 $offset+=$png.Length
 $png
}
foreach($png in $frames){$writer.Write($png.ToArray());$png.Dispose()}
[IO.File]::WriteAllBytes((Join-Path $PSScriptRoot 'awesomo3000.ico'),$writer.BaseStream.ToArray())
$writer.Dispose()
$canvas.Dispose()
New-Item -ItemType Directory -Force (Join-Path $PSScriptRoot 'checks') | Out-Null
$proof.Save((Join-Path $PSScriptRoot 'checks\icon-preview.png'),[Drawing.Imaging.ImageFormat]::Png)
$proof.Dispose()
[IO.File]::WriteAllBytes((Join-Path $PSScriptRoot 'checks\app-icon.png'),$frames[-1].ToArray())
