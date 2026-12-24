$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force -Path dist\data | Out-Null
python -X utf8 expand.py
if ($LASTEXITCODE) {throw 'Failed to prepare dictionary'}
rustc -O index.rs -o dist\index.exe
if ($LASTEXITCODE) {throw 'Failed to build indexer'}
.\dist\index.exe dist\data\full.txt dist\data\words.idx
if ($LASTEXITCODE) {throw 'Failed to build dictionary'}
Copy-Item -LiteralPath dist\data\words.idx -Destination words.idx
cargo test --release --locked dictionary -- --ignored
if ($LASTEXITCODE) {throw 'Dictionary verification failed'}
