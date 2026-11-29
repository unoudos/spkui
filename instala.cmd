@echo off
rem Prepara todo lo necesario para compilar y usar vspk en Windows, y lo compila.
rem Necesita winget (viene con Windows 10/11). Si pide permisos de administrador, acepta.
cd /d "%~dp0"

echo == Rust (rustup)
where cargo >nul 2>&1
if errorlevel 1 (
  winget install -e --id Rustlang.Rustup --accept-source-agreements --accept-package-agreements
  echo.
  echo Rust instalado. CIERRA esta ventana, abre otra y vuelve a ejecutar instala.cmd
  pause
  exit /b 0
)

echo == Herramientas de compilacion de Visual Studio (las pide Rust en Windows)
where link >nul 2>&1
if errorlevel 1 (
  winget install -e --id Microsoft.VisualStudio.2022.BuildTools --accept-source-agreements --accept-package-agreements --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
)

echo == WebView2 (ya viene con Windows 11; en Windows 10 se instala aqui)
winget install -e --id Microsoft.EdgeWebView2Runtime --accept-source-agreements --accept-package-agreements >nul 2>&1

echo == gcc para los ejemplos en C (opcional)
where gcc >nul 2>&1
if errorlevel 1 winget install -e --id BrechtSanders.WinLibs.POSIX.UCRT --accept-source-agreements --accept-package-agreements

echo == Bun (bindings de TS, IDE de Spork y targets kt, rs y python)
where bun >nul 2>&1
if errorlevel 1 winget install -e --id Oven-sh.Bun --accept-source-agreements --accept-package-agreements

echo == cargo build --release
cargo build --release || (echo Fallo al compilar & pause & exit /b 1)

echo.
echo Listo: target\release\vspk.dll
echo Ahora:  c\ui\compila.cmd  (ejemplo en C)  -  python\examples\ui_contador.py  -  go\compila.txt
echo Opcional segun lo que uses: Python 3, Go, PHP, Julia, V. (Si Bun se acaba de instalar, abre otra ventana para tenerlo en el PATH.)
pause
