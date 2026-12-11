@echo off
rem palmline uninstaller: removes palmline.dll from every launcher's mods folder. Your settings,
rem saved positions and log (%LOCALAPPDATA%\palmline) are kept unless you delete that folder yourself.
setlocal enabledelayedexpansion
title palmline uninstaller
echo.
set "FOUND=0"
if defined DARNER_HOME call :mods "%DARNER_HOME%"
call :mods "%LOCALAPPDATA%\darner"
call :mods "%USERPROFILE%\AppData\LocalLow\darner"
for /d %%F in ("%LOCALAPPDATA%\*victory") do call :mods "%%~fF"
if exist "%LOCALAPPDATA%\victory-side\" for /d %%F in ("%LOCALAPPDATA%\victory-side\*") do call :mods "%%~fF\victory"
call :mods "%LOCALAPPDATA%\larp"
if "!FOUND!"=="0" echo   palmline is not installed.
echo.
echo   Settings kept in %LOCALAPPDATA%\palmline ^(delete that folder to remove them too^).
echo.
pause
exit /b 0

:mods
set "H=%~1"
if not exist "!H!\mods\palmline.dll" exit /b 0
del /f "!H!\mods\palmline.dll" >nul 2>nul
del /f "!H!\mods\palmline\palmline_core.dll" >nul 2>nul
rd "!H!\mods\palmline" >nul 2>nul
if exist "!H!\mods\palmline.dll" (echo   [^^!] Could not remove !H!\mods\palmline.dll ^(game still running?^)) else (echo   [OK] Removed !H!\mods\palmline.dll& set /a FOUND+=1)
exit /b 0
