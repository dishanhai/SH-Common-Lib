@echo off
setlocal

powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind TEST -Message "Running NeoForge 26.1.2 build checks."
call "%~dp0neoforge-1.21.1\gradlew.bat" -p "%~dp0neoforge-26.1.2" build %*
set "build_result=%errorlevel%"

if not "%build_result%"=="0" (
    powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind FAIL -Message "NeoForge 26.1.2 build exited with code %build_result%."
) else (
    powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind OK -Message "Build succeeded. JARs are in neoforge-26.1.2\build\libs."
)

pause
exit /b %build_result%
