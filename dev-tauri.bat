@echo off
setlocal
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
npm run tauri:dev
exit /b %ERRORLEVEL%
