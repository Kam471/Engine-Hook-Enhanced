@echo off
cd /d "%~dp0"
if not exist "streamline\sl.dlss_d.dll" echo WARNING: streamline\sl.dlss_d.dll is missing, RR will stay off. Run GET-FILES.cmd.
if not exist "streamline\nvngx_dlssd.dll" echo WARNING: streamline\nvngx_dlssd.dll is missing, RR will stay off. Run GET-FILES.cmd.
set ENGINEHOOK_RR=1
rem Adaptive 2x pacing. It only works with NVIDIA's own 2x frame generation, Reflex On and no FPS cap,
rem and never while streamline\helper or streamline\mfg is installed.
set EH_ADAPTIVE_2X=1
set EH_LEAD_US=2000
set EH_HOLD_US=2000
if not defined EH_EXE set EH_EXE=enginehook.exe
%EH_EXE%
pause
