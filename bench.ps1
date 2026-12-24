$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
node variations.js
if ($LASTEXITCODE) {throw 'Node.js required for generated test cases'}
foreach ($case in @('generated','workload')) {
    cargo test --release --locked $case -- --ignored --nocapture
    if ($LASTEXITCODE) {throw "Failed test $case"}
}
