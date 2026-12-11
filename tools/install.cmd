@echo off
rem palmline installer: copies palmline.dll and palmline\palmline_core.dll into the mods folder of every launcher it finds
rem (Darner in each place it keeps its home, VIctory and its forks incl. ReVictory, Larp), creating the
rem mods folder when it is missing. Safe to run again to update. Settings live in one place for every
rem launcher (%LOCALAPPDATA%\palmline). Nothing else on the PC is changed.
setlocal enabledelayedexpansion
title palmline installer
set "DLL=%~dp0palmline.dll"
set "CORE=%~dp0palmline\palmline_core.dll"
echo.
echo   ==============================
echo     palmline installer
echo   ==============================
echo.
if not exist "%CORE%" set "DLL=%~dp0missing"
if not exist "%DLL%" (
  echo   palmline.dll or palmline\palmline_core.dll was not found next to this file.
  echo   Unpack the whole release zip and run Install.cmd from that folder.
  echo.
  pause
  exit /b 1
)
set "COUNT=0"
set "FAIL=0"

rem Darner keeps its home in DARNER_HOME, else %LOCALAPPDATA%\darner, else (when that cannot be
rem written) %USERPROFILE%\AppData\LocalLow\darner.
if defined DARNER_HOME if /i not "%DARNER_HOME%"=="%LOCALAPPDATA%\darner" call :mods "%DARNER_HOME%" "Darner (DARNER_HOME)"
call :mods "%LOCALAPPDATA%\darner" "Darner"
call :mods "%USERPROFILE%\AppData\LocalLow\darner" "Darner (LocalLow)"
rem VIctory and the forks that keep their home under another name ending in "victory" (ReVictory: revictory).
for /d %%F in ("%LOCALAPPDATA%\*victory") do call :mods "%%~fF" "%%~nxF"
if exist "%LOCALAPPDATA%\victory-side\" for /d %%F in ("%LOCALAPPDATA%\victory-side\*") do call :mods "%%~fF\victory" "VIctory fork %%~nxF"
call :mods "%LOCALAPPDATA%\larp" "Larp"

echo.
if "!COUNT!"=="0" (
  echo   No launcher folder was found.
  echo   Start your launcher ^(Darner, VIctory or Larp^) once, close it, then run Install.cmd again.
  echo   Or copy palmline.dll by hand into your launcher's mods folder.
) else if not "!FAIL!"=="0" (
  echo   Some copies failed: close the game and the launcher, then run Install.cmd again.
) else (
  echo   Done. Start the game and press F8 to open the menu.
)
echo.
pause
exit /b 0

rem :mods <launcher home> <name>: into <home>\mods when the launcher has been run here.
:mods
if not exist "%~1\" exit /b 0
set "H=%~1"
set "N=%~2"
if not exist "!H!\mods\" mkdir "!H!\mods" 2>nul
if not exist "!H!\mods\palmline\" mkdir "!H!\mods\palmline" 2>nul
copy /y "%CORE%" "!H!\mods\palmline\palmline_core.dll" >nul 2>nul
if errorlevel 1 set "BAD=1"
copy /y "%DLL%" "!H!\mods\palmline.dll" >nul 2>nul
if errorlevel 1 set "BAD=1"
if defined BAD (
  set "BAD="
  echo   [^^!] Could not copy into !H!\mods ^(game still running?^)
  set /a FAIL+=1
) else (
  echo   [OK] !N!:  !H!\mods\palmline.dll
  set /a COUNT+=1
)
exit /b 0
