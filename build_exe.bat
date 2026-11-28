@echo off
rem Builds both apps (needs Python 3.8+). They appear in the "dist" folder:
rem   PS5-save-to-Victory.exe   (app.py        + ps5_to_victory.py)
rem   Victory-save-to-PS5.exe   (app_to_ps5.py + victory_to_ps5.py + ps5_to_victory.py)
cd /d "%~dp0"
python -m venv .buildenv || goto :error
.buildenv\Scripts\python -m pip install --upgrade pyinstaller || goto :error
.buildenv\Scripts\python -m PyInstaller --noconfirm --clean --onefile --windowed ^
    --name "PS5-save-to-Victory" ^
    --hidden-import json --hidden-import queue --hidden-import struct ^
    --hidden-import threading --hidden-import time ^
    app.py || goto :error
.buildenv\Scripts\python -m PyInstaller --noconfirm --clean --onefile --windowed ^
    --name "Victory-save-to-PS5" ^
    --hidden-import json --hidden-import queue --hidden-import struct ^
    --hidden-import threading --hidden-import time ^
    app_to_ps5.py || goto :error
echo.
echo Done: dist\PS5-save-to-Victory.exe and dist\Victory-save-to-PS5.exe
pause
exit /b 0
:error
echo.
echo Build failed.
pause
exit /b 1
