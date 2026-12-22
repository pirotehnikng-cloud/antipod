<#
.SYNOPSIS
  Удаляет antigravity-features-v2 и crossmem, останавливает их фоновые процессы
  и очищает ссылки на них в mcp_config.json (не затрагивая antipod-memory).
#>
param(
  [string]$AntiPodProfilesDir = ""
)

$ErrorActionPreference = "SilentlyContinue"

Write-Host "=== Очистка antigravity-features-v2 и crossmem ===" -ForegroundColor Cyan

# 0. Если установлен официальный деинсталлятор antigravity-features-v2 — запускаем откат app.asar
$uninstaller = Join-Path $env:USERPROFILE ".antigravity-features-v2\uninstaller.cjs"
if ((Test-Path $uninstaller) -and (Get-Command node -ErrorAction SilentlyContinue)) {
  Write-Host "Запускаю откат патча antigravity-features-v2..." -ForegroundColor Cyan
  node $uninstaller --cli
  Start-Sleep -Seconds 2
} else {
  $resDir = Join-Path $env:LOCALAPPDATA "Programs\Antigravity\resources"
  $bak = Join-Path $resDir "app.asar.bak"
  $asar = Join-Path $resDir "app.asar"
  if ((Test-Path $bak) -and (Test-Path $asar)) {
    Copy-Item $bak $asar -Force
    Remove-Item $bak -Force
    Write-Host "Восстановлен заводской app.asar из app.asar.bak" -ForegroundColor Yellow
  }
}

# 1. Остановить фоновые процессы node.exe, связанные с crossmem / antigravity-features-v2
$procs = Get-CimInstance Win32_Process -Filter "Name = 'node.exe'" | Where-Object {
  $_.CommandLine -match "crossmem|antigravity-features"
}
foreach ($p in $procs) {
  Write-Host "Останавливаю процесс node.exe (PID $($p.ProcessId))..."
  Stop-Process -Id $p.ProcessId -Force
}

# 2. Удалить папки/junction в текущем профиле и во всех AntiPodProfiles
$homes = @($env:USERPROFILE)
if (-not $AntiPodProfilesDir) {
  $candidate = Join-Path (Split-Path -Parent $PSScriptRoot) "AntiPodProfiles"
  if (Test-Path $candidate) { $AntiPodProfilesDir = $candidate }
  elseif (Test-Path "C:\Antipod\AntiPodProfiles") { $AntiPodProfilesDir = "C:\Antipod\AntiPodProfiles" }
}
if ($AntiPodProfilesDir -and (Test-Path $AntiPodProfilesDir)) {
  Get-ChildItem $AntiPodProfilesDir -Directory | ForEach-Object {
    $h = Join-Path $_.FullName "home"
    if (Test-Path $h) { $homes += $h }
  }
}

$homes = $homes | Select-Object -Unique
foreach ($h in $homes) {
  foreach ($sub in @(".crossmem", ".antigravity-features-v2")) {
    $target = Join-Path $h $sub
    if (Test-Path $target) {
      $item = Get-Item $target -Force
      if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        cmd /c rmdir "`"$target`"" | Out-Null
      } else {
        Remove-Item $target -Recurse -Force
      }
      Write-Host "Удалено: $target" -ForegroundColor Yellow
    }
  }

  # 3. Почистить записи crossmem / antigravity-features в mcp_config.json
  $mcpPath = Join-Path $h ".gemini\antigravity\mcp_config.json"
  if (Test-Path $mcpPath) {
    try {
      $json = Get-Content $mcpPath -Raw | ConvertFrom-Json
      if ($json.mcpServers) {
        $changed = $false
        $props = @($json.mcpServers.PSObject.Properties.Name)
        foreach ($name in $props) {
          if ($name -match "crossmem|antigravity-features") {
            $json.mcpServers.PSObject.Properties.Remove($name)
            $changed = $true
            Write-Host "Удалён MCP '$name' из $mcpPath" -ForegroundColor Yellow
          }
        }
        if ($changed) {
          $json | ConvertTo-Json -Depth 10 | Set-Content -Path $mcpPath -Encoding utf8
        }
      }
    } catch {
      Write-Warning "Не удалось разобрать ${mcpPath}: $_"
    }
  }
}

Write-Host "Готово! Хвосты crossmem и antigravity-features-v2 очищены." -ForegroundColor Green
