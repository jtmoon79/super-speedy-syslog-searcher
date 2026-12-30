#!/usr/bin/env pwsh
#
# Build all important profiles, up to three at a time in parallel.
# Usage: pwsh .\tools\build-all-profiles.ps1 [-DirOut PATH]
# Wait for every build in a batch; stop on any build or version-check failure.
#
# When -DirOut is passed then, after all builds succeed, package the various release builds
# using `package-binary.ps1`.

param(
    [string] $DirOut
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3.0

function Invoke-BuildBatch {
    param(
        [Parameter(Mandatory = $true)]
        [string[]] $Profiles,
        [switch] $Check
    )

    $builds = [System.Collections.Generic.List[object]]::new()
    try {
        foreach ($profile_ in $Profiles) {
            $buildCommand = if ($profile_ -in @('x86_64-msvc-v2', 'x86_64-msvc-v3', 'x86_64-msvc-v4')) {
                "build-$profile_"
            } else {
                'build'
            }
            $cargoArgs = @($buildCommand, '--locked', '--profile', $profile_)
            if ($profile_ -in @('jemalloc', 'rpmalloc', 'mimalloc', 'tcmalloc', 'alloc_tracker')) {
                $cargoArgs += @('--features', $profile_)
            }

            $rustFlags = $env:RUSTFLAGS
            try {
                if ($profile_ -in @('flamegraph', 'valgrind')) {
                    $env:RUSTFLAGS = '-g'
                }
                Write-Host "cargo $($cargoArgs -join ' ')"
                $process = Start-Process -FilePath $CargoPath -ArgumentList $cargoArgs `
                    -WorkingDirectory $ProjectRoot -NoNewWindow -PassThru
                $builds.Add([pscustomobject]@{
                    Process = $process
                    Command = "cargo $($cargoArgs -join ' ')"
                })
            }
            finally {
                $env:RUSTFLAGS = $rustFlags
            }
        }

        if ($Check) {
            Write-Host 'cargo check --locked'
            $process = Start-Process -FilePath $CargoPath -ArgumentList @('check', '--locked') `
                -WorkingDirectory $ProjectRoot -NoNewWindow -PassThru
            $builds.Add([pscustomobject]@{
                Process = $process
                Command = 'cargo check --locked'
            })
        }

        $failures = @(
            foreach ($build in $builds) {
                $build.Process.WaitForExit()
                if ($build.Process.ExitCode -ne 0) {
                    "$($build.Command) exited with code $($build.Process.ExitCode)"
                }
            }
        )
        if ($failures.Count -gt 0) {
            throw ($failures -join '; ')
        }
    }
    finally {
        # Also drain started builds if launching a later process fails.
        foreach ($build in $builds) {
            try {
                $build.Process.WaitForExit()
            }
            finally {
                $build.Process.Dispose()
            }
        }
    }

    foreach ($profile_ in $Profiles) {
        $binary = Get-BinaryPath $profile_
        Write-Host "PS> $binary --version" -ForegroundColor Green
        & $binary --version
        if ($LASTEXITCODE -ne 0) {
            throw "$binary --version exited with code $LASTEXITCODE"
        }
    }
}

function Get-BinaryPath {
    param(
        [Parameter(Mandatory = $true)]
        [string] $Profile_
    )

    $outputProfile = if ($Profile_ -eq 'dev') { 'debug' } else { $Profile_ }
    $targetDirectory = Join-Path $ProjectRoot 'target'
    if ($Profile_ -in @('x86_64-msvc-v2', 'x86_64-msvc-v3', 'x86_64-msvc-v4')) {
        $targetDirectory = Join-Path $targetDirectory 'x86_64-pc-windows-msvc'
    }
    Join-Path (Join-Path $targetDirectory $outputProfile) $BinaryName
}

function Archive {
    param(
        [Parameter(Mandatory = $true)]
        [string] $BinaryPath,
        [Parameter(Mandatory = $true)]
        [string] $Target
    )

    if (-not $DirOut) {
        return
    }
    $packageScript = Join-Path $PSScriptRoot 'package-binary.ps1'
    Write-Host "PS> $packageScript -BinaryPath $BinaryPath -Target $Target -Version $Version -DirOut $DirOut" -ForegroundColor Green
    & $packageScript -BinaryPath $BinaryPath -Target $Target -Version $Version -DirOut $DirOut
}

$ProjectRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$CargoPath = (Get-Command cargo -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
$BinaryName = if ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) { 's4.exe' } else { 's4' }
$buildPrint = ${env:S4_BUILD_PRINT}
$buildRegexPrint = ${env:S4_BUILD_REGEX_PRINT}
$IsWindowsHost = [Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT

$Version = $null
$HostTarget = $null
if ($DirOut) {
    # resolve relative to the caller's working directory
    $DirOut = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($DirOut)

    $metadataJson = & $CargoPath metadata --no-deps --format-version 1 --locked `
        --manifest-path (Join-Path $ProjectRoot 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata exited with code $LASTEXITCODE"
    }
    $package = (($metadataJson -join "`n") | ConvertFrom-Json).packages |
        Where-Object { $_.targets | Where-Object { $_.name -eq 's4' -and 'bin' -in $_.kind } } |
        Select-Object -First 1
    if (-not $package) {
        throw 'cargo metadata has no package with binary s4'
    }
    $Version = $package.version

    $cargoVersion = & $CargoPath -vV
    if ($LASTEXITCODE -ne 0) {
        throw "cargo -vV exited with code $LASTEXITCODE"
    }
    $hostLine = $cargoVersion | Where-Object { $_ -match '^host:\s*(\S+)' } | Select-Object -First 1
    if (-not $hostLine) {
        throw 'cargo -vV did not report a host target'
    }
    $HostTarget = ($hostLine -replace '^host:\s*', '').Trim()
}

Push-Location -LiteralPath $ProjectRoot
try {
    ${env:S4_BUILD_PRINT} = '1'
    ${env:S4_BUILD_REGEX_PRINT} = '1'

    Invoke-BuildBatch -Profiles @('dev', 'release')
    Invoke-BuildBatch -Profiles @('rpmalloc', 'mimalloc')
    Invoke-BuildBatch -Profiles @('alloc_tracker', 'flamegraph')
    Invoke-BuildBatch -Profiles @('valgrind') -Check
    if ($IsWindowsHost) {
        Invoke-BuildBatch -Profiles @('x86_64-msvc-v2', 'x86_64-msvc-v3', 'x86_64-msvc-v4')
    } else {
        Write-Warning 'Skipping MSVC-specific builds on non-Windows platform.'
    }
    Invoke-BuildBatch -Profiles @('release_Opt0')
    Invoke-BuildBatch -Profiles @('release_O0_cgu1', 'release_O0_cgu512_pa')
    Invoke-BuildBatch -Profiles @('release_O1_cgu1', 'release_O1_cgu256_pa', 'release_O1_cgu512_pa')
    Invoke-BuildBatch -Profiles @('release_O2_cgu1', 'release_O2_cgu256_pa', 'release_O2_cgu512_pa')
    Invoke-BuildBatch -Profiles @('release_O3_cgu1_pa', 'release_O3_cgu256_pa', 'release_O3_cgu512_pa')

    foreach ($profile_ in @('release', 'rpmalloc', 'mimalloc')) {
        Archive -BinaryPath (Get-BinaryPath $profile_) -Target "$HostTarget-$profile_"
    }
    if ($IsWindowsHost) {
        foreach ($profile_ in @('x86_64-msvc-v2', 'x86_64-msvc-v3', 'x86_64-msvc-v4')) {
            Archive -BinaryPath (Get-BinaryPath $profile_) -Target $profile_
        }
    }
}
finally {
    ${env:S4_BUILD_PRINT} = $buildPrint
    ${env:S4_BUILD_REGEX_PRINT} = $buildRegexPrint
    Pop-Location
}
