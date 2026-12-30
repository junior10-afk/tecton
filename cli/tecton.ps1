param(
    [Parameter(Position = 0)]
    [string]$Command = "help",
    [Parameter(Position = 1)]
    [string]$Arg1 = ""
)

$ErrorActionPreference = "Stop"
$ConfigDir = Join-Path $env:APPDATA "tecton"
$ConfigPath = Join-Path $ConfigDir "config.json"
$InstallExe = Join-Path $env:LOCALAPPDATA "Tecton\tecton.exe"
$DevExe = Join-Path $PSScriptRoot "..\src-tauri\target\release\tecton.exe"

function Resolve-Exe {
    if (Test-Path $InstallExe) { return $InstallExe }
    if (Test-Path $DevExe) { return (Resolve-Path $DevExe).Path }
    return $null
}

function Load-Config {
    if (-not (Test-Path $ConfigPath)) {
        Write-Host "Configuration file not found ($ConfigPath). Start Tecton first." -ForegroundColor Yellow
        return $null
    }
    return Get-Content $ConfigPath -Raw | ConvertFrom-Json
}

function Save-Config($cfg) {
    $cfg | ConvertTo-Json -Depth 10 | Set-Content -Path $ConfigPath -Encoding UTF8
}

switch ($Command.ToLower()) {
    "start" {
        $existing = Get-Process -Name "tecton" -ErrorAction SilentlyContinue
        if ($existing) {
            Write-Host "Tecton is already running (PID: $($existing.Id -join ', '))." -ForegroundColor Cyan
            break
        }
        $exe = Resolve-Exe
        if (-not $exe) {
            Write-Host "tecton.exe not found. Build it with 'bun run tauri build' or run scripts/install.ps1." -ForegroundColor Red
            break
        }
        Start-Process -FilePath $exe
        Write-Host "Tecton started." -ForegroundColor Green
    }
    "stop" {
        $procs = Get-Process -Name "tecton" -ErrorAction SilentlyContinue
        if ($procs) {
            foreach ($p in $procs) {
                $null = $p.CloseMainWindow()
            }
            Start-Sleep -Milliseconds 600
            $remaining = Get-Process -Name "tecton" -ErrorAction SilentlyContinue
            if ($remaining) {
                $remaining | Stop-Process -Force
            }
            Write-Host "Tecton stopped." -ForegroundColor Yellow
        } else {
            Write-Host "Tecton is not currently running."
        }
    }
    "status" {
        $running = [bool](Get-Process -Name "tecton" -ErrorAction SilentlyContinue)
        Write-Host "=== TECTON STATUS ===" -ForegroundColor Cyan
        Write-Host ("Active        : " + ($(if ($running) { "YES" } else { "NO" })))
        Write-Host ("Config        : " + $ConfigPath)
        if (Test-Path $ConfigPath) {
            $cfg = Load-Config
            if ($cfg) {
                Write-Host ("Style         : " + $cfg.theme.design)
                Write-Host ("Colors        : " + $cfg.theme.colorSource + " (" + ($(if ($cfg.theme.dark) { "dark" } else { "light" })) + ")")
                Write-Host ("Tiling        : " + ($(if ($cfg.tiling.enabled) { "ON (" + $cfg.tiling.layout + ")" } else { "OFF" })))
                Write-Host ("Top AppBar    : " + ($(if ($cfg.bar.enabled) { "ON (" + $cfg.bar.height + "px)" } else { "OFF" })))
            }
        }
    }
    "style" {
        $valid = @("lithic", "material", "adwaita", "fluent")
        if ($valid -notcontains $Arg1.ToLower()) {
            Write-Host "Usage: tecton style <lithic|material|adwaita|fluent>" -ForegroundColor Yellow
            break
        }
        $cfg = Load-Config
        if ($cfg) {
            $cfg.theme.design = $Arg1.ToLower()
            Save-Config $cfg
            Write-Host "Style updated: $($Arg1.ToLower())" -ForegroundColor Green
        }
    }
    "theme" {
        if ($Arg1.ToLower() -ne "dark" -and $Arg1.ToLower() -ne "light") {
            Write-Host "Usage: tecton theme <dark|light>" -ForegroundColor Yellow
            break
        }
        $cfg = Load-Config
        if ($cfg) {
            $cfg.theme.dark = ($Arg1.ToLower() -eq "dark")
            Save-Config $cfg
            Write-Host "Theme updated: $($Arg1.ToLower())" -ForegroundColor Green
        }
    }
    "color" {
        if ($Arg1.ToLower() -ne "signature" -and $Arg1.ToLower() -ne "wallpaper") {
            Write-Host "Usage: tecton color <signature|wallpaper>" -ForegroundColor Yellow
            break
        }
        $cfg = Load-Config
        if ($cfg) {
            $cfg.theme.colorSource = $Arg1.ToLower()
            Save-Config $cfg
            Write-Host "Color source updated: $($Arg1.ToLower())" -ForegroundColor Green
        }
    }
    "doctor" {
        Write-Host "=== TECTON DOCTOR ===" -ForegroundColor Cyan
        $exe = Resolve-Exe
        Write-Host ("[ " + ($(if ($exe) { "OK" } else { "WARN" })) + " ] Binary    : " + ($(if ($exe) { $exe } else { "not built" })))
        Write-Host ("[ " + ($(if (Test-Path $ConfigPath) { "OK" } else { "WARN" })) + " ] Config    : " + $ConfigPath)
        $wv2 = Get-ItemProperty "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" -ErrorAction SilentlyContinue
        Write-Host ("[ " + ($(if ($wv2) { "OK" } else { "WARN" })) + " ] WebView2  : " + ($(if ($wv2) { $wv2.pv } else { "unknown" })))
        $gwm = Get-Command glazewm -ErrorAction SilentlyContinue
        Write-Host ("[ INFO ] GlazeWM : " + ($(if ($gwm) { $gwm.Source } else { "not installed (built-in Win32 engine active)" })))
    }
    "config" {
        if (Test-Path $ConfigPath) {
            Start-Process notepad.exe $ConfigPath
        } else {
            Write-Host "Configuration file not found: $ConfigPath"
        }
    }
    default {
        Write-Host @"
Tecton CLI — Native Windows Desktop Shell

Commands:
  tecton start                                   Start the Tecton desktop shell
  tecton stop                                    Gracefully stop Tecton
  tecton status                                  Show shell and configuration status
  tecton style <lithic|material|adwaita|fluent>  Switch visual style live
  tecton theme <dark|light>                      Switch dark / light mode live
  tecton color <signature|wallpaper>             Switch palette source live
  tecton doctor                                  Verify your Windows installation
  tecton config                                  Open config.json in Notepad
"@
    }
}
