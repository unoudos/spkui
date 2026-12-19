@echo off
cd /d "%~dp0"
set R=C:\00\spork

echo === spkui (cargo build --release) ===
pushd "%R%\spkui"
call cargo build --release
if errorlevel 1 (
    echo ERROR compilando spkui
    popd
    goto :fin
)
popd

echo.
echo === copiando a C:\spork ===
if not exist "C:\spork" mkdir "C:\spork"
call :cp "%R%\spkui\target\release\spkui.dll" "C:\spork\"
goto :fin

:cp
copy /y %1 %2 >nul
if errorlevel 1 (echo ERROR copiando %~nx1) else (echo OK %~nx1 -^> %2)
exit /b

:fin
pause
