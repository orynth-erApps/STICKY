$ErrorActionPreference = 'Stop'

$projectRoot = Split-Path -Parent $PSScriptRoot
$compilerCandidates = @(
    $env:ISCC_PATH,
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno\ISCC.exe'),
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')
)

if (${env:ProgramFiles(x86)}) {
    $compilerCandidates += Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
}

$compiler = $compilerCandidates |
    Where-Object { $_ -and (Test-Path -LiteralPath $_) } |
    Select-Object -First 1

if (-not $compiler) {
    throw 'Inno Setup 6 compiler (ISCC.exe) not found. Install Inno Setup 6 or set ISCC_PATH.'
}

Push-Location $projectRoot
try {
    & cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "Release build failed with exit code $LASTEXITCODE."
    }

    $releaseExe = Join-Path $projectRoot 'target\release\sticky.exe'
    if (-not (Test-Path -LiteralPath $releaseExe)) {
        throw "Release executable not found: $releaseExe"
    }

    Copy-Item -LiteralPath $releaseExe -Destination (Join-Path $projectRoot 'Sticky.exe') -Force

    $outputDir = Join-Path $projectRoot 'dist'
    New-Item -ItemType Directory -Force -Path $outputDir | Out-Null

    & $compiler (Join-Path $PSScriptRoot 'sticky.iss')
    if ($LASTEXITCODE -ne 0) {
        throw "Installer compilation failed with exit code $LASTEXITCODE."
    }
}
finally {
    Pop-Location
}
