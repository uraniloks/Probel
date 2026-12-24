$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --release --locked
if ($LASTEXITCODE) {throw 'Build failed'}
cargo test --release --locked
if ($LASTEXITCODE) {throw 'Unit tests failed'}
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item -LiteralPath target\release\Probel.exe -Destination dist\Probel.exe
