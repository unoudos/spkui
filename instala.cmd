@echo off
rem Prepara todo lo necesario para compilar y usar spkui en Windows, y lo compila.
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

echo == cargo build --release --features sql
cargo build --release --features sql || (echo Fallo al compilar & pause & exit /b 1)

echo.
echo Listo: target\release\spkui.dll
echo Ahora:  c\ui\compila.cmd  (ejemplo en C)  -  python\examples\ui_contador.py  -  go\compila.txt
echo Opcional segun lo que uses: Python 3, Go, PHP, Julia, V. (Si Bun se acaba de instalar, abre otra ventana para tenerlo en el PATH.)
if /i not "%~1"=="android" goto fin
echo == Android: JDK 17 y SDK
winget install -e --id Microsoft.OpenJDK.17 --accept-source-agreements --accept-package-agreements
if "%ANDROID_HOME%"=="" set "ANDROID_HOME=%LOCALAPPDATA%\Android\Sdk"
if not exist "%ANDROID_HOME%\cmdline-tools\latest\bin\sdkmanager.bat" (
  mkdir "%ANDROID_HOME%\cmdline-tools" 2>nul
  powershell -NoProfile -Command "Invoke-WebRequest https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip -OutFile $env:TEMP\cmdtools.zip; Expand-Archive -Force $env:TEMP\cmdtools.zip '%ANDROID_HOME%\cmdline-tools'; if (Test-Path '%ANDROID_HOME%\cmdline-tools\latest') { Remove-Item -Recurse -Force '%ANDROID_HOME%\cmdline-tools\latest' }; Rename-Item '%ANDROID_HOME%\cmdline-tools\cmdline-tools' latest"
)
echo y| call "%ANDROID_HOME%\cmdline-tools\latest\bin\sdkmanager.bat" --licenses >nul
call "%ANDROID_HOME%\cmdline-tools\latest\bin\sdkmanager.bat" "platform-tools" "platforms;android-35" "build-tools;35.0.0"
echo Listo. En spkui-android, local.properties:  sdk.dir=%ANDROID_HOME:\=\\%
echo Compilar:  cd ..\spkui-android ^&^& gradlew.bat assembleDebug
:fin
pause
