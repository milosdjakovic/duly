# Installs the `duly` command on Windows, without the app and without admin rights:
#   irm https://github.com/milosdjakovic/duly/releases/latest/download/install.ps1 | iex
# $env:DULY_VERSION = "0.2.0" picks a release (default: the latest); $env:DULY_INSTALL_DIR picks
# the folder (default: %LOCALAPPDATA%\Programs\duly, added to your PATH); $env:DULY_DOWNLOAD_URL
# replaces the releases address (mirrors, tests). The x64 build also runs on Windows on ARM.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$root = if ($env:DULY_DOWNLOAD_URL) { $env:DULY_DOWNLOAD_URL } else { 'https://github.com/milosdjakovic/duly/releases' }
$base = if ($env:DULY_VERSION) { "$root/download/v$($env:DULY_VERSION.TrimStart('v'))" } else { "$root/latest/download" }
$dir = if ($env:DULY_INSTALL_DIR) { $env:DULY_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\duly' }
$name = 'duly-x86_64-pc-windows-msvc.zip'

$tmp = Join-Path ([IO.Path]::GetTempPath()) ('duly-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "Downloading $base/$name"
    Invoke-WebRequest -Uri "$base/$name" -OutFile (Join-Path $tmp $name) -UseBasicParsing
    Invoke-WebRequest -Uri "$base/$name.sha256" -OutFile (Join-Path $tmp "$name.sha256") -UseBasicParsing
    $want = ((Get-Content (Join-Path $tmp "$name.sha256") -Raw).Trim() -split '\s+')[0].ToLower()
    $got = (Get-FileHash (Join-Path $tmp $name) -Algorithm SHA256).Hash.ToLower()
    if ($got -ne $want) {
        throw "duly: the download's checksum doesn't match ($got, expected $want). Nothing was installed."
    }
    Expand-Archive -Path (Join-Path $tmp $name) -DestinationPath (Join-Path $tmp 'out') -Force
    $exe = Join-Path $tmp 'out\duly.exe'
    if (-not (Test-Path $exe)) { throw 'duly: the archive has no duly.exe in it. Nothing was installed.' }
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    Move-Item -Force -Path $exe -Destination (Join-Path $dir 'duly.exe')

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not (($userPath -split ';') -contains $dir)) {
        [Environment]::SetEnvironmentVariable('Path', (($userPath, $dir) -ne '' -join ';'), 'User')
        Write-Host "Added $dir to your PATH: open a new terminal to use duly."
    }
    $version = & (Join-Path $dir 'duly.exe') --version
    Write-Host "Installed $version at $(Join-Path $dir 'duly.exe')."
    Write-Host 'Next: duly agents allow C:\path\to\your\vault, then duly agents on (both ask you to confirm).'
}
finally {
    Remove-Item -Recurse -Force -Path $tmp -ErrorAction SilentlyContinue
}
