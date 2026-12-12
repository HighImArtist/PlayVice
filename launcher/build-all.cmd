@echo off
rem Builds PlayVice and the forks it always has into one package folder (see build-all.ps1).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-all.ps1" %*
pause
