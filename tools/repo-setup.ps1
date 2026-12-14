#!/usr/bin/env pwsh
#
#Requires -Version 5.1
#
# miscellaneous tasks for setting up this repository

Set-StrictMode -Version 3.0
$ErrorActionPreference = 'Stop'

$projectRoot = (Resolve-Path -LiteralPath (Join-Path -Path $PSScriptRoot -ChildPath '..')).Path
$file = Join-Path -Path $projectRoot `
    -ChildPath 'logs/programs/AppleUnifiedLogs/log-collect.logarchive/dsc/C208F2EB29B03D9EBA5645FD90E37B16'
$fileXz = "$file.xz"

if (-not (Test-Path -LiteralPath $file)) {
    if (-not (Test-Path -LiteralPath $fileXz -PathType Leaf)) {
        throw "Compressed setup file does not exist: $fileXz"
    }

    $xzCommand = Get-Command -Name 'xz' -CommandType Application -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($null -eq $xzCommand) {
        throw 'xz was not found on PATH. Install XZ Utils before running this script.'
    }

    Write-Host "+ $($xzCommand.Source) -kd -- $fileXz"
    & $xzCommand.Source '-kd' '--' $fileXz
    if ($LASTEXITCODE -ne 0) {
        throw "xz exited with code $LASTEXITCODE while decompressing $fileXz"
    }
}

& "$projectRoot/tools/log-files-time-update.ps1"
