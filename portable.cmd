@echo off
setlocal
set "PATH=C:\msys64\ucrt64\bin;C:\Users\sdshu\.cargo\bin;C:\Program Files\nodejs;%PATH%"
cd /d "%~dp0"

set "OUT=%~dp0portable"
set "BIN=%~dp0src-tauri\target\release\hyperwin.exe"

echo [1/3] Building frontend + release binary (a few minutes)...
call npm run tauri build -- --no-bundle
if errorlevel 1 (
    echo.
    echo Build failed. See messages above.
    exit /b 1
)

echo [2/3] Locating WebView2Loader.dll...
set "LOADER="
for /d %%d in ("%~dp0src-tauri\target\release\build\webview2-com-sys-*") do (
    if not defined LOADER if exist "%%d\out\x64\WebView2Loader.dll" set "LOADER=%%d\out\x64\WebView2Loader.dll"
)
if not defined LOADER (
    echo WebView2Loader.dll not found in the build output.
    exit /b 1
)

echo [3/3] Staging portable output...
if not exist "%OUT%" mkdir "%OUT%"
copy /y "%BIN%" "%OUT%\HyperWin.exe" >nul
if errorlevel 1 (
    echo Failed to copy HyperWin.exe
    exit /b 1
)
copy /y "%LOADER%" "%OUT%\WebView2Loader.dll" >nul

echo.
echo Done. Portable app staged at:
echo   %OUT%\HyperWin.exe
echo   %OUT%\WebView2Loader.dll
echo Keep both files in the same folder when copying the app around.
endlocal
