$ErrorActionPreference="Stop"
Set-Location $PSScriptRoot
$framework="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
$flags=@('/nologo','/platform:x64','/optimize+','/codepage:65001',"/lib:$framework\WPF",'/r:UIAutomationClient.dll,UIAutomationTypes.dll,WindowsBase.dll','/resource:words.idx.gz,words.idx.gz','WordIndex.cs','/resource:lexicon.txt,lexicon.txt','/r:System.Web.Extensions.dll','/resource:release-public.xml,release-public.xml','Spelling.cs','Monitor.cs','Updates.cs','Startup.cs')
& "$framework\csc.exe" /target:winexe /win32icon:Probel.ico /out:Probel.new.exe @flags Tray.cs
if($LASTEXITCODE){throw 'Build failed'}
& "$framework\csc.exe" /define:TEST /main:Check /win32icon:Probel.ico /target:exe /out:Check.exe @flags Check.cs Tray.cs
if($LASTEXITCODE){throw 'Test build failed'}
