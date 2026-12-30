@echo off
rem All four versions, quicker than Build-All.cmd: every core works on the last step of a build too (thin LTO),
rem and the tests run beside the builds. Logs: build-fast-log.txt and test-log.txt.
setlocal
cd /d "%~dp0"
set "LOG=%~dp0build-fast-log.txt"
set CARGO="%USERPROFILE%\.cargo\bin\cargo.exe"
set CARGO_PROFILE_RELEASE_LTO=thin
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
echo Building all four versions on all cores. This window closes by itself.
echo Build started %DATE% %TIME%> "%LOG%"
if exist "%~dp0engine-rr-merge.zip" "%SystemRoot%\System32\tar.exe" -xmf "%~dp0engine-rr-merge.zip" -C "%~dp0enginehook source" >> "%LOG%" 2>&1
if errorlevel 1 goto bad
start "Tests" /min cmd /c ""%~dp0Run-Tests.cmd" > "%~dp0test-log.txt" 2>&1"
pushd "%~dp0enginehook source"
%CARGO% build --release -p enginehook --features nvidia >> "%LOG%" 2>&1 || goto bad
copy /y "target\release\enginehook.exe" "%~dp0EngineHook\enginehook-rr-avx2.exe" >nul || goto bad
call :pack AVX2 enginehook-rr-avx2.exe || goto bad
for %%Z in (3 4 5) do (
    call :one %%Z || goto bad
)
popd
echo ALL DONE %TIME%>> "%LOG%"
exit /b 0

:one
set "RUSTFLAGS=-C target-cpu=znver%1"
%CARGO% build --release -p enginehook --features nvidia --target x86_64-pc-windows-msvc >> "%LOG%" 2>&1 || exit /b 1
copy /y "target\x86_64-pc-windows-msvc\release\enginehook.exe" "%~dp0EngineHook\enginehook-rr-zen%1.exe" >nul || exit /b 1
call :pack Zen%1 enginehook-rr-zen%1.exe || exit /b 1
exit /b 0

:pack
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Pack-Release.ps1" -Name %1 -Exe %2 >> "%LOG%" 2>&1
exit /b %errorlevel%

:bad
echo ALL FAILED %TIME%>> "%LOG%"
exit /b 1
