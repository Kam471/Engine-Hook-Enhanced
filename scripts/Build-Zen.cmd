@echo off
rem Builds enginehook-rr for one kind of processor each: Zen 3, Zen 4, Zen 5.
rem Run Build-RR.cmd first: it runs the tests and makes enginehook-rr.exe, the AVX2 build.
rem One only:  Build-Zen.cmd 4
setlocal
cd /d "%~dp0enginehook source" || goto bad
set CARGO="%USERPROFILE%\.cargo\bin\cargo.exe"
if exist "%~dp0EngineHook\enginehook-rr.exe" copy /y "%~dp0EngineHook\enginehook-rr.exe" "%~dp0EngineHook\enginehook-rr-avx2.exe" >nul
if exist "%~dp0EngineHook\enginehook-rr-avx2.exe" powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Pack-Release.ps1" -Name AVX2 -Exe enginehook-rr-avx2.exe || goto bad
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
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Pack-Release.ps1" -Name Zen%1 -Exe enginehook-rr-zen%1.exe || exit /b 1
exit /b 0

:bad
echo.
echo FAILED. Copy the red error text above and send it to Claude.
pause
exit /b 1
