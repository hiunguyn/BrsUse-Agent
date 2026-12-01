$ErrorActionPreference = "Stop"

$Repo = "hiunguyn/BrsUse-Agent"
$BinDir = if ($env:BRS_BIN_DIR) { $env:BRS_BIN_DIR } else { Join-Path $env:USERPROFILE ".local\bin" }

if (-not [Environment]::Is64BitOperatingSystem) {
  throw "brs: 64-bit Windows is required"
}

$Archive = "brs-windows-x64.zip"
if ($env:BRS_INSTALL_VERSION) {
  $Ver = $env:BRS_INSTALL_VERSION
  if (-not $Ver.StartsWith("v")) { $Ver = "v$Ver" }
  $BaseUrl = "https://github.com/$Repo/releases/download/$Ver"
} else {
  $BaseUrl = "https://github.com/$Repo/releases/latest/download"
}

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("brs-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $Tmp | Out-Null

try {
  $ZipPath = Join-Path $Tmp $Archive
  $SumsPath = Join-Path $Tmp "SHA256SUMS.txt"

  Write-Host "Downloading $Archive..."
  Invoke-WebRequest -UseBasicParsing -Uri "$BaseUrl/$Archive" -OutFile $ZipPath
  Invoke-WebRequest -UseBasicParsing -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $SumsPath

  $Expected = $null
  foreach ($Line in Get-Content $SumsPath) {
    if ($Line -match "^([0-9a-fA-F]{64})\s+[\*\.]?/?$([regex]::Escape($Archive))$") {
      $Expected = $Matches[1].ToLowerInvariant()
      break
    }
  }
  if (-not $Expected) {
    throw "brs: checksum for $Archive not found in SHA256SUMS.txt"
  }

  $Actual = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
  if ($Actual -ne $Expected) {
    throw "brs: checksum mismatch for $Archive (expected $Expected, got $Actual)"
  }

  $ExtractDir = Join-Path $Tmp "out"
  Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force
  New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
  $Target = Join-Path $BinDir "brs.exe"
  if (Test-Path $Target) {
    Rename-Item -Path $Target -NewName ("brs.exe.old-" + [System.Guid]::NewGuid().ToString("N").Substring(0, 8)) -ErrorAction SilentlyContinue
  }
  Move-Item -Path (Join-Path $ExtractDir "brs.exe") -Destination $Target -Force
  Write-Host "Installed brs to $Target"
} finally {
  Remove-Item -Path $Tmp -Recurse -Force -ErrorAction SilentlyContinue
}

& "$BinDir\brs.exe" install @args
$ExitCode = $LASTEXITCODE

if (($env:Path -split ';') -notcontains $BinDir) {
  $env:Path = "$BinDir;$env:Path"
}

if ($ExitCode -ne 0) {
  exit $ExitCode
}
