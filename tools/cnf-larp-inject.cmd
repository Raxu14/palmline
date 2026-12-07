@echo off
rem palmline for a launcher with no mods folder (the CNF build of Larp): run this, then start the
rem game as usual (series-x.cmd). It waits for larp.exe and loads palmline.dll from this folder
rem into it. Run it again for each game start. Another launcher: cnf-larp-inject.cmd <its exe name>.
title palmline for CNF Larp
set "P=%~1"
if "%P%"=="" set "P=larp"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0cnf-larp-inject.ps1" -Process "%P%"
pause
