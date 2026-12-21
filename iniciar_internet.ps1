$ErrorActionPreference = "Stop"

# Asegura que cargo y gcc esten disponibles
$extraPaths = @(
    "$env:USERPROFILE\.cargo\bin",
    "$env:LOCALAPPDATA\Microsoft\WinGet\Links"
)
foreach ($p in $extraPaths) {
    if ((Test-Path $p) -and ($env:PATH -notlike "*$p*")) {
        $env:PATH = "$p;$env:PATH"
    }
}

$root = $PSScriptRoot
$envFile = Join-Path $root ".env"
$exe = Join-Path $root "target\debug\taller-extintores.exe"
$cloudflared = Join-Path $root "tools\cloudflared.exe"

if (-not (Test-Path $cloudflared)) {
    Write-Host "Descargando cloudflared..." -ForegroundColor Cyan
    New-Item -ItemType Directory -Force -Path (Join-Path $root "tools") | Out-Null
    Invoke-WebRequest -Uri "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-windows-amd64.exe" -OutFile $cloudflared -UseBasicParsing
}

# Cargar o crear .env con una clave de acceso segura para internet
$envMap = @{}
if (Test-Path $envFile) {
    Get-Content $envFile | ForEach-Object {
        $line = $_.Trim()
        if ($line -and -not $line.StartsWith("#") -and $line.Contains("=")) {
            $idx = $line.IndexOf("=")
            $k = $line.Substring(0, $idx).Trim()
            $v = $line.Substring($idx + 1).Trim()
            $envMap[$k] = $v
        }
    }
}

if (-not $envMap.ContainsKey("ACCESS_CODE") -or [string]::IsNullOrWhiteSpace($envMap["ACCESS_CODE"])) {
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $bytes = New-Object byte[] 4
    $rng.GetBytes($bytes)
    $num = ([BitConverter]::ToUInt32($bytes, 0) % 900000) + 100000
    $codigoNuevo = "EXT-$num"
    $envMap["ACCESS_CODE"] = $codigoNuevo
    if (-not $envMap.ContainsKey("DATABASE_URL")) { $envMap["DATABASE_URL"] = "sqlite://taller_extintores.db" }
    if (-not $envMap.ContainsKey("BIND_ADDR")) { $envMap["BIND_ADDR"] = "0.0.0.0:3000" }
    if (-not $envMap.ContainsKey("FRONTEND_DIR")) { $envMap["FRONTEND_DIR"] = "frontend" }

    $contenido = @(
        "DATABASE_URL=$($envMap['DATABASE_URL'])"
        "BIND_ADDR=$($envMap['BIND_ADDR'])"
        "FRONTEND_DIR=$($envMap['FRONTEND_DIR'])"
        "ACCESS_CODE=$($envMap['ACCESS_CODE'])"
        "CLOUDFLARE_TUNNEL_TOKEN=$($envMap['CLOUDFLARE_TUNNEL_TOKEN'])"
        "RUST_LOG=taller_extintores=info,tower_http=info"
    )
    Set-Content -Path $envFile -Value $contenido -Encoding UTF8
    Write-Host "Se genero una clave de acceso automatica en .env: $codigoNuevo" -ForegroundColor Yellow
}

if (-not (Test-Path $exe)) {
    Write-Host "Compilando servidor Rust..." -ForegroundColor Cyan
    Push-Location $root
    cargo build
    Pop-Location
}

$serverProc = $null
$tunnelProc = $null
$tunnelLog = Join-Path $root "cloudflared_tunnel.log"

try {
    Remove-Item -Force -ErrorAction SilentlyContinue $tunnelLog

    Write-Host "Iniciando servidor local en http://127.0.0.1:3000 ..." -ForegroundColor Cyan
    $serverProc = Start-Process -FilePath $exe -WorkingDirectory $root -PassThru -NoNewWindow

    Start-Sleep -Milliseconds 900

    $tunnelToken = $envMap["CLOUDFLARE_TUNNEL_TOKEN"]
    if (-not [string]::IsNullOrWhiteSpace($tunnelToken)) {
        Write-Host "Conectando Cloudflare Named Tunnel (URL fija configurada)..." -ForegroundColor Cyan
        $tunnelProc = Start-Process -FilePath $cloudflared -ArgumentList @("tunnel", "--no-autoupdate", "run", "--token", $tunnelToken) -WorkingDirectory $root -PassThru -NoNewWindow
        Write-Host ""
        Write-Host "=== Control de Taller activo en Internet ===" -ForegroundColor Green
        Write-Host "Clave de acceso (ACCESS_CODE): $($envMap['ACCESS_CODE'])" -ForegroundColor Yellow
        Write-Host "Presiona Ctrl+C para detener el servidor y el tunel."
    } else {
        Write-Host "Abriendo tunel HTTPS seguro (Cloudflare Tunnel)..." -ForegroundColor Cyan
        $tunnelProc = Start-Process -FilePath $cloudflared -ArgumentList @("tunnel", "--no-autoupdate", "--url", "http://127.0.0.1:3000", "--logfile", $tunnelLog) -WorkingDirectory $root -PassThru -WindowStyle Hidden

        $publicUrl = $null
        for ($i = 0; $i -lt 40; $i++) {
            Start-Sleep -Milliseconds 500
            if (Test-Path $tunnelLog) {
                $txt = Get-Content $tunnelLog -Raw -ErrorAction SilentlyContinue
                if ($txt -match "https://[a-z0-9-]+\.trycloudflare\.com") {
                    $publicUrl = $Matches[0]
                    break
                }
            }
        }

        Write-Host ""
        Write-Host "==========================================================" -ForegroundColor Green
        Write-Host "  CONTROL DE TALLER ACTIVO DESDE CUALQUIER RED / CELULAR  " -ForegroundColor Green
        Write-Host "==========================================================" -ForegroundColor Green
        if ($publicUrl) {
            Write-Host "  Enlace HTTPS (4G/5G/Wi-Fi): $publicUrl" -ForegroundColor Cyan
        } else {
            Write-Host "  Revisa $tunnelLog para ver el enlace HTTPS." -ForegroundColor Yellow
        }
        Write-Host "  Enlace local en esta PC:    http://localhost:3000"
        Write-Host "  Clave de acceso del taller: $($envMap['ACCESS_CODE'])" -ForegroundColor Yellow
        Write-Host "  (Puedes cambiar ACCESS_CODE en el archivo .env)"
        Write-Host "  Presiona Ctrl+C para detener el servidor y el tunel."
        Write-Host "==========================================================" -ForegroundColor Green
    }

    while (-not $serverProc.HasExited -and -not $tunnelProc.HasExited) {
        Start-Sleep -Seconds 1
    }
} finally {
    if ($tunnelProc -and -not $tunnelProc.HasExited) { Stop-Process -Id $tunnelProc.Id -Force -ErrorAction SilentlyContinue }
    if ($serverProc -and -not $serverProc.HasExited) { Stop-Process -Id $serverProc.Id -Force -ErrorAction SilentlyContinue }
}
