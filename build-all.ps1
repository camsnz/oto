# Build OTO for all supported platforms (PowerShell)
#
# Prerequisites:
#   - cargo cross: cargo install cross
#
# Usage:
#   .\build-all.ps1              # Build all targets
#   .\build-all.ps1 -Platform linux    # Build Linux targets only
#   .\build-all.ps1 -Platform macos    # Build macOS targets only
#   .\build-all.ps1 -Platform windows  # Build Windows targets only

param(
    [string]$Platform = "all"
)

$ErrorActionPreference = "Stop"

# Get version from Cargo.toml
$Version = (cargo pkgid) -replace '.*#', '' -replace '.*:', ''

Write-Host "Building OTO v$Version for all platforms" -ForegroundColor Blue
Write-Host ""

# Check if cross is installed
try {
    $null = Get-Command cross -ErrorAction Stop
} catch {
    Write-Host "Error: 'cross' is not installed" -ForegroundColor Red
    Write-Host "Install it with: cargo install cross"
    exit 1
}

# Define targets
$LinuxTargets = @(
    "x86_64-unknown-linux-gnu",
    "x86_64-unknown-linux-musl"
)

$WindowsTargets = @(
    "x86_64-pc-windows-msvc"
)

$MacOSTargets = @(
    "aarch64-apple-darwin",
    "x86_64-apple-darwin"
)

# Select targets based on platform
$TargetsToBuild = switch ($Platform.ToLower()) {
    "linux" { $LinuxTargets }
    "windows" { $WindowsTargets }
    "macos" { $MacOSTargets }
    default { $LinuxTargets + $WindowsTargets + $MacOSTargets }
}

# Function to build a target
function Build-Target {
    param([string]$Target)
    
    Write-Host "Building for $Target..." -ForegroundColor Blue
    
    cross build --release --target $Target
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ $Target build successful" -ForegroundColor Green
        Write-Host ""
        return $true
    } else {
        Write-Host "✗ $Target build failed" -ForegroundColor Red
        Write-Host ""
        return $false
    }
}

# Function to create archive
function Create-Archive {
    param([string]$Target)
    
    $OutputDir = "dist"
    New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null
    
    if ($Target -like "*windows*") {
        $Archive = "$OutputDir/oto-$Version-$Target.zip"
        Push-Location "target/$Target/release"
        Compress-Archive -Path "oto.exe" -DestinationPath "../../../$Archive" -Force
        Pop-Location
        Write-Host "Created: $Archive" -ForegroundColor Green
    } else {
        $Archive = "$OutputDir/oto-$Version-$Target.tar.gz"
        Push-Location "target/$Target/release"
        tar -czf "../../../$Archive" oto
        Pop-Location
        Write-Host "Created: $Archive" -ForegroundColor Green
    }
}

# Build all selected targets
$FailedBuilds = @()
foreach ($Target in $TargetsToBuild) {
    if (Build-Target -Target $Target) {
        Create-Archive -Target $Target
    } else {
        $FailedBuilds += $Target
    }
}

# Summary
Write-Host ""
Write-Host "═══════════════════════════════════════" -ForegroundColor Blue
Write-Host "Build Summary" -ForegroundColor Blue
Write-Host "═══════════════════════════════════════" -ForegroundColor Blue

if ($FailedBuilds.Count -eq 0) {
    Write-Host "All builds completed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Archives created in dist/:"
    Get-ChildItem dist/*.tar.gz, dist/*.zip -ErrorAction SilentlyContinue | ForEach-Object {
        $SizeMB = [math]::Round($_.Length / 1MB, 2)
        Write-Host "  $($_.Name) ($SizeMB MB)"
    }
    Write-Host ""
    Write-Host "Creating SHA256 checksums..."
    Push-Location dist
    Get-ChildItem *.tar.gz, *.zip -ErrorAction SilentlyContinue | ForEach-Object {
        $Hash = (Get-FileHash -Path $_.Name -Algorithm SHA256).Hash.ToLower()
        "$Hash  $($_.Name)" | Out-File -FilePath "$($_.Name).sha256" -Encoding utf8
        Write-Host "  $Hash $($_.Name)"
    }
    Pop-Location
} else {
    Write-Host "Some builds failed:" -ForegroundColor Red
    foreach ($Target in $FailedBuilds) {
        Write-Host "  ✗ $Target" -ForegroundColor Red
    }
    exit 1
}

