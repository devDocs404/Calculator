# Dot-source to get the exact asset names of a release. Every publishing and
# verification script uses this one list. Releases before 0.5.0 were
# Windows-only and keep their original five assets; ARM64 Windows and Linux
# builds start with 0.7.0.
function Get-CalculatorReleaseAssets([string]$Version) {
    $windows = @('calculator-windows-x86_64.exe', "calculator-v$Version-windows-x86_64.zip")
    if ([version]$Version -ge [version]'0.7.0') {
        $windows += @('calculator-windows-aarch64.exe', "calculator-v$Version-windows-aarch64.zip")
    }
    if ([version]$Version -ge [version]'0.9.0') {
        $windows += @("calculator-v$Version-windows-x86_64-setup.exe", "calculator-v$Version-windows-aarch64-setup.exe")
    }
    $windows += @('install.ps1', 'uninstall.ps1')
    if ([version]$Version -lt [version]'0.5.0') { return $windows + @('SHA256SUMS') }
    $platforms = @('linux-x86_64', 'macos-aarch64', 'macos-x86_64')
    if ([version]$Version -ge [version]'0.7.0') { $platforms = @('linux-x86_64', 'linux-aarch64', 'macos-aarch64', 'macos-x86_64') }
    $unix = @()
    foreach ($platform in $platforms) {
        $unix += @("calculator-$platform", "calculator-v$Version-$platform.tar.gz")
    }
    return $windows + $unix + @('install.sh', 'uninstall.sh', 'SHA256SUMS')
}
