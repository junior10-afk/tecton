<#
.SYNOPSIS
    Tecton installer for Windows (with automatic backup and -DryRun mode).
.EXAMPLE
    .\scripts\install.ps1 -DryRun
    .\scripts\install.ps1 -Autostart
#>
param(
    [switch]$DryRun,
    [switch]$Autostart,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$InstallDir = Join-Path $env:LOCALAPPDATA "Tecton"
$ConfigDir = Join-Path $env:APPDATA "tecton"
$BackupFile = Join-Path $ConfigDir "backup-install.json"
$ReleaseExe = Join-Path $RepoRoot "src-tauri\target\release\tecton.exe"

Write-Host ""
Write-Host "  TECTON — WINDOWS INSTALLER" -ForegroundColor DarkYellow
Write-Host "  A native architectural desktop shell for Windows." -ForegroundColor DarkGray
Write-Host ""

if ($DryRun) {
    Write-Host "[DRY-RUN] No changes will be applied." -ForegroundColor Cyan
}

# 1. Backup existing Windows wallpaper state
$currentWp = (Get-ItemProperty "HKCU:\Control Panel\Desktop" -Name Wallpaper -ErrorAction SilentlyContinue).Wallpaper
$backup = [ordered]@{
    timestamp = (Get-Date).ToString("o")
    wallpaper = $currentWp
    installDir = $InstallDir
}
Write-Host "[1/5] Backing up Windows state -> $BackupFile"
if (-not $DryRun) {
    New-Item -ItemType Directory -Force -Path $ConfigDir | Out-Null
    $backup | ConvertTo-Json -Depth 4 | Set-Content -Path $BackupFile -Encoding UTF8
}

# 2. Build release binary if needed
if (-not $SkipBuild -and -not (Test-Path $ReleaseExe)) {
    Write-Host "[2/5] Building Tecton (release)..."
    if (-not $DryRun) {
        Push-Location $RepoRoot
        try {
            bun run tauri build --no-bundle
        } finally {
            Pop-Location
        }
    }
} else {
    Write-Host "[2/5] Release binary already present: $ReleaseExe"
}

# 3. Copy binary + CLI to %LOCALAPPDATA%\Tecton
Write-Host "[3/5] Installing to $InstallDir"
if (-not $DryRun) {
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    if (Test-Path $ReleaseExe) {
        Copy-Item -Force $ReleaseExe (Join-Path $InstallDir "tecton.exe")
    }
    Copy-Item -Force (Join-Path $RepoRoot "cli\tecton.ps1") (Join-Path $InstallDir "tecton.ps1")
    Copy-Item -Force (Join-Path $RepoRoot "cli\tecton.cmd") (Join-Path $InstallDir "tecton.cmd")
}

# 4. Add InstallDir to User PATH
Write-Host "[4/5] Adding '$InstallDir' to User PATH ('tecton' command)"
if (-not $DryRun) {
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($userPath -notlike "*$InstallDir*") {
        $nextPath = if ([string]::IsNullOrWhiteSpace($userPath)) { $InstallDir } else { "$userPath;$InstallDir" }
        [Environment]::SetEnvironmentVariable("Path", $nextPath, "User")
    }
}

# 5. Start Menu shortcut + optional Autostart
$step5 = if ($Autostart) { "[5/5] Creating Start Menu shortcut + Autostart entry" } else { "[5/5] Creating Start Menu shortcut" }
Write-Host $step5
if (-not $DryRun) {
    $startMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Tecton.lnk"
    $wsh = New-Object -ComObject WScript.Shell
    $sc = $wsh.CreateShortcut($startMenu)
    $sc.TargetPath = Join-Path $InstallDir "tecton.exe"
    $sc.WorkingDirectory = $InstallDir
    $sc.Description = "Tecton Desktop Shell"
    $sc.Save()

    if ($Autostart) {
        Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "Tecton" -Value "`"$(Join-Path $InstallDir 'tecton.exe')`""
    }
}

Write-Host ""
Write-Host "Installation complete! Run 'tecton start' in a new terminal." -ForegroundColor Green
