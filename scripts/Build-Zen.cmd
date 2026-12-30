@echo off
rem Builds enginehook-rr for one kind of processor each: Zen 3, Zen 4, Zen 5.
rem Run Build-RR.cmd first: it runs the tests and makes enginehook-rr.exe, the AVX2 build.
rem One only:  Build-Zen.cmd 4
setlocal
cd /d "%~dp0enginehook source" || goto bad
set CARGO="%USERPROFILE%\.cargo\bin\cargo.exe"
if exist "%~dp0EngineHook\enginehook-rr.exe" copy /y "%~dp0EngineHook\enginehook-rr.exe" "%~dp0EngineHook\enginehook-rr-avx2.exe" >nul
set WANT=%*
if "%WANT%"=="" set WANT=3 4 5
for %%Z in (%WANT%) do (
    call :one %%Z || goto bad
)
echo.
echo Done. In the EngineHook folder:
dir /b "%~dp0EngineHook\enginehook-rr-*.exe"
echo Zips to upload to GitHub, in the github-release folder:
dir /b "%~dp0github-release\*.zip"
pause
exit /b 0

rem --target keeps the processor's flag away from the build's own helper programs,
rem so this PC can build for a newer processor than it has.
:one
echo.
echo === Zen %1 ===
set "RUSTFLAGS=-C target-cpu=znver%1"
%CARGO% build --release -p enginehook --features nvidia --target x86_64-pc-windows-msvc || exit /b 1
copy /y "target\x86_64-pc-windows-msvc\release\enginehook.exe" "%~dp0EngineHook\enginehook-rr-zen%1.exe" >nul || exit /b 1
if not exist "%~dp0github-release" mkdir "%~dp0github-release"
set "EH=%~dp0EngineHook"
set "OUT=%~dp0github-release\Engine-Hook-Enhanced-Zen%1.zip"
powershell -NoProfile -Command "Compress-Archive -Force -DestinationPath $env:OUT -Path ($env:EH+'\enginehook-rr-zen%1.exe'),($env:EH+'\Start-RR.cmd'),($env:EH+'\Start-RR-Zen%1.cmd'),'LICENSE','NOTICE','THIRD-PARTY-NOTICES.txt'" || exit /b 1
exit /b 0

:bad
echo.
echo FAILED. Copy the red error text above and send it to Claude.
pause
exit /b 1
