# Lists each direct dependency of wgpu-pwsh with the version requirement
# Cargo.toml gives it, the version Cargo.lock holds and the newest stable
# release crates.io reports, and marks a crate BEHIND when that release is
# outside the requirement under Cargo's caret rule. One request a second,
# the rate crates.io sets for its API's clients. Read-only.
#
#   pwsh -NoProfile -File tools/Get-CrateUpdates.ps1
param([string]$Manifest = (Join-Path $PSScriptRoot '..\Cargo.toml'))
$ErrorActionPreference = 'Stop'

function Get-Parts([string]$Version) {
    $core = ($Version -split '[-+]')[0]
    $parts = @($core.Split('.') | ForEach-Object { [int]$_ })
    while ($parts.Count -lt 3) { $parts += 0 }
    $parts
}

# Whether $Version satisfies a caret requirement such as "1.2", "0.8.1" or
# "^0.0.3": the leftmost nonzero part fixed, the rest at or above it.
function Test-Caret([string]$Requirement, [string]$Version) {
    $req = $Requirement.Trim().TrimStart('^').Trim()
    if ($req -match '[<>=~*,]') { return $null }
    $given = @($req.Split('.')).Count
    $r = Get-Parts $req
    $v = Get-Parts $Version
    $fixed = if ($r[0] -ne 0 -or $given -eq 1) { 1 } elseif ($r[1] -ne 0 -or $given -eq 2) { 2 } else { 3 }
    for ($i = 0; $i -lt $fixed; $i++) { if ($v[$i] -ne $r[$i]) { return $false } }
    for ($i = 0; $i -lt 3; $i++) {
        if ($v[$i] -gt $r[$i]) { return $true }
        if ($v[$i] -lt $r[$i]) { return $false }
    }
    $true
}

$metadata = cargo metadata --format-version 1 --manifest-path $Manifest | ConvertFrom-Json
$root = $metadata.packages | Where-Object { $_.name -eq 'wgpu-pwsh' }
$locked = @{}
foreach ($package in $metadata.packages) { $locked[$package.name] = $package.version }
$lock = Get-Content (Join-Path (Split-Path $Manifest) 'Cargo.lock') -Raw
$names = $root.dependencies | Group-Object name
$behind = 0
foreach ($group in $names | Sort-Object Name) {
    $name = $group.Name
    $requirement = ($group.Group | Select-Object -First 1).req
    $held = if ($lock -match "(?m)^name = `"$([regex]::Escape($name))`"\r?\nversion = `"([^`"]+)`"") { $Matches[1] } else { '?' }
    try {
        $answer = Invoke-RestMethod -Headers @{ 'User-Agent' = 'crate-survey/1.0' } -Uri "https://crates.io/api/v1/crates/$name"
        $newest = $answer.crate.max_stable_version
        $inside = Test-Caret $requirement $newest
        $mark = if ($null -eq $inside) { 'CHECK' } elseif ($inside) { 'ok' } else { 'BEHIND' }
        if ($mark -eq 'BEHIND') { $behind++ }
        '{0,-7} {1,-22} requires {2,-14} locked {3,-14} newest {4}' -f $mark, $name, $requirement, $held, $newest
    } catch {
        '{0,-7} {1,-22} requires {2,-14} locked {3,-14} crates.io did not answer: {4}' -f 'ERROR', $name, $requirement, $held, $_.Exception.Message
    }
    Start-Sleep -Seconds 1
}
"$behind behind of $(@($names).Count)"
