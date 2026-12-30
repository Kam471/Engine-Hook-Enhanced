@echo off
rem Ray Reconstruction is a row of the menu now: F10, Display. This file is here only to take the place of the older one,
rem which kept it on whatever the menu said, and switched an experiment with the frame pacing on.
cd /d "%~dp0"
set ENGINEHOOK_RR=
set EH_ADAPTIVE_2X=
start "" enginehook.exe
