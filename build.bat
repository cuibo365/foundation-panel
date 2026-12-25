@echo off
setlocal
rem ============================================================
rem  Build foundation-panel (release).
rem  Env: Rust 1.100.0 (rustup in environment\foundation-panel),
rem  cargo in environment\tools\cargo, Node 24 in
rem  environment\foundation-panel\node, MSVC auto-discovered.
rem  rust-toolchain.toml selects 1.100.0 via RUSTUP_HOME.
rem  Steps: npm install (first run only) -> npm run build
rem         (native plugins cargo release + tauri build).
rem  Usage:
rem    build.bat        fast release (thin LTO) -> target\release\ + bundle\nsis\
rem    build.bat lto    delivery tier (fat LTO)  -> target\release-lto\ + bundle\nsis\
rem    nopause          do not wait for a key at the end (for callers)
rem  Steps: npm install (first run only) -> npm run build
rem         (native plugins cargo release + tauri build).
rem ============================================================

set "ENV_ROOT=D:\workspace-buddy\environment"
set "PANEL_ROOT=%~dp0"

rem  Parse nopause: skip the final pause when called from another script
set "NOPAUSE="
for %%A in (%*) do (
  if /i "%%A"=="nopause" set "NOPAUSE=1"
)
set "RUSTUP_HOME=%ENV_ROOT%\foundation-panel\rustup"
set "CARGO_HOME=%ENV_ROOT%\tools\cargo"
set "PATH=%ENV_ROOT%\foundation-panel\node;%CARGO_HOME%\bin;%PATH%"
rem  protoc for prost-wkt-types / easytier-proto build scripts
set "PROTOC=%ENV_ROOT%\tools\et-gui-setup\protoc\bin\protoc.exe"
set "PROTOC_INCLUDE=%ENV_ROOT%\tools\et-gui-setup\protoc\include"
if not exist "%PROTOC%" (
  echo == ERROR: protoc not found: %PROTOC% ==
  goto :fail
)

cd /d "%PANEL_ROOT%"

echo == tool versions ==
node --version || goto :fail
rem  npm is npm.cmd: without "call" control transfers into it and never comes back
call npm --version || goto :fail
cargo --version || goto :fail
rustc --version || goto :fail
echo.

if not exist "node_modules" (
  echo == npm install: first run, downloads deps incl. pinned foundation-ui tarball ==
  call npm install || goto :fail
) else (
  echo == node_modules found, skip npm install ==
  echo.
)

if /i "%~1"=="lto" (
  echo == npm run build --profile release-lto: delivery tier, fat LTO, slow link is expected ==
  echo.
  call npm run build -- --profile release-lto || goto :fail
  set "OUT_DIR=src-tauri\target\release-lto"
) else (
  echo == npm run build: native plugins ^(cargo, release^) + tauri build ^(vite + rust^) ==
  echo    first full rust build takes a while, no progress output is normal.
  echo.
  call npm run build || goto :fail
  set "OUT_DIR=src-tauri\target\release"
)

echo.
echo == BUILD OK ==
echo    exe:       %OUT_DIR%\sunshine-gui.exe
echo    installer: %OUT_DIR%\bundle\nsis\
if not defined NOPAUSE pause
goto :eof

:fail
echo.
echo BUILD FAILED, exit code %errorlevel%. See output above.
if not defined NOPAUSE pause
exit /b 1
