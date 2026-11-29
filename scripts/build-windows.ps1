$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
cargo build --release
if (Test-Path dist) { Remove-Item dist -Recurse -Force }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\unwrapmytexture.exe dist\UNWRAPMYTEXTURE.exe
Copy-Item README.md dist\
Compress-Archive -Path dist\* -DestinationPath dist\UNWRAPMYTEXTURE-windows-x64.zip -Force
Write-Host "Done: dist\UNWRAPMYTEXTURE.exe and dist\UNWRAPMYTEXTURE-windows-x64.zip"
