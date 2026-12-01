@echo off
rem Compila demo_ui.c SIN consola (solo la ventana). Ejecuta demo_ui.exe desde ESTA carpeta (necesita spkui.dll al lado; ui.js ya va dentro de la DLL).
gcc demo_ui.c -I. ..\..\target\release\spkui.dll -o demo_ui.exe -mwindows || exit /b 1
copy /y ..\..\target\release\spkui.dll . >nul
echo OK - ejecuta demo_ui.exe
