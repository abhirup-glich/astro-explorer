# Build Astro Explorer for Windows (run on Windows with Rust installed)
# Produces: dist\AstroExplorer-5.0.0-windows-x64.zip
# And if NSIS (makensis) is installed: dist\AstroExplorer-5.0.0-Setup.exe

$ErrorActionPreference = "Stop"
$Root = Resolve-Path "$PSScriptRoot\..\.."
$Dist = Join-Path $Root "dist"
$Stage = Join-Path $Root "target\pkg_win"
$Version = "5.0.0"

Push-Location $Root
try {
    cargo build --release --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

    New-Item -ItemType Directory -Force -Path $Dist | Out-Null
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $Stage
    New-Item -ItemType Directory -Force -Path $Stage | Out-Null

    Copy-Item "$Root\target\x86_64-pc-windows-msvc\release\horoexplorer-rs.exe" "$Stage\astro-explorer.exe"
    Copy-Item "$Root\assets\astro-explorer.ico" "$Stage\astro-explorer.ico"

    $ZipPath = Join-Path $Dist "AstroExplorer-$Version-windows-x64.zip"
    Remove-Item -Force -ErrorAction SilentlyContinue $ZipPath
    Compress-Archive -Path "$Stage\*" -DestinationPath $ZipPath
    Write-Host "Built portable zip: $ZipPath"

    $MakensisPath = $null
    $Makensis = Get-Command makensis -ErrorAction SilentlyContinue
    if ($Makensis) {
        $MakensisPath = $Makensis.Source
    } else {
        foreach ($candidate in @(
            "C:\Program Files (x86)\NSIS\makensis.exe",
            "C:\Program Files\NSIS\makensis.exe",
            "$env:ProgramData\chocolatey\bin\makensis.exe"
        )) {
            if (Test-Path $candidate) {
                $MakensisPath = $candidate
                break
            }
        }
    }
    if ($MakensisPath) {
        $Nsi = Join-Path $PSScriptRoot "astro-explorer.nsi"
        $NsiTemp = Join-Path $Stage "setup.nsi"
        (Get-Content $Nsi -Raw).Replace("x86_64-pc-windows-gnu", "x86_64-pc-windows-msvc") | Set-Content $NsiTemp
        Write-Host "Running NSIS: $MakensisPath $NsiTemp"
        & $MakensisPath $NsiTemp
        if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE" }
        Write-Host "Built NSIS installer in $Dist"
    } else {
        Write-Error "makensis.exe not found; install NSIS (choco install nsis -y)"
        exit 1
    }
} finally {
    Pop-Location
}
