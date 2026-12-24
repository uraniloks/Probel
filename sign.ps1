param([switch]$Init,[string]$File="Probel.exe")
$ErrorActionPreference="Stop"
Set-Location $PSScriptRoot
$settings=[Security.Cryptography.CspParameters]::new(24)
$settings.KeyContainerName="Probel-Release-v1"
$settings.Flags=[Security.Cryptography.CspProviderFlags]::UseNonExportableKey
if(!$Init){$settings.Flags=[Security.Cryptography.CspProviderFlags]::UseExistingKey}
$key=[Security.Cryptography.RSACryptoServiceProvider]::new(3072,$settings)
try {
    $key.PersistKeyInCsp=$true
    $public=$key.ToXmlString($false)
    if($Init){
        if(Test-Path release-public.xml){throw 'Public key already exists'}
        [IO.File]::WriteAllText("$PSScriptRoot\release-public.xml",$public)
        return
    }
    if($public -cne (Get-Content release-public.xml -Raw).Trim()){throw 'Wrong signing key'}
    $path=(Resolve-Path -LiteralPath $File).Path
    $signature=$key.SignData([IO.File]::ReadAllBytes($path),'SHA256')
    [IO.File]::WriteAllBytes("$path.sig",$signature)
}finally{$key.Dispose()}
