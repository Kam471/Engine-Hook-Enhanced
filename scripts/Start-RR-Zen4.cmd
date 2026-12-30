@echo off
rem Only for a Zen 4 processor or newer: on an older one it ends at once.
set EH_EXE=enginehook-rr-zen4.exe
if not exist "%~dp0%EH_EXE%" echo %EH_EXE% is missing: run Build-Zen.cmd first.& pause & exit /b 1
call "%~dp0Start-RR.cmd"
