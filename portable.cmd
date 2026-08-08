@echo off
setlocal
set "PATH=C:\msys64\ucrt64\bin;C:\Users\sdshu\.cargo\bin;C:\Program Files\nodejs;%PATH%"
cd /d "%~dp0"

set "OUT=%~dp0portable"
set "BIN=%~dp0src-tauri\target\release\hyperwin.exe"

echo [1/2] Building frontend + release binary (a few minutes)...
call npm run tauri build -- --no-bundle
if errorlevel 1 (
    echo.
    echo Build failed. See messages above.
    exit /b 1
)

echo [2/2] Staging portable output...
if not exist "%OUT%" mkdir "%OUT%"
copy /y "%BIN%" "%OUT%\HyperWin.exe" >nul
if errorlevel 1 (
    echo Failed to copy HyperWin.exe
    exit /b 1
)

echo.
echo Done. Portable app staged at:
echo   %OUT%\HyperWin.exe
echo The WebView2 loader is statically linked into the exe, so it is
echo self-contained (no WebView2Loader.dll needed).
endlocal
