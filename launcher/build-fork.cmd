@echo off
rem Builds one fork from its source (see build-fork.ps1).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-fork.ps1" %*
pause
