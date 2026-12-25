#!/usr/bin/env pwsh
#
# Setup environment for running compare.ps1

Set-PSDebug -Trace 1

Set-StrictMode -Version Latest
$oldErrorActionPreference = $ErrorActionPreference
$startLocation = Get-Location
$ErrorActionPreference = 'Stop'

try {
    # work from path .\tools\compare-log-mergers\
    $projectRoot = (Resolve-Path -LiteralPath (Join-Path $PSCommandPath '..')).ProviderPath
    Set-Location $projectRoot
    Write-Host "Setting up environment in project root: $projectRoot"

    # setup venv
    remove-item -recurse .venv -force
    python.exe -m venv .venv --prompt ".venv" --copies --clear
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to create virtual environment."
    }
    & '.\.venv\Scripts\Activate.ps1'
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to activate virtual environment."
    }
    python.exe -m pip install --upgrade pip
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to upgrade pip."
    }

    # install programs
    python.exe -m pip install -r './requirements.txt'
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to install requirements."
    }

    # install python-evtx launcher module.
    # includes a workaround for missing module.
    # python-evtx 0.8.1 wheel omits the module used by its console launcher.
    # see Issue <https://github.com/williballenthin/python-evtx/issues/94>
    $evtxVersion = python.exe -c "from importlib.metadata import version; print(version('python-evtx'))"
    if ($LASTEXITCODE -ne 0 -or $evtxVersion -ne '0.8.1') {
        throw "Expected python-evtx 0.8.1; found '$evtxVersion'."
    }
    $sitePackages = python.exe -c "import sysconfig; print(sysconfig.get_path('purelib'))"
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $sitePackages -PathType Container)) {
        throw "Failed to locate the virtual environment's site-packages."
    }
    $evtxScripts = Join-Path $sitePackages 'scripts'
    if (Test-Path -LiteralPath $evtxScripts) {
        throw "Cannot install the python-evtx launcher module: '$evtxScripts' already exists."
    }
    New-Item -ItemType Directory -Path $evtxScripts | Out-Null
    Invoke-WebRequest `
        -Uri "https://raw.githubusercontent.com/williballenthin/python-evtx/v0.8.1/scripts/evtx_dump.py" `
        -OutFile (Join-Path $evtxScripts 'evtx_dump.py')
    & '.\.venv\Scripts\evtx_dump.exe' --help
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to run evtx_dump.exe --help."
    }

    # install programs that are not published to pypi.org

    # EvtxECmd requires the .NET 10 runtime and its accompanying files.
    Invoke-WebRequest `
        -Uri "https://download.ericzimmermanstools.com/net/EvtxECmd.zip" `
        -OutFile ".venv\EvtxECmd.zip"
    Expand-Archive -LiteralPath ".venv\EvtxECmd.zip" -DestinationPath ".venv"
    Get-ChildItem -LiteralPath ".venv\EvtxeCmd" -Force | ForEach-Object {
        Move-Item -LiteralPath $_.FullName -Destination ".venv\Scripts"
    }
    Remove-Item -LiteralPath ".venv\EvtxeCmd", ".venv\EvtxECmd.zip"
    & '.\.venv\Scripts\EvtxECmd.exe' --version
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to run EvtxECmd.exe --version. Ensure the .NET 10 runtime is installed."
    }

    # OneDrive parser
    Invoke-WebRequest `
        -Uri "https://raw.githubusercontent.com/ydkhatri/OneDrive/refs/heads/main/odl.py" `
        -OutFile ".venv\Scripts\odl.py"
    python.exe '.\.venv\Scripts\odl.py' --help
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to run odl.py --help."
    }
    python.exe -c "import sys; sys.path.insert(0, sys.argv[1]); import odl" (Join-Path $projectRoot '.venv\Scripts')
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to import odl.py."
    }

    # OneDriveExplorer
    Invoke-WebRequest `
        -Uri "https://github.com/Beercow/OneDriveExplorer/releases/download/v2026.12.08/ODE.zip" `
        -OutFile ".venv\Scripts\ODE.zip"
    Expand-Archive -Path ".venv\Scripts\ODE.zip" -DestinationPath ".venv\Scripts" -Force
    & '.\.venv\Scripts\OneDriveExplorer.exe' --help
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to run OneDriveExplorer.exe --help."
    }
    $cstructRevision = 'b37968f6e6823323f6c5e246477eab147bf8687f'
    $cstructArchive = ".venv\ODEFiles.zip"
    $cstructExtracted = ".venv\ODEFiles-$cstructRevision"
    Invoke-WebRequest `
        -Uri "https://github.com/Beercow/ODEFiles/archive/$cstructRevision.zip" `
        -OutFile $cstructArchive
    Expand-Archive -LiteralPath $cstructArchive -DestinationPath ".venv"
    $cstructSource = Join-Path $cstructExtracted 'cstructs'
    if (-not (Test-Path -LiteralPath $cstructSource -PathType Container) -or
        @(Get-ChildItem -LiteralPath $cstructSource -Filter '*.cstruct' -File).Count -eq 0) {
        throw "The ODEFiles archive contains no CStruct definitions."
    }
    Move-Item -LiteralPath $cstructSource -Destination ".venv\Scripts\cstructs"
    Remove-Item -LiteralPath $cstructExtracted -Recurse
    Remove-Item -LiteralPath $cstructArchive

} catch {
    Set-PSDebug -Trace 0
    Write-Error "setup.ps1 failed with an exception: $_" -ErrorAction Continue
    exit 1
} finally {
    Set-PSDebug -Trace 0
    Set-StrictMode -Off
    if ($null -ne $startLocation) {
        Set-Location $startLocation
    }
    if ($null -ne $oldErrorActionPreference) {
        $ErrorActionPreference = $oldErrorActionPreference
    }
}
