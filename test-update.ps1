param([string]$Image='Probel.new.exe')
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$folder=Join-Path $PSScriptRoot ('test-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $folder | Out-Null
$out=Join-Path $folder 'Probel.exe'
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 /r:System.Web.Extensions.dll /resource:release-public.xml,release-public.xml "/out:$out" Updates.cs UpdateTest.cs
if($LASTEXITCODE){throw 'build failed'}
& $out $Image "$Image.sig"
if($LASTEXITCODE){throw "test failed $LASTEXITCODE"}
