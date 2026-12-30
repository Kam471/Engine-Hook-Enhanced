@echo off
rem Gets the files of others that this EngineHook uses, from their makers' own pages, and puts them beside enginehook.exe.
rem   1. NVIDIA Streamline 2.14.16 (github.com/NVIDIA-RTX/Streamline): DLSS, Ray Reconstruction, frame generation, Reflex. In "streamline"
rem   2. Your choice, a tool for 3x and 4x on RTX 20, 30 and 40 cards. In "streamline\mfg" or "streamline\helper"
rem        XeMFG: MFG Unlocker 1.8.2 (github.com/dashdogy/MFG-Unlocker) with Intel XeSS 3.0.2 (github.com/intel/xess)
rem        SM86:  DLSSG for SM86 0.4.3-bugfix2 (github.com/sdli1995/dlssg_for_sm86)
rem   3. If you want mods: VISE 1.2.0 (github.com/letilav0/VISE). In "vise"
rem Every download is checked before anything is copied. Nothing else on the PC is changed. Doing it twice does no harm.
rem Without questions: GET-FILES.cmd [n, x or s] [y or n]   (n = no tool, x = XeMFG, s = SM86; then VISE yes or no)
setlocal DisableDelayedExpansion
title Files for EngineHook
set "SLURL=https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip"
set "SLSHA=32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b"
set "MUURL=https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.8.2/MFGUnlocker-v1.8.2.zip"
set "MUSHA=b8cd74e4aed75478e0a93e81e66c26fcb3e4ee22ea4533e3d95df4b2f16c1a35"
set "XEURL=https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip"
set "XESHA=88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990"
set "SMURL=https://github.com/sdli1995/dlssg_for_sm86/releases/download/0.4.3-bugfix2/dlssg-release-0.4.3-bugfix2-x64.zip"
set "SMSHA=032735c063d372d52961ca4583d449fa2f800be74d5d6373da3ee9b574bc0860"
set "INISHA=3624b70a2e507ca1dff5c6777a01413e74cce22d7da838c24b61c3c28e653aca"
set "VIURL=https://github.com/letilav0/VISE/releases/download/v1.2.0/VISE-Kelvaroq-1.2.0-windows-x64.zip"
set "VISHA=40eaae6dacb53644d389944094e86a393f785854732bf69ce1d01b12589b34a1"
set "SYS=%SystemRoot%\System32"
set "PS=%SYS%\WindowsPowerShell\v1.0\powershell.exe"
set "SELF=%~f0"
set "TMPD="
for %%i in ("%~dp0.") do set "BASE=%%~fi"
set "TO=%BASE%\streamline"
if not exist "%BASE%\enginehook.exe" goto nobase
if not exist "%BASE%\dstorage.dll" call :incomplete
"%PS%" -NoProfile -Command "if (Get-Process enginehook -ErrorAction SilentlyContinue) { exit 1 }"
if errorlevel 1 goto running

set "TOOL=%~1"
set "MODS=%~2"
if /i "%TOOL%"=="n" goto toolchosen
if /i "%TOOL%"=="x" goto toolchosen
if /i "%TOOL%"=="s" goto toolchosen
if not "%TOOL%"=="" goto usage
echo NVIDIA's own files give 2x on an RTX 40 card, and up to 4x on an RTX 50 card.
echo A tool that is not made by NVIDIA makes 3x and 4x possible on older cards. Intel XeSS then makes the extra frames.
echo.
echo   N  No tool, only NVIDIA's own   (RTX 50, or if 2x is enough on RTX 40)
echo   X  XeMFG                        (RTX 40)                 84 MB more
echo   S  SM86                         (RTX 20, 30 or 40)      139 MB more
"%SYS%\choice.exe" /c NXS /m "Which one"
if errorlevel 3 (set "TOOL=s") else if errorlevel 2 (set "TOOL=x") else set "TOOL=n"
:toolchosen
if /i "%MODS%"=="y" goto modschosen
if /i "%MODS%"=="n" goto modschosen
if not "%MODS%"=="" goto usage
echo.
echo VISE loads mods: scripts, plugins, models and textures (10 MB). It comes without mods of its own switched on.
"%SYS%\choice.exe" /c YN /m "Get VISE too"
if errorlevel 2 (set "MODS=n") else set "MODS=y"
:modschosen

set "TMPD=%TEMP%\enginehook-get-%RANDOM%%RANDOM%"
mkdir "%TMPD%" || (set "TMPD=" & goto fail)
echo.
call :get sl "NVIDIA Streamline (263 MB)" "%SLURL%" %SLSHA% || goto fail
"%SYS%\tar.exe" -xf "%TMPD%\sl.zip" -C "%TMPD%\sl" bin/x64 license.txt || goto fail
if /i "%TOOL%"=="x" goto getx
if /i "%TOOL%"=="s" goto gets
goto getmods

:getx
call :get mu "MFG Unlocker (7 MB)" "%MUURL%" %MUSHA% || goto fail
"%SYS%\tar.exe" -xf "%TMPD%\mu.zip" -C "%TMPD%\mu" MFGUnlocker.dll || goto fail
call :get xe "Intel XeSS (77 MB)" "%XEURL%" %XESHA% || goto fail
"%SYS%\tar.exe" -xf "%TMPD%\xe.zip" -C "%TMPD%\xe" bin/libxess_fg.dll bin/libxell.dll LICENSE.txt third-party-programs.txt || goto fail
goto getmods

:gets
call :get sm "DLSSG for SM86 (139 MB)" "%SMURL%" %SMSHA% || goto fail
"%SYS%\tar.exe" -xf "%TMPD%\sm.zip" -C "%TMPD%\sm" || goto fail
if not exist "%TMPD%\sm\dlssg_sm86\backend\sm86_backend.dll" goto fail
rem Its settings: the text after the marker at the end of this file, checked too.
"%PS%" -NoProfile -Command "$t = [IO.File]::ReadAllText($env:SELF); $m = '::INI' + '-BASE64::'; $b = [Convert]::FromBase64String($t.Substring($t.LastIndexOf($m) + $m.Length)); $f = $env:TMPD + '\sm\dlssg_sm86.ini'; [IO.File]::WriteAllBytes($f, $b); if ((Get-FileHash -LiteralPath $f -Algorithm SHA256).Hash -ne $env:INISHA) { Write-Host 'The stored settings are damaged.'; exit 1 }" || goto fail

:getmods
if /i "%MODS%"=="n" goto copy
call :get vi "VISE (10 MB)" "%VIURL%" %VISHA% || goto fail
"%SYS%\tar.exe" -xf "%TMPD%\vi.zip" -C "%TMPD%\vi" || goto fail
set "VI=%TMPD%\vi\VISE-Kelvaroq-1.2.0-windows-x64"
if not exist "%VI%\vise_kelvaroq_hook.dll" goto fail
rem EngineHook has its own mouse and keyboard, and reads mods\textures itself: these two stay off.
if not exist "%VI%\plugins\.disabled" mkdir "%VI%\plugins\.disabled" || goto fail
move /y "%VI%\plugins\vise-mnk.asi" "%VI%\plugins\.disabled\" >nul || goto fail
move /y "%VI%\plugins\vise-textures.asi" "%VI%\plugins\.disabled\" >nul || goto fail

:copy
echo Copying...
if not exist "%TO%" mkdir "%TO%" || goto fail
for %%f in (nis.license.txt nvngx_dlss.dll nvngx_dlss.license.txt nvngx_dlssg.dll reflex.license.txt sl.common.dll sl.dlss.dll sl.dlss_g.dll sl.interposer.dll sl.pcl.dll sl.reflex.dll) do copy /y "%TMPD%\sl\bin\x64\%%f" "%TO%\%%f" >nul || goto fail
copy /y "%TMPD%\sl\license.txt" "%TO%\license.txt" >nul || goto fail
rem Ray Reconstruction, from the same NVIDIA download.
for %%f in (sl.dlss_d.dll nvngx_dlssd.dll) do if exist "%TMPD%\sl\bin\x64\%%f" copy /y "%TMPD%\sl\bin\x64\%%f" "%TO%\%%f" >nul
if /i "%TOOL%"=="x" goto copyx
if /i "%TOOL%"=="s" goto copys
goto copymods

:copyx
if not exist "%TO%\mfg\RTXMFG-XeSS" mkdir "%TO%\mfg\RTXMFG-XeSS" || goto fail
copy /y "%TMPD%\mu\MFGUnlocker.dll" "%TO%\mfg\MFGUnlocker.dll" >nul || goto fail
for %%f in (bin\libxess_fg.dll bin\libxell.dll LICENSE.txt third-party-programs.txt) do copy /y "%TMPD%\xe\%%f" "%TO%\mfg\RTXMFG-XeSS\" >nul || goto fail
goto copymods

:copys
if not exist "%TO%\helper" mkdir "%TO%\helper" || goto fail
"%SYS%\robocopy.exe" "%TMPD%\sm\dlssg_sm86" "%TO%\helper\dlssg_sm86" /E /R:1 /W:1 /NJH /NJS /NFL /NDL /NP >nul
if errorlevel 8 goto fail
for %%f in (dlssg_sm86.ini LICENSE.md THIRD_PARTY_NOTICES.txt version.dll) do copy /y "%TMPD%\sm\%%f" "%TO%\helper\%%f" >nul || goto fail

:copymods
if /i "%MODS%"=="n" goto done
rem Settings, scripts and mods that are there already are kept.
if exist "%BASE%\vise\vise.ini" del "%VI%\vise.ini"
if exist "%BASE%\vise\ViceHook.ini" del "%VI%\ViceHook.ini"
"%SYS%\robocopy.exe" "%VI%" "%BASE%\vise" /E /XD "%VI%\sdk" "%VI%\tools" /R:1 /W:1 /NJH /NJS /NFL /NDL /NP >nul
if errorlevel 8 goto fail

:done
rmdir /s /q "%TMPD%"
echo.
echo Done. Start enginehook.exe, then in the game F10, Display: Upscaler = NVIDIA DLSS, and choose Frame generation there.
if exist "%TO%\helper\version.dll" if exist "%TO%\mfg\MFGUnlocker.dll" echo Both tools are there now. F10, Display, Frame maker chooses the one for the next start, or NVIDIA's own.
if /i "%TOOL%"=="n" if exist "%TO%\helper\version.dll" echo SM86 from an earlier time is still there. In F10, Display, set Frame maker to NVIDIA DLSS, or delete the folder streamline\helper.
if /i "%TOOL%"=="n" if exist "%TO%\mfg\MFGUnlocker.dll" echo XeMFG from an earlier time is still there. In F10, Display, set Frame maker to NVIDIA DLSS, or delete the folder streamline\mfg.
if /i "%MODS%"=="y" echo Mods go into the folder "vise", see README.txt.
if not exist "%BASE%\dstorage.dll" call :incomplete
if "%~1"=="" pause
exit /b 0

rem :get <name> <what> <address> <sha256>
:get
mkdir "%TMPD%\%~1" || exit /b 1
echo Downloading %~2...
"%SYS%\curl.exe" -L --fail --retry 3 -# -o "%TMPD%\%~1.zip" "%~3" || exit /b 1
set "GETZIP=%TMPD%\%~1.zip"
set "GETSHA=%~4"
"%PS%" -NoProfile -Command "if ((Get-FileHash -LiteralPath $env:GETZIP -Algorithm SHA256).Hash -ne $env:GETSHA) { Write-Host 'The download is not the expected file.'; exit 1 }"
exit /b %errorlevel%

:usage
echo Not understood. Double-click this file, or: GET-FILES.cmd [n, x or s] [y or n]. Nothing was changed.
exit /b 4
:nobase
echo enginehook.exe is not beside this file. Nothing was changed.
echo This file is running from:
echo    "%BASE%"
echo.
echo - Did you open it inside the zip? Unpack the WHOLE zip into a normal folder first, then run it there.
echo - The program has to be called exactly enginehook.exe, in the same folder as this file.
if "%~1"=="" pause
exit /b 2
rem The program needs it, this download does not.
:incomplete
echo.
echo WARNING: dstorage.dll is missing beside enginehook.exe, so the game will not start from this folder.
echo Unpack the WHOLE newest zip over this folder and keep the folder "data". The first zips lacked that file.
echo.
exit /b 0
:running
echo EngineHook is running. Close the game and the launcher and run this again. Nothing was changed.
if "%~1"=="" pause
exit /b 3
:fail
echo.
echo FAILED: see the message above. Run this again.
if defined TMPD if exist "%TMPD%" rmdir /s /q "%TMPD%"
if "%~1"=="" pause
exit /b 1

::INI-BASE64::
OyBETFNTRyBTTTg2IC0gQ29weSB2ZXJzaW9uLmRsbCwgdGhpcyBJTkksIGFuZCBkbHNzZ19zbTg2
XCBiZXNpZGUgdGhlIGdhbWUgRVhFIChvbmUgcHJveHkgRExMIG9ubHk7IHNlZSBhbHRlcm5hdGl2
ZXNcUkVBRE1FLm1kKS4KOyBSVFggMjAgKFNNNzUpIC8gUlRYIDMwIChTTTg2KSBhdXRvLWRldGVj
dGVkLiBSZXN0YXJ0IGdhbWUgYWZ0ZXIgZWRpdGluZy4gSW52YWxpZCB2YWx1ZXMgZGlzYWJsZSB0
aGF0IGZlYXR1cmUgKGNoZWNrIGxvZykuCjsg5bCGIHZlcnNpb24uZGxs44CB5pysIElOSSDkuI4g
ZGxzc2dfc204Nlwg5aSN5Yi25Yiw5ri45oiP5Li756iL5bqP5peB77yI5LuF5pS+5LiA5Liq5Luj
55CGIERMTO+8ie+8m+S/ruaUueWQjumHjeWQr+eUn+aViO+8m+Whq+mUmeWAvOS8muWBnOeUqOWv
ueW6lOWKn+iDveOAggoKW0dlbmVyYWxdCjsgMSA9IEZyYW1lIEdlbmVyYXRpb24gb24sIDAgPSBv
ZmYgLyAxID0g5byA5ZCv5bin55Sf5oiQ77yMMCA9IOWFs+mXrQpFbmFibGVkPTEKCltGcmFtZUdl
bmVyYXRpb25dCjsgRW5naW5lOiBETFNTIChOVklESUEsIGRlZmF1bHQpIHwgWGVTUyAoSW50ZWwg
WGVTUy1GRywgMlgtNFggb25seSwgbm8gZmFsbGJhY2spCkVuZ2luZT1YZVNTCjsgR2VuZXJhdGVk
IGZyYW1lcyBwZXIgcmVhbCBmcmFtZTogMT0yWCwgMj0zWCwgMz00WCAoZGVmYXVsdCksIDQ9NVgs
IDU9NlggKERMU1Mgb25seTsgWGVTUyBtYXggMykKTWF4R2VuZXJhdGVkRnJhbWVzPTMKCltETFNT
R10KOyBPbmx5IGZvciBFbmdpbmU9RExTUyAvIOS7hSBFbmdpbmU9RExTUyDnlJ/mlYgKOyAwPXN0
b2NrLCAxPWJpdC1leGFjdCBhY2NlbCAoZGVmYXVsdCksIDI9dGllciAxICsgbG9zc3kgaW1hZ2Ug
a2VybmVscywgMz1tYXggbG9zc3kgc3BlZWQKT3B0aW1pemVkPTEKOyBRdWFsaXR5IChkZWZhdWx0
LCBiaXQtZXhhY3QpIHwgUGVyZm9ybWFuY2UgKElOVDggMjo0IHNwYXJzZSArIHplcm8tY2FuZCBm
YXN0IHBhdGgsIGxvd2VyIFZSQU0pCk1vZGU9UXVhbGl0eQo7IEE9ZGVmYXVsdCwgQj1VSSByZWNv
bXBvc2l0aW9uLCBDPUZHIExpdGUgKGZhc3Rlciwgc2xpZ2h0bHkgbG93ZXIgSFVEL2VkZ2UgcXVh
bGl0eSkKUHJlc2V0PUEKCltYZVNTRkddCjsgT25seSBmb3IgRW5naW5lPVhlU1MgLyDku4UgRW5n
aW5lPVhlU1Mg55Sf5pWICjsgUXVhbGl0eSAoZGVmYXVsdCwgYml0LWV4YWN0KSB8IFBlcmZvcm1h
bmNlIChJTlQ4IDI6NCBzcGFyc2UgKyBoYWxmLXJlcyBmYXN0IHBhdGgsIGxvd2VyIFZSQU0pCk1v
ZGU9UXVhbGl0eQo7IE9wdGljYWwgZmxvdzogQ29hcnNlIHwgTWlkZGxlIChkZWZhdWx0KSB8IEZp
bmUgfCBDb2Fyc2VBdDRLIChDb2Fyc2UgPj0gNEssIGVsc2UgTWlkZGxlKQpGbG93UmVzb2x1dGlv
bj1Db2Fyc2UKOyBVSSBjb21wb3NpdGlvbjogQXV0by8wPW9mZiAoZGVmYXVsdCwgaW50ZXJwb2xh
dGUgZnVsbCBmcmFtZSksIDE9c3RyaWN0IEhVRC1sZXNzICsgVUkgY29tcG9zaXRlClVzZUh1ZGxl
c3M9QXV0bwoKW1N1cGVyUmVzb2x1dGlvbl0KOyBSVFggMzAgLyAyMCBvbmx5LiBPZmYgKGRlZmF1
bHQpIHwgQXV0by1QRVJGIChQZXJmb3JtYW5jZSB0aWVyKSB8IEF1dG8tSU5UOCAoUHJlY2lzaW9u
IHRpZXIpCjsgR2xvYmFsIHByZXNldCBvdmVycmlkZTogTS1QRVJGIC8gTC1QRVJGIChQZXJmb3Jt
YW5jZSkgfCBNLUlOVDggLyBMLUlOVDggKFByZWNpc2lvbikgfCBNLUZQMTYgLyBMLUZQMTYgKGJh
c2VsaW5lKQo7IE9wdGlvbmFsIHBlci10aWVyIGtleXM6IFRpZXJETEFBIC8gVGllclF1YWxpdHkg
LyBUaWVyQmFsYW5jZWQgLyBUaWVyUGVyZm9ybWFuY2UgLyBUaWVyVWx0cmFQZXJmb3JtYW5jZSAv
IFRpZXJVbHRyYVF1YWxpdHkKTW9kZT1PZmYKCltSYXlSZWNvbnN0cnVjdGlvbl0KOyBSVFggMzAg
LyAyMCBvbmx5IChkcml2ZXIgPj0gNTgwKS4gT2ZmIChkZWZhdWx0KSB8IFBlcmZvcm1hbmNlICgx
MDAlIGRlbnNlIHplcm8tZmxpY2tlciBmYXN0IHBhdGgpIHwgTWl4ZWQgKFByZWNpc2lvbiBoaWdo
LWZpZGVsaXR5KQpNb2RlPU9mZgoKOyAtLS0gQWR2YW5jZWQgLyBEaWFnbm9zdGljcyAocmFyZWx5
IG5lZWRlZCkgLyDku6XkuIvkuLrpnZ7luLjnlKjkuI7or4rmlq3pobkgLS0tCgpbUnVudGltZV0K
OyBCdW5kbGVkIChkZWZhdWx0LCBkbHNzZ19zbTg2XHJ1bnRpbWVcbnZuZ3hfZGxzc2cuZGxsKSB8
IEV4dGVybmFsIHwgUGlubmVkIChhZHZhbmNlZCkKTW9kZT1CdW5kbGVkCgpbTG9nZ2luZ10KOyBM
ZXZlbDogMD1vZmYsIDE9ZXJyb3JzIChkZWZhdWx0KSwgMj1pbmZvLCAzPXRyYWNlIC0+IDxEaXJl
Y3Rvcnk+XGRsc3NnX3NtODYubG9nCkxldmVsPTEKRGlyZWN0b3J5PWRsc3NnX3NtODZcbG9ncwoK
OyBNb3JlIGFkdmFuY2VkIC8gW0NvbXBhdGliaWxpdHldIC8gW0RlYnVnXSBrZXlzIChEZWJ1Z0h1
ZCwgVG9nZ2xlT2ZmaWNpYWxLZXksIE1hcmtlclNjYWxlLCBDYXB0dXJlLCBDYXB0dXJlU1IsIEZy
YW1lVGltaW5nLCBSb3V0ZXIsIGV0Yy4pOiBzZWUgZG9jc1xJTlNUQUxMLm1kCg==
