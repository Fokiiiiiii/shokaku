@echo off
chcp 65001 >nul
where.exe pwsh.exe >nul 2>&1
if errorlevel 1 (
    echo PowerShell 7 ^(pwsh^) を導入してください。
    pause
    exit /b 1
)
pwsh.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\start\start.ps1" -Stop %*
set "CODE=%errorlevel%"
if not "%CODE%"=="0" pause
exit /b %CODE%
