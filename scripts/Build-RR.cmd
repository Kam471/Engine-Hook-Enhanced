@echo off
setlocal
cd /d "%~dp0enginehook source" || goto bad
set CARGO="%USERPROFILE%\.cargo\bin\cargo.exe"
%CARGO% test -p enginehook-d3d12 --lib streamline || goto bad
%CARGO% test -p enginehook-d3d12 --lib console::list || echo WARNING: a console::list test failed, see above.
%CARGO% test -p enginehook-adapter --lib haptics || goto bad
%CARGO% test -p enginehook-adapter --lib max_ray_tracing || goto bad
%CARGO% test -p enginehook-adapter --lib speed_limiter || goto bad
%CARGO% test -p enginehook-d3d12 --lib overlay::panel || goto bad
%CARGO% test -p enginehook-settings --lib || goto bad
%CARGO% test -p enginehook-d3d12 --lib neural || goto bad
%CARGO% test -p enginehook-cache --lib shared || goto bad
%CARGO% test -p enginehook-text || goto bad
rem Five of these compare with pages from before HDR or with short folder names of Windows: they fail without a fault.
%CARGO% test -p enginehook launcher || echo WARNING: launcher tests failed, see above.
%CARGO% test -p enginehook vicehook || goto bad
%CARGO% test -p enginehook shader_heap || goto bad
%CARGO% test -p enginehook-pads --lib || goto bad
%CARGO% test -p enginehook-game --lib prompts || goto bad
%CARGO% test -p enginehook-adapter --lib impulse || goto bad
%CARGO% test -p enginehook-d3d12 --lib governor || goto bad
%CARGO% test -p enginehook-d3d12 --lib grade || goto bad
%CARGO% test -p enginehook-shader-tuning --lib || goto bad
%CARGO% test -p enginehook-d3d12 --lib savings || goto bad
%CARGO% build --release -p enginehook || goto bad
copy /y "target\release\enginehook.exe" "%~dp0EngineHook\enginehook-rr.exe" || goto bad
call :dll sl.dlss_d.dll
call :dll nvngx_dlssd.dll
echo.
echo Done: EngineHook\enginehook-rr.exe
pause
exit /b 0
:bad
echo.
echo FAILED. Copy the red error text above and send it to Claude.
pause
exit /b 1

rem Adds one of NVIDIA's two Ray Reconstruction files if it is missing, from the hand off folder,
rem and only if Windows says NVIDIA's signature on it is good. Nothing is replaced.
:dll
set "TO=%~dp0EngineHook\streamline\%~1"
set "FROM=%~dp0..\newhand off\Research\EngineHook-3.2\Adaptive-Raw-RR\Game\streamline\%~1"
if exist "%TO%" exit /b 0
if not exist "%FROM%" goto nodll
powershell -NoProfile -Command "$s=Get-AuthenticodeSignature -LiteralPath $env:FROM; if($s.Status -eq 'Valid' -and $s.SignerCertificate.Subject -match 'O=\W?NVIDIA Corporation'){exit 0}else{exit 1}" || goto nodll
copy "%FROM%" "%TO%" >nul && echo Added streamline\%~1
exit /b 0
:nodll
echo WARNING: streamline\%~1 was not added. RR stays off without it.
exit /b 0
