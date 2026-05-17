@echo off
REM === Stumble Misk Launcher - one-click Windows build ===
REM Requires: Rust (https://rustup.rs) + MSVC Build Tools (Desktop C++ workload)

setlocal
echo.
echo === Installing tauri-cli (one-time) ===
cargo install tauri-cli --version "^2" --locked
if errorlevel 1 goto :err

echo.
echo === Building release installer ===
cd src-tauri
cargo tauri build
if errorlevel 1 goto :err

echo.
echo === DONE ===
echo Installer: src-tauri\target\release\bundle\nsis\Stumble Misk_1.0.0_x64-setup.exe
explorer target\release\bundle\nsis
goto :eof

:err
echo.
echo *** Build failed. See errors above. ***
pause
exit /b 1
