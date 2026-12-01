@echo off
rem Igual que compila.cmd pero CON consola: ahi salen los avisos [spkui-ui] (erratas de atributos, ids repetidos...).
gcc demo_ui.c -I. ..\..\target\release\spkui.dll -o demo_ui_debug.exe || exit /b 1
copy /y ..\..\target\release\spkui.dll . >nul
echo OK - ejecuta demo_ui_debug.exe
