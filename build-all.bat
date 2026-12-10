@echo off
setlocal

set "build_result=1"
pushd "%~dp0forge-1.20.1" || goto directory_error
powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind TEST -Message "Running Forge build checks."
call gradlew.bat build %*
if errorlevel 1 (
    popd
    powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind FAIL -Message "Forge build failed."
    goto finish
)
popd
powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind OK -Message "Forge build completed."

pushd "%~dp0neoforge-1.21.1" || goto directory_error
powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind TEST -Message "Running NeoForge build checks."
call gradlew.bat build %*
if errorlevel 1 (
    popd
    powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind FAIL -Message "NeoForge build failed."
    goto finish
)
popd
powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind OK -Message "NeoForge build completed."

powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind TEST -Message "Running NeoForge 26.1.2 build checks."
call "%~dp0neoforge-1.21.1\gradlew.bat" -p "%~dp0neoforge-26.1.2" build %*
if errorlevel 1 (
    powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind FAIL -Message "NeoForge 26.1.2 build failed."
    goto finish
)

powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind OK -Message "All builds succeeded. JARs are in each target's build\libs directory."
set "build_result=0"
goto finish

:directory_error
powershell.exe -NoProfile -File "%~dp0build-status.ps1" -Kind FAIL -Message "Could not enter the build directory."

:finish
pause
exit /b %build_result%
