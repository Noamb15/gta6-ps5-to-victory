@echo off
rem Builds "PS5-save-to-Victory.exe" from app.py + ps5_to_victory.py (needs Python 3.8+).
rem The exe appears in the "dist" folder.
cd /d "%~dp0"
python -m venv .buildenv || goto :error
.buildenv\Scripts\python -m pip install --upgrade pyinstaller || goto :error
.buildenv\Scripts\python -m PyInstaller --noconfirm --clean --onefile --windowed ^
    --name "PS5-save-to-Victory" ^
    --hidden-import json --hidden-import queue --hidden-import struct ^
    --hidden-import threading --hidden-import time ^
    app.py || goto :error
echo.
echo Done: dist\PS5-save-to-Victory.exe
pause
exit /b 0
:error
echo.
echo Build failed.
pause
exit /b 1
