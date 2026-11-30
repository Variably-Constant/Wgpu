# Runs the Wgpu Pester suites in this host with WARP, Direct3D 12's software
# adapter, made the default device first, as on a machine whose only adapter
# is WARP, with the Pester -PesterPath names: the one cargo pwrs toolchain
# fetched, which every other Pester run of the gate imports. A test that
# opens a default device of its own moves the tests after it to the adapter
# wgpu prefers; the last line names the default device the run ended on.
# The exit code is the number of tests that failed.
#
#   pwsh -NoProfile -File tools/Invoke-WarpPester.ps1 -PesterPath <Pester.psd1>
param(
    [string]$ModuleDir = (Join-Path $PSScriptRoot '..\target\pwrs\Wgpu'),
    [string]$TestsPath = (Join-Path $PSScriptRoot '..\tests'),
    [Parameter(Mandatory)] [string]$PesterPath
)
$ErrorActionPreference = 'Stop'
$ModuleDir = (Resolve-Path $ModuleDir).Path
$env:PWRS_MODULE = $ModuleDir
Import-Module (Join-Path $ModuleDir 'Wgpu.psd1')
$null = Open-WgpuDevice -Fallback -Backend Dx12 -Default -Label warp
"default device at the start: $((Get-WgpuDevice).Label)"
Import-Module $PesterPath
$result = Invoke-Pester -Path (Resolve-Path $TestsPath).Path -PassThru
"warp pester host=$($PSVersionTable.PSVersion) pester=$((Get-Module Pester).Version) passed=$($result.PassedCount) failed=$($result.FailedCount) skipped=$($result.SkippedCount)"
"default device at the end: $((Get-WgpuDevice).Label)"
exit $result.FailedCount
