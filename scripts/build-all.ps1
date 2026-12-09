# One-shot build: Rust core -> jniLibs -> APK. Optionally installs on the
# attached device.
param(
    [ValidateSet('debug', 'release')]
    [string]$Variant = 'debug',
    [switch]$Install,
    [string]$Serial = ''
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

$env:JAVA_HOME = if ($env:JAVA_HOME) { $env:JAVA_HOME } else { 'C:\Program Files\Java\jdk-27' }

Write-Host '==> Rust core'
& (Join-Path $PSScriptRoot 'build-rust.ps1') -Profile release
if ($LASTEXITCODE -ne 0) { throw 'rust build failed' }

Write-Host "==> Gradle :app:assemble$($Variant.Substring(0,1).ToUpper() + $Variant.Substring(1))"
Push-Location $root
try {
    $task = if ($Variant -eq 'debug') { ':app:assembleDebug' } else { ':app:assembleRelease' }
    & gradle $task --console=plain
    if ($LASTEXITCODE -ne 0) { throw "gradle $task failed" }
} finally {
    Pop-Location
}

$apk = Join-Path $root "app/build/outputs/apk/$Variant/app-$Variant.apk"
if (-not (Test-Path $apk)) { throw "APK not found: $apk" }
Write-Host "APK: $apk"

if ($Install) {
    $adb = Join-Path $env:LOCALAPPDATA 'Android\Sdk\platform-tools\adb.exe'
    $adbArgs = @()
    if ($Serial) { $adbArgs += @('-s', $Serial) }
    & $adb @adbArgs install -r $apk
    if ($LASTEXITCODE -ne 0) { throw 'adb install failed' }
    $package = if ($Variant -eq 'debug') { 'com.macaron.calendar.dev' } else { 'com.macaron.calendar' }
    & $adb @adbArgs shell monkey -p $package -c android.intent.category.LAUNCHER 1 | Out-Null
    Write-Host "launched $package"
}
