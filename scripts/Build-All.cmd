@echo off
rem Tests, builds and packs all four versions. What happened is in build-all-log.txt.
cd /d "%~dp0"
set "LOG=%~dp0build-all-log.txt"
echo Building all four versions. This window closes by itself. It takes a while.
echo Build started %DATE% %TIME%> "%LOG%"
call "%~dp0Build-RR.cmd" <nul >> "%LOG%" 2>&1
if errorlevel 1 goto bad
call "%~dp0Build-Zen.cmd" <nul >> "%LOG%" 2>&1
if errorlevel 1 goto bad
powershell -NoProfile -Command "Get-FileHash -LiteralPath (Get-ChildItem -LiteralPath '%~dp0github-release' -Filter *.zip).FullName | ForEach-Object { $_.Hash + ' ' + (Split-Path -Leaf $_.Path) }" >> "%LOG%" 2>&1
echo ALL DONE>> "%LOG%"
exit /b 0
:bad
echo ALL FAILED>> "%LOG%"
exit /b 1
