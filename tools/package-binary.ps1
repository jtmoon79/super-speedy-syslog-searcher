#!/usr/bin/env pwsh
#
# Package an s4 binary for release. PowerShell counterpart of `package-binary.sh`.
#
# Usage:
#   pwsh ./tools/package-binary.ps1 -BinaryPath BINARY_PATH -Target TARGET -Version VERSION -DirOut DIROUT
#
# Creates in DIROUT:
#   s4_TARGET_vVERSION[.exe]
#   s4_TARGET_vVERSION[.exe].sha256
#   release/s4_TARGET_vVERSION.zip
#   release/s4_TARGET_vVERSION.zip.sha256
# The zip file holds `s4[.exe]` and `s4[.exe].sha256` at the root.

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string] $BinaryPath,
    [Parameter(Mandatory = $true)]
    [string] $Target,
    [Parameter(Mandatory = $true)]
    [string] $Version,
    [Parameter(Mandatory = $true)]
    [string] $DirOut
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3.0

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

$BIN = 's4'

foreach ($label in @(@('Target', $Target), @('Version', $Version))) {
    if ($label[1] -notmatch '^[A-Za-z0-9][A-Za-z0-9._+-]*$') {
        throw "invalid $($label[0]) '$($label[1])'"
    }
}

$sourcePath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($BinaryPath)
if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
    throw "file not found '$BinaryPath'"
}

$ext = if ($sourcePath -match '\.exe$') { '.exe' } else { '' }

$dirOutFull = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($DirOut)
$releaseDir = Join-Path $dirOutFull 'release'
$null = New-Item -ItemType Directory -Force -Path $releaseDir

$destName = "${BIN}_${Target}_v${Version}${ext}"
$destPath = Join-Path $dirOutFull $destName
$zipName = "${BIN}_${Target}_v${Version}.zip"
$zipPath = Join-Path $releaseDir $zipName
$bin = "${BIN}${ext}"

function Set-ReadOnly {
    param([string] $Path)
    $item = Get-Item -LiteralPath $Path
    $item.Attributes = $item.Attributes -bor [System.IO.FileAttributes]::ReadOnly
}

# Write a sidecar `FILE.sha256` in `sha256sum` format.
function New-Sha256Sum {
    param([string] $Path)
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    $name = Split-Path -Leaf $Path
    $shaPath = "$Path.sha256"
    [System.IO.File]::WriteAllText($shaPath, "$hash  $name`n", [System.Text.UTF8Encoding]::new($false))
    Set-ReadOnly $shaPath
    Write-Host "created '$shaPath'"
}

foreach ($outputPath in @($destPath, "$destPath.sha256", "$zipPath.sha256", $zipPath)) {
    if (Test-Path -LiteralPath $outputPath) {
        Remove-Item -LiteralPath $outputPath -Force
        Write-Host "removed '$outputPath'"
    }
}

$staging = Join-Path ([System.IO.Path]::GetTempPath()) ("s4-package-" + [System.Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $staging
try {
    Copy-Item -LiteralPath $sourcePath -Destination $destPath
    Set-ReadOnly $destPath
    Write-Host "copied '$sourcePath' to '$destPath'"
    New-Sha256Sum $destPath

    # The zip file layout must match section `package.metadata.binstall` from `Cargo.toml`.
    $stagedBin = Join-Path $staging $bin
    Copy-Item -LiteralPath $sourcePath -Destination $stagedBin
    New-Sha256Sum $stagedBin

    $zip = [System.IO.Compression.ZipFile]::Open($zipPath, [System.IO.Compression.ZipArchiveMode]::Create)
    try {
        # Unix modes in the high 16 bits: regular file 0755 for the binary, 0444 for the checksum.
        $entries = @(
            @($stagedBin, $bin, 0x81ED),
            @("$stagedBin.sha256", "$bin.sha256", 0x8124)
        )
        foreach ($entry in $entries) {
            $zipEntry = [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $zip, $entry[0], $entry[1], [System.IO.Compression.CompressionLevel]::Optimal)
            $zipEntry.ExternalAttributes = $entry[2] -shl 16
        }
    }
    finally {
        $zip.Dispose()
    }
    Set-ReadOnly $zipPath
    Write-Host "created '$zipPath'"
    New-Sha256Sum $zipPath
}
catch {
    foreach ($outputPath in @($destPath, "$destPath.sha256", "$zipPath.sha256", $zipPath)) {
        Remove-Item -LiteralPath $outputPath -Force -ErrorAction SilentlyContinue
    }
    throw
}
finally {
    Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue
}
