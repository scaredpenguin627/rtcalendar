# Builds a Rust crate of this repo for Android (arm64-v8a) and copies the
# resulting .so into app/src/main/jniLibs.
#
#   pwsh -File scripts\build-rust.ps1 -Crate rtcore   # domain core  (librtcore.so)
#   pwsh -File scripts\build-rust.ps1 -Crate rtapp    # egui UI      (librtapp.so)
#
# Why this script exists: the Android NDK clang is the only linker that can
# produce an aarch64-linux-android shared object, and it needs an explicit
# --target/--sysroot because we invoke clang.exe directly (the NDK's .cmd
# wrappers cannot be used as a rustc linker on Windows).
#
# Host toolchain: the msvc host cannot link without VS Build Tools, so the
# GNU-hosted toolchain of the same Rust version is used.
param(
    [ValidateSet('release', 'debug')]
    [string]$Profile = 'release',
    [string]$Crate = 'core',
    [string]$LibName = '',
    [string]$Toolchain = '1.100.1-x86_64-pc-windows-gnu'
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$crateDir = Join-Path $root $Crate
$jniLibs = Join-Path $root 'app\src\main\jniLibs\arm64-v8a'

if (-not (Test-Path (Join-Path $crateDir 'Cargo.toml'))) { throw "no crate at $crateDir" }

# --- host side: mingw gcc links the build scripts -------------------------
$mingw = 'C:\msys64\ucrt64\bin'
if (Test-Path $mingw) {
    if (($env:PATH -split ';') -notcontains $mingw) { $env:PATH = "$mingw;$env:PATH" }
}

$toolchains = & rustup toolchain list
if (-not ($toolchains | Where-Object { $_ -like "$Toolchain*" })) {
    & rustup toolchain install $Toolchain --profile minimal | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "could not install $Toolchain" }
}
$targets = & rustup target list --installed --toolchain $Toolchain
if (-not ($targets -contains 'aarch64-linux-android')) {
    & rustup target add aarch64-linux-android --toolchain $Toolchain
    if ($LASTEXITCODE -ne 0) { throw "could not add aarch64-linux-android to $Toolchain" }
}

# --- NDK ------------------------------------------------------------------
$ndkCandidates = @()
if ($env:ANDROID_NDK_HOME) { $ndkCandidates += $env:ANDROID_NDK_HOME }
if ($env:ANDROID_NDK_ROOT) { $ndkCandidates += $env:ANDROID_NDK_ROOT }
$sdk = $env:ANDROID_HOME
if (-not $sdk) { $sdk = $env:ANDROID_SDK_ROOT }
if (-not $sdk) { $sdk = Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
$ndkRoot = Join-Path $sdk 'ndk'
if (Test-Path $ndkRoot) {
    Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | ForEach-Object { $ndkCandidates += $_.FullName }
}

$ndk = $ndkCandidates | Where-Object { $_ -and (Test-Path (Join-Path $_ 'toolchains\llvm\prebuilt\windows-x86_64\bin\clang.exe')) } | Select-Object -First 1
if (-not $ndk) { throw "No NDK found. Install one with: sdkmanager `"ndk;29.0.14206865`"" }

$prebuilt = Join-Path $ndk 'toolchains\llvm\prebuilt\windows-x86_64'
$clang = Join-Path $prebuilt 'bin\clang.exe'
$sysroot = Join-Path $prebuilt 'sysroot'
if (-not (Test-Path $clang)) { throw "clang.exe not found under $prebuilt" }

$env:ANDROID_NDK_HOME = $ndk
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = $clang
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS = "-Clink-arg=--target=aarch64-linux-android26 -Clink-arg=--sysroot=$sysroot"

Write-Host "crate      : $Crate"
Write-Host "toolchain  : $Toolchain"
Write-Host "NDK        : $ndk"
Write-Host "profile    : $Profile"

$targetDir = Join-Path $crateDir 'target'
$cargoArgs = @('build', '--manifest-path', (Join-Path $crateDir 'Cargo.toml'), '--target', 'aarch64-linux-android', '--target-dir', $targetDir)
if ($Profile -eq 'release') { $cargoArgs += '--release' }

& cargo "+$Toolchain" @cargoArgs
if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }

$lib = if ($LibName) { $LibName } else { $Crate }
$so = Join-Path $targetDir "aarch64-linux-android\$Profile\lib$lib.so"
if (-not (Test-Path $so)) { throw "lib$lib.so was not produced at $so" }

New-Item -ItemType Directory -Force -Path $jniLibs | Out-Null
Copy-Item $so (Join-Path $jniLibs "lib$lib.so") -Force
$size = [math]::Round((Get-Item $so).Length / 1KB, 1)
Write-Host "copied     : $so ($size KiB) -> $jniLibs"
