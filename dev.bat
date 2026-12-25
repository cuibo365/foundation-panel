@echo off
setlocal
rem ============================================================
rem  Dev run for foundation-panel (tauri dev, debug profile).
rem  Same env as build.bat, but:
rem   - debug profile: incremental compile, fast iteration
rem   - npm run dev = native plugins (cargo, debug) + tauri dev
rem  Launches a dev window; close it or Ctrl+C to stop.
rem ============================================================

set "ENV_ROOT=D:\workspace-buddy\environment"
set "PANEL_ROOT=%~dp0"
set "RUSTUP_HOME=%ENV_ROOT%\foundation-panel\rustup"
set "CARGO_HOME=%ENV_ROOT%\tools\cargo"
set "PATH=%ENV_ROOT%\foundation-panel\node;%CARGO_HOME%\bin;%PATH%"
rem  protoc for prost-wkt-types / easytier-proto build scripts
set "PROTOC=%ENV_ROOT%\tools\et-gui-setup\protoc\bin\protoc.exe"
set "PROTOC_INCLUDE=%ENV_ROOT%\tools\et-gui-setup\protoc\include"
rem  Sunshine 本体目录（sunshine.exe 与 config 的父目录），dev 启动没有
rem  bundled 结构，get_sunshine_path 靠它指路。设置即信，不校验存在性。
set "EASY_REMOTE_SUNSHINE_PATH=D:\Program Files\easy-remote-client\sunshine"
if not exist "%PROTOC%" (
  echo == ERROR: protoc not found: %PROTOC% ==
  goto :fail
)

cd /d "%PANEL_ROOT%"

echo == tool versions ==
node --version || goto :fail
cargo --version || goto :fail
echo.

if not exist "node_modules" (
  echo == npm install: first run, downloads deps incl. pinned foundation-ui tarball ==
  call npm install || goto :fail
) else (
  echo == node_modules found, skip npm install ==
  echo.
)

echo == npm run dev ==
call npm run dev || goto :fail
goto :eof

:fail
echo.
echo DEV RUN FAILED, exit code %errorlevel%. See output above.
exit /b 1
