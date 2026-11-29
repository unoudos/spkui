@echo off
rem Compila demo_ui.c SIN consola (solo la ventana). Ejecuta demo_ui.exe desde ESTA carpeta (necesita ui.js y vspk.dll).
gcc demo_ui.c -I. ..\target\release\vspk.dll -o demo_ui.exe -mwindows || exit /b 1
copy /y ..\target\release\vspk.dll . >nul
echo OK - ejecuta demo_ui.exe
