#Requires -Version 7.2
# Run once as the repository maintainer, in your own Windows account.
# Re-running restores the same key from DPAPI; never overwrite or rotate it casually.
$ErrorActionPreference = 'Stop'
$repo = 'duongdvh/HD-Smooth-PRM'
$backup = Join-Path $env:LOCALAPPDATA 'SmoothPrmSigning\update-v1.dpapi'
$publicPath = Join-Path $PSScriptRoot 'prm-update-public-key.bin'
$existing = [IO.File]::ReadAllBytes($publicPath)
if ($existing.Length -ne 72) { throw 'Expected a P-256 public key.' }
if (($existing | Where-Object { $_ -ne 0 }) -and -not (Test-Path -LiteralPath $backup)) {
    throw 'A signing key is already configured. No matching local backup exists; keep the existing Actions secret.'
}
$null = Get-Command gh -ErrorAction Stop
gh auth status
if ($LASTEXITCODE -ne 0) { throw 'Authenticate GitHub CLI first.' }
$key = $null
$pkcs8 = $null
try {
    if (Test-Path -LiteralPath $backup) {
        $pkcs8 = [Security.Cryptography.ProtectedData]::Unprotect(
            [IO.File]::ReadAllBytes($backup), $null, [Security.Cryptography.DataProtectionScope]::CurrentUser)
        $key = [Security.Cryptography.ECDsaCng]::new()
        $count = 0
        $key.ImportPkcs8PrivateKey($pkcs8, [ref]$count)
        if ($count -ne $pkcs8.Length) { throw 'Invalid key backup.' }
    } else {
        $params = [Security.Cryptography.CngKeyCreationParameters]::new()
        $params.ExportPolicy = [Security.Cryptography.CngExportPolicies]::AllowPlaintextExport
        $cng = [Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::ECDsaP256, $null, $params)
        try { $key = [Security.Cryptography.ECDsaCng]::new($cng) } finally { $cng.Dispose() }
        $pkcs8 = $key.ExportPkcs8PrivateKey()
        $protected = [Security.Cryptography.ProtectedData]::Protect($pkcs8, $null, [Security.Cryptography.DataProtectionScope]::CurrentUser)
        New-Item -ItemType Directory -Force (Split-Path $backup) | Out-Null
        $file = [IO.File]::Open($backup, [IO.FileMode]::CreateNew)
        try { $file.Write($protected, 0, $protected.Length) } finally { $file.Dispose() }
    }
    $public = $key.Key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
    $existing = [IO.File]::ReadAllBytes($publicPath)
    if ($existing.Length -ne 72 -or $public.Length -ne 72) { throw 'Expected a P-256 public key.' }
    if (($existing | Where-Object { $_ -ne 0 }) -and -not [Security.Cryptography.CryptographicOperations]::FixedTimeEquals($existing, $public)) {
        throw 'A different public key already exists; stop rather than rotate the release key.'
    }
    # Send PKCS#8 to GitHub over stdin; do not print it or put it on the command line.
    [Convert]::ToBase64String($pkcs8) | gh secret set SMOOTH_PRM_UPDATE_SIGNING_KEY --repo $repo
    if ($LASTEXITCODE -ne 0) { throw 'Could not store Actions secret; backup retained for retry.' }
    [IO.File]::WriteAllBytes($publicPath, $public)
    Write-Host 'Signing key configured. Commit only installer/prm-update-public-key.bin; retain the DPAPI backup.'
} finally {
    if ($pkcs8) { [Array]::Clear($pkcs8) }
    if ($key) { $key.Dispose() }
}
