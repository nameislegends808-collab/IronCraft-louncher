@echo off
setlocal
cd /d "%~dp0"
echo IronCraft source project.
echo This computer does NOT need Rust installed to PLAY the prebuilt release.
echo A Windows executable must first be produced by the GitHub Actions workflow.
echo Open the repository on GitHub, select Actions, run "Build IronCraft for Windows",
echo then download the IronCraft-Windows-x64 artifact and extract it to D:\IronCraft.
echo.
pause
