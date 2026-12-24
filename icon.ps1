Add-Type -AssemblyName System.Drawing
$stream=[IO.File]::Create("$PSScriptRoot\Probel.ico")
$writer=[IO.BinaryWriter]::new($stream)
$sizes=16,20,24,32,40,48,64,128
$writer.Write([int16]0);$writer.Write([int16]1);$writer.Write([int16]$sizes.Length)
$offset=6+16*$sizes.Length
foreach($s in $sizes){
 $img=[Drawing.Bitmap]::new($s,$s)
 $g=[Drawing.Graphics]::FromImage($img)
 $g.SmoothingMode="AntiAlias"
 $g.ScaleTransform($s/64,$s/64)
 $g.FillEllipse([Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(0,116,94)),1,1,62,62)
 $pen=[Drawing.Pen]::new([Drawing.Color]::White,6)
 $pen.LineJoin="Round"
 $g.DrawLines($pen,[Drawing.Point[]]@([Drawing.Point]::new(14,32),[Drawing.Point]::new(14,44),[Drawing.Point]::new(50,44),[Drawing.Point]::new(50,32)))
 $g.DrawLines($pen,[Drawing.Point[]]@([Drawing.Point]::new(21,23),[Drawing.Point]::new(29,31),[Drawing.Point]::new(44,16)))
 $ms=[IO.MemoryStream]::new()
 $img.Save($ms,[Drawing.Imaging.ImageFormat]::Png)
 $writer.Write([byte]$s);$writer.Write([byte]$s);$writer.Write([int16]0)
 $writer.Write([int16]1);$writer.Write([int16]32)
 $writer.Write([int]$ms.Length);$writer.Write([int]$offset)
 $pos=$stream.Position;$stream.Position=$offset
 $writer.Write($ms.ToArray());$offset+=$ms.Length;$stream.Position=$pos
 $ms.Dispose();$g.Dispose();$img.Dispose()
}
$writer.Dispose()
