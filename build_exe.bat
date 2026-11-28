@echo off
rem Builds both apps (needs Python 3.8+). They appear in the "dist" folder:
rem   PS5-save-to-Victory.exe   (app.py        + ui_qt.py + ps5_to_victory.py + victory_to_ps5.py)
rem   Victory-save-to-PS5.exe   (app_to_ps5.py + ui_qt.py + ps5_to_victory.py + victory_to_ps5.py)
rem The windows use Qt (PySide6, LGPL).
cd /d "%~dp0"
python -m venv .buildenv || goto :error
.buildenv\Scripts\python -m pip install --upgrade pyinstaller PySide6-Essentials || goto :error
for %%A in ("PS5-save-to-Victory:app.py" "Victory-save-to-PS5:app_to_ps5.py") do (
    for /f "tokens=1,2 delims=:" %%N in (%%A) do (
        .buildenv\Scripts\python -m PyInstaller --noconfirm --clean --onefile --windowed ^
            --name "%%N" --exclude-module tkinter ^
            --hidden-import json --hidden-import queue --hidden-import struct ^
            --hidden-import threading --hidden-import time ^
            %%O || goto :error
    )
)
echo.
echo Done: dist\PS5-save-to-Victory.exe and dist\Victory-save-to-PS5.exe
pause
exit /b 0
:error
echo.
echo Build failed.
pause
exit /b 1
