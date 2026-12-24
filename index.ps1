$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$work=Join-Path $PSScriptRoot 'dist'
New-Item -ItemType Directory -Force -Path $work | Out-Null
$compiler=Join-Path $work 'index.exe'
$plain=Join-Path $work 'words.txt'
$packed=Join-Path $work 'words.idx'
rustc -O index.rs -o $compiler
if($LASTEXITCODE){throw 'rustc failed'}
$inputFile=[IO.File]::OpenRead("$PSScriptRoot\words.gz")
try {
    $stream=[IO.Compression.GZipStream]::new($inputFile,[IO.Compression.CompressionMode]::Decompress)
    $output=[IO.File]::Create($plain)
    try { $stream.CopyTo($output) } finally { $output.Dispose(); $stream.Dispose() }
} finally { $inputFile.Dispose() }
& $compiler $plain $packed
if($LASTEXITCODE){throw 'Index generation failed'}
$data=[IO.File]::OpenRead($packed)
try {
    $file=[IO.File]::Create("$PSScriptRoot\words.idx.gz")
    $stream=[IO.Compression.GZipStream]::new($file,[IO.Compression.CompressionLevel]::Optimal)
    try { $data.CopyTo($stream) } finally { $stream.Dispose(); $file.Dispose() }
} finally { $data.Dispose() }
