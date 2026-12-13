@echo off
chcp 65001 >nul
title MGBot.IoT Virtual Meteostation (Rust + React)
cd /d "%~dp0"

echo ======================================================================
echo    MGBot.IoT - Виртуальная Метеостанция (Rust + React)
echo    Сервер:     https://panel.iotik.ru
echo    Источники:  RP5, Gismeteo, Яндекс Погода
echo ======================================================================
echo.

if exist "C:\nodejs" set "PATH=C:\nodejs;%PATH%"
if exist "%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin" set "PATH=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin;%PATH%"
if exist "C:\w64devkit\bin" set "PATH=C:\w64devkit\bin;%PATH%"

if not exist "backend\config.json" if exist "backend\config.example.json" copy /Y "backend\config.example.json" "backend\config.json" >nul

set "EXE_PATH=backend\target\release\meteo-backend.exe"
set "DIST_HTML=frontend\dist\index.html"

if exist "%DIST_HTML%" goto frontend_ready
echo [1/4] Сборка React-фронтенда...
where npm >nul 2>nul
if errorlevel 1 goto err_no_npm
pushd frontend
if not exist "node_modules" call npm install
if errorlevel 1 goto err_npm
call npm run build
if errorlevel 1 goto err_npm
popd
goto check_backend

:frontend_ready
echo [1/4] Готовый React-фронтенд найден: %DIST_HTML%

:check_backend
if exist "%EXE_PATH%" goto backend_ready
echo [2/4] Сборка Rust-бэкенда (release)...
where cargo >nul 2>nul
if errorlevel 1 goto err_no_cargo
pushd backend
cargo build --release
if errorlevel 1 goto err_cargo
popd
goto start_app

:backend_ready
echo [2/4] Готовый Rust-бэкенд найден: %EXE_PATH%

:start_app
echo [3/4] Открытие веб-интерфейса в браузере...
start "" http://127.0.0.1:5000
echo [4/4] Запуск метеостанции...
echo.
echo Локальный адрес: http://127.0.0.1:5000
echo Для остановки нажмите Ctrl + C
echo ======================================================================
echo.

"%EXE_PATH%"
echo.
echo Сервер завершил работу.
pause
exit /b 0

:err_no_npm
echo [ОШИБКА] Node.js / npm не найден в PATH!
pause
exit /b 1

:err_npm
popd
echo [ОШИБКА] Не удалось собрать React-фронтенд!
pause
exit /b 1

:err_no_cargo
echo [ОШИБКА] Rust / Cargo не найден в PATH!
pause
exit /b 1

:err_cargo
popd
echo [ОШИБКА] Не удалось собрать Rust-бэкенд!
pause
exit /b 1
