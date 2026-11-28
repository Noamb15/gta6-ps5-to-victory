@echo off
title GTA VI PS5 save to Victory
cd /d "%~dp0"

set "PY="
where py >nul 2>nul && set "PY=py -3"
if not defined PY where python >nul 2>nul && set "PY=python"
if not defined PY (
    echo Python is not installed.
    echo Get it from https://www.python.org/downloads/  and tick "Add python.exe to PATH" when installing.
    echo.
    pause
    exit /b 1
)

%PY% "%~dp0ps5_to_victory.py" %*
echo.
pause
