#Requires -Version 7.2
# Sign only the matching, locally built Smooth PRM x64 MSI. The release workflow
# passes PKCS#8 through a step-scoped secret. Maintainers can opt into a DPAPI backup.
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [switch]$LocalKey
)

$ErrorActionPreference = 'Stop'
$name = "Smooth-PRM-$Version-x64.msi"
$path = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..\out\$name")).Path
$expected = [IO.File]::ReadAllBytes((Join-Path $PSScriptRoot 'prm-update-public-key.bin'))
if ($expected.Length -ne 72 -or $expected[0] -ne 0x45 -or $expected[1] -ne 0x43 -or $expected[2] -ne 0x53 -or $expected[3] -ne 0x31) { throw "Initialize the separate Smooth PRM signing key first." }
$installer = New-Object -ComObject WindowsInstaller.Installer
$database = $installer.OpenDatabase($path, 0)
function Read-Property([string]$property) {
    $view = $database.OpenView("SELECT ``Value`` FROM ``Property`` WHERE ``Property`` = '$property'")
    try {
        [void]$view.Execute()
        $row = $view.Fetch()
        return $row.StringData(1)
    } finally {
        [void]$view.Close()
    }
}
if ((Read-Property ProductName) -cne 'Smooth PRM' -or
    (Read-Property ProductVersion) -cne $Version -or
    (Read-Property UpgradeCode) -ne '{0A4880BC-80EA-4BA9-BDBB-151B396D1C18}' -or
    $installer.SummaryInformation($path, 0).Property(7) -notlike 'x64;*') {
    throw 'Wrong product, version or architecture.'
}

$size = (Get-Item -LiteralPath $path).Length
if ($size -lt 1 -or $size -gt 64MB) { throw 'Unexpected MSI size.' }
$digest = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
# Together with release::Version::manifest this defines the on-wire format (UTF-8, LF).
$text = "Smooth PRM update v1`nduongdvh/HD-Smooth-PRM`nsmooth-prm-v$Version`n$name`n$size`n$digest`n"
$manifest = [Text.Encoding]::UTF8.GetBytes($text)
$key = [Security.Cryptography.ECDsaCng]::new()
try {
    if ($LocalKey) {
        $backup = Join-Path $env:LOCALAPPDATA 'SmoothPrmSigning\update-v1.dpapi'
        $pkcs8 = [Security.Cryptography.ProtectedData]::Unprotect(
            [IO.File]::ReadAllBytes($backup), $null, [Security.Cryptography.DataProtectionScope]::CurrentUser)
    } else {
        if (-not $env:SMOOTH_PRM_UPDATE_SIGNING_KEY) { throw 'Missing Smooth PRM release signing key.' }
        $pkcs8 = [Convert]::FromBase64String($env:SMOOTH_PRM_UPDATE_SIGNING_KEY)
    }
    $count = 0
    $key.ImportPkcs8PrivateKey($pkcs8, [ref]$count)
    $public = $key.Key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
    if ($count -ne $pkcs8.Length -or -not [Security.Cryptography.CryptographicOperations]::FixedTimeEquals($public, $expected)) {
        throw 'The signing key does not match the public key embedded in Smooth PRM.'
    }
    $signature = $key.SignData($manifest, [Security.Cryptography.HashAlgorithmName]::SHA256,
        [Security.Cryptography.DSASignatureFormat]::IeeeP1363FixedFieldConcatenation)
    [IO.File]::WriteAllBytes("$path.sig", $signature)
    Write-Host "Signed $name ($size bytes, SHA-256 $digest)"
} finally {
    if ($pkcs8) { [Array]::Clear($pkcs8) }
    $key.Dispose()
}
