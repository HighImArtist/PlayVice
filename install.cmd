@echo off
rem PlayVice on this PC in one go (Windows): see launcher\install.ps1.
if not exist "%~dp0launcher\install.ps1" goto alone
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0launcher\install.ps1" %*
pause
exit /b
:alone
echo install.cmd is here without the rest of its folder.
echo If it came from a zip: extract the whole zip first (right-click it, "Extract All"),
echo then run install.cmd from the extracted folder.
pause
exit /b 1
