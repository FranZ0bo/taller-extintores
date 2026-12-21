$ErrorActionPreference = "Stop"

# Asegura que cargo y gcc esten disponibles incluso en sesiones abiertas antes de la instalacion
$extraPaths = @(
    "$env:USERPROFILE\.cargo\bin",
    "$env:LOCALAPPDATA\Microsoft\WinGet\Links"
)
foreach ($p in $extraPaths) {
    if ((Test-Path $p) -and ($env:PATH -notlike "*$p*")) {
        $env:PATH = "$p;$env:PATH"
    }
}

$exe = Join-Path $PSScriptRoot "target\debug\taller-extintores.exe"
if (-not (Test-Path $exe)) {
    Write-Host "Compilando servidor Rust..." -ForegroundColor Cyan
    Push-Location $PSScriptRoot
    cargo build
    Pop-Location
}

$ips = Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue |
    Where-Object { $_.IPAddress -notlike "127.*" -and $_.IPAddress -notlike "169.254.*" } |
    Select-Object -ExpandProperty IPAddress -Unique

Write-Host ""
Write-Host "=== Control de Taller de Extintores ===" -ForegroundColor Green
Write-Host "En esta PC:      http://localhost:3000"
foreach ($ip in $ips) {
    Write-Host "En celulares:    http://$($ip):3000"
}
Write-Host "Presiona Ctrl+C para detener el servidor."
Write-Host ""

Push-Location $PSScriptRoot
& $exe
Pop-Location
