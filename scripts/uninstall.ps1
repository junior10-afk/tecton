param(
    [switch]$PurgeConfig
)

$ErrorActionPreference = "SilentlyContinue"
$InstallDir = Join-Path $env:LOCALAPPDATA "Tecton"
$ConfigDir = Join-Path $env:APPDATA "tecton"
$StartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Tecton.lnk"

Write-Host "Stopping Tecton..." -ForegroundColor Yellow
$procs = Get-Process -Name "tecton"
if ($procs) {
    foreach ($p in $procs) { $null = $p.CloseMainWindow() }
    Start-Sleep -Milliseconds 600
    Get-Process -Name "tecton" | Stop-Process -Force
}

# Remove autostart registry entry
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "Tecton"

# Remove Start Menu shortcut
if (Test-Path $StartMenu) { Remove-Item -Force $StartMenu }

# Remove install directory
if (Test-Path $InstallDir) { Remove-Item -Recurse -Force $InstallDir }

# Remove from User PATH
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -like "*$InstallDir*") {
    $parts = $userPath.Split(";") | Where-Object { $_ -and ($_ -ne $InstallDir) }
    [Environment]::SetEnvironmentVariable("Path", ($parts -join ";"), "User")
}

if ($PurgeConfig -and (Test-Path $ConfigDir)) {
    Remove-Item -Recurse -Force $ConfigDir
    Write-Host "Configuration removed: $ConfigDir"
}

Write-Host "Tecton has been cleanly uninstalled." -ForegroundColor Green
