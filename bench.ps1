Set-Location $PSScriptRoot
node variations.js
if($LASTEXITCODE){throw 'Node.js required for generated test cases'}
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /codepage:65001 /optimize+ /out:Bench.exe /resource:words.idx.gz,words.idx.gz WordIndex.cs /resource:lexicon.txt,lexicon.txt Bench.cs Spelling.cs
if($LASTEXITCODE){throw "build error"}
.\Bench.exe
