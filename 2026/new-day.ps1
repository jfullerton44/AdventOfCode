# Creates src/bin/dayNN.rs from template.rs, plus empty input files.
# Usage: ./new-day.ps1 3
param(
    [Parameter(Mandatory)]
    [ValidateRange(1, 25)]
    [int]$Day
)

$ErrorActionPreference = 'Stop'
$dd = '{0:D2}' -f $Day
$bin = Join-Path $PSScriptRoot "src/bin/day$dd.rs"

if (Test-Path $bin) {
    throw "src/bin/day$dd.rs already exists"
}

$template = Get-Content (Join-Path $PSScriptRoot 'template.rs') -Raw
$code = $template -replace '(?m)^// Template.*\r?\n\r?\n', '' -replace 'const DAY: u8 = 0;', "const DAY: u8 = $Day;"
Set-Content -Path $bin -Value $code -NoNewline

foreach ($name in "day$dd.txt", "day$dd-example.txt") {
    $path = Join-Path $PSScriptRoot "inputs/$name"
    if (-not (Test-Path $path)) {
        New-Item -ItemType File -Path $path | Out-Null
    }
}

Write-Host "Created src/bin/day$dd.rs, inputs/day$dd.txt and inputs/day$dd-example.txt"
Write-Host "Run it with: cargo run --bin day$dd   (add -- -e for the example input)"
