# Validates data/holidays.json and copies it into the app's assets.
# The app reads exactly the "entries" array; everything else is documentation.
param(
    [string]$Source = 'data/holidays.json',
    [string]$Destination = 'app/src/main/assets/holidays.json'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$sourcePath = Join-Path $root $Source
$destinationPath = Join-Path $root $Destination

if (-not (Test-Path $sourcePath)) { throw "missing $sourcePath" }

$python = 'C:\msys64\ucrt64\bin\python.exe'
if (Test-Path $python) {
    & $python -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); e=d['entries']; print('entries:',len(e)); print('years:',sorted({x['date'][:4] for x in e}))" $sourcePath
    if ($LASTEXITCODE -ne 0) { throw "invalid JSON in $sourcePath" }
} else {
    Get-Content $sourcePath -Raw | ConvertFrom-Json | Out-Null
}

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $destinationPath) | Out-Null
Copy-Item $sourcePath $destinationPath -Force
Write-Host "synced: $sourcePath -> $destinationPath"
