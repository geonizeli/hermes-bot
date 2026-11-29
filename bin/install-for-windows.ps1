# Builds the Windows app and installs it for the current user:
# %LOCALAPPDATA%\Programs\Hermes Bot, plus a Start Menu shortcut.
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot

& (Join-Path $PSScriptRoot 'build-for-windows.ps1')
if ($LASTEXITCODE) { exit $LASTEXITCODE }

$Source = Join-Path $Root 'windows-dist\Hermes Bot'
$Target = Join-Path $env:LOCALAPPDATA 'Programs\Hermes Bot'
New-Item -ItemType Directory -Force $Target | Out-Null
Copy-Item -Path (Join-Path $Source '*') -Destination $Target -Recurse -Force
$Exe = Join-Path $Target 'hermes-bot.exe'

$StartMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
$Link = Join-Path $StartMenu 'Hermes Bot.lnk'
$Shell = New-Object -ComObject WScript.Shell
$Shortcut = $Shell.CreateShortcut($Link)
$Shortcut.TargetPath = $Exe
$Shortcut.WorkingDirectory = $Target
$Shortcut.IconLocation = "$Exe,0"
$Shortcut.Description = 'Chat with Hermes bots'
$Shortcut.Save()

Write-Host "Installed $Exe"
Write-Host "Installed $Link"
Write-Host 'Open the Start Menu and search for Hermes Bot.'
