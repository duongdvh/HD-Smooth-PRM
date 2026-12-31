# Run on a fresh Windows CI runner after building both packages.
$ErrorActionPreference = 'Stop'
$results = New-Item -ItemType Directory -Force 'out/acceptance'
$legacy = (Get-Item 'legacy-source/out/Smooth-Pro-*-x64.msi').FullName
$current = (Get-Item 'out/Smooth-PRM-*-x64.msi').FullName
$installed = Join-Path $env:LOCALAPPDATA 'Programs/Smooth Pro/smooth.exe'
$oldLink = Join-Path ([Environment]::GetFolderPath('Programs')) 'Smooth Pro.lnk'
$newLink = Join-Path ([Environment]::GetFolderPath('Programs')) 'Smooth PRM.lnk'

function Invoke-Msi($action, $package, $stage) {
    $log = Join-Path $results.FullName "$stage.log"
    $process = Start-Process msiexec.exe -ArgumentList "$action `"$package`" /qn /norestart /L*v `"$log`"" -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "$stage failed with MSI code $($process.ExitCode)" }
}

if ((Test-Path $installed) -or (Test-Path $oldLink) -or (Test-Path $newLink)) { throw 'Requires a clean profile.' }
Invoke-Msi '/i' $legacy 'install-legacy'
if (!(Test-Path $oldLink) -or ((& $installed --version | Out-String).Trim() -ne 'Smooth Pro 1.2.2')) { throw 'Legacy baseline mismatch.' }

Invoke-Msi '/i' $current 'upgrade'
$payload = (Get-FileHash 'target/release/smooth.exe').Hash
if ((Get-FileHash $installed).Hash -ne $payload) { throw 'Upgrade did not install the candidate executable.' }
if ((Test-Path $oldLink) -or !(Test-Path $newLink)) { throw 'Unexpected Start menu shortcuts after upgrade.' }
$link = (New-Object -ComObject WScript.Shell).CreateShortcut($newLink)
if ($link.TargetPath -ne $installed) { throw 'Start menu shortcut points to the wrong executable.' }

foreach ($view in 'welcome0','clips-text-menu','vietqr-code','vietqr-hidden','lunar-calendar','workspace','pill-presentation-shortcut') {
    foreach ($theme in 'light','dark') {
        $png = Join-Path $results.FullName "$view-$theme.png"
        & $installed --render $view $png vi $theme | Out-Host
        if ($LASTEXITCODE -ne 0 -or !(Test-Path $png)) { throw "Render failed: $view $theme" }
    }
}
Invoke-Msi '/x' $current 'uninstall'
if ((Test-Path $installed) -or (Test-Path $newLink)) { throw 'Uninstall left the program or shortcut behind.' }
