# Installs stash on Windows (x64), for this user only. No administrator rights.
#   install.ps1 [cli|desktop|all|uninstall]     default: cli
# $env:STASH_VERSION = 'v0.3.0' picks a release instead of the newest.
# $env:STASH_FROM = 'folder'    installs files you downloaded yourself.
param([ValidateSet('cli', 'desktop', 'all', 'uninstall')][string]$What = 'cli')
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue' # the progress bar makes Windows PowerShell downloads very slow

$Repo = 'psycocodes/stash'
$Dir = Join-Path $env:LOCALAPPDATA 'Programs\stash'
$Link = Join-Path ([Environment]::GetFolderPath('Programs')) 'stash.lnk'

function Get-UserPath { @([Environment]::GetEnvironmentVariable('Path', 'User') -split ';' | Where-Object { $_ }) }
function Set-UserPath($Parts) { [Environment]::SetEnvironmentVariable('Path', ($Parts -join ';'), 'User') }

if ($What -eq 'uninstall') {
  foreach ($f in @((Join-Path $Dir 'stash.exe'), (Join-Path $Dir 'stash-desktop.exe'), $Link)) { if (Test-Path $f) { Remove-Item $f } }
  Set-UserPath (Get-UserPath | Where-Object { $_ -ne $Dir })
  Write-Host 'stash is removed. Your downloads and settings are still there.'
  return
}
if (-not [Environment]::Is64BitOperatingSystem) { throw 'stash needs 64-bit Windows.' }

$Tmp = Join-Path ([IO.Path]::GetTempPath()) ("stash-" + [guid]::NewGuid())
New-Item -ItemType Directory $Tmp | Out-Null

$Gh = $false
if (Get-Command gh -ErrorAction SilentlyContinue) {
  # gh writes to stderr when nobody is signed in, which must not stop the script.
  $ErrorActionPreference = 'Continue'; gh auth status 2>&1 | Out-Null; $Gh = $LASTEXITCODE -eq 0; $ErrorActionPreference = 'Stop'
}
function Get-Asset($Name) {
  $to = Join-Path $Tmp $Name
  if ($Gh) {
    # gh reaches the releases while the repository is private; anyone else needs it to be public.
    $pick = @(); if ($env:STASH_VERSION) { $pick = @($env:STASH_VERSION) }
    gh release download @pick -R $Repo -p $Name -D $Tmp
    if ($LASTEXITCODE -ne 0) { throw "Could not download $Name" }
  } else {
    $at = 'latest/download'; if ($env:STASH_VERSION) { $at = "download/$env:STASH_VERSION" }
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -UseBasicParsing "https://github.com/$Repo/releases/$at/$Name" -OutFile $to
  }
  $to
}
function Install-Exe($Name, $As) {
  if ($env:STASH_FROM) {
    $file = Join-Path $env:STASH_FROM $Name
  } else {
    Write-Host "Downloading $Name"
    $file = Get-Asset $Name
    $sums = Join-Path $Tmp 'SHA256SUMS'; if (-not (Test-Path $sums)) { $sums = Get-Asset 'SHA256SUMS' }
    $want = Get-Content $sums | Where-Object { ($_ -split '\s+')[1] -eq $Name } | ForEach-Object { ($_ -split '\s+')[0] }
    if (-not $want -or $want -ne (Get-FileHash $file -Algorithm SHA256).Hash) { throw "$Name does not match its checksum, so nothing was installed." }
  }
  New-Item -ItemType Directory -Force $Dir | Out-Null
  $to = Join-Path $Dir $As
  try { Copy-Item $file $to -Force } catch { throw "Could not write $to. Close stash and try again." }
  Write-Host "Installed $to"
}

try {
  if ($What -ne 'desktop') {
    Install-Exe 'stash-cli-windows-x64.exe' 'stash.exe'
    if ((Get-UserPath) -notcontains $Dir) { Set-UserPath (@(Get-UserPath) + $Dir); Write-Host 'Open a new terminal to use the stash command.' }
  }
  if ($What -ne 'cli') {
    Install-Exe 'stash-desktop-windows-x64.exe' 'stash-desktop.exe'
    $s = (New-Object -ComObject WScript.Shell).CreateShortcut($Link)
    $s.TargetPath = Join-Path $Dir 'stash-desktop.exe'; $s.Description = 'Paste a link, get the file'; $s.Save()
    Write-Host 'stash is in your Start menu.'
  }
  if (-not (Get-Command ffmpeg -ErrorAction SilentlyContinue)) { Write-Host 'stash needs FFmpeg to join video with sound. Get it with: winget install Gyan.FFmpeg' }
} finally { Remove-Item $Tmp -Recurse -Force }
