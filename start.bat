@echo off
title Kanban Board MVP
cd /d "%~dp0"

echo Starting Kanban Board...
echo.

:: Kill any existing processes on port 3000 and 5173
for /f "tokens=5" %%a in ('netstat -aon 2^>nul ^| findstr ":3000 "') do taskkill /f /pid %%a >nul 2>&1
for /f "tokens=5" %%a in ('netstat -aon 2^>nul ^| findstr ":5173 "') do taskkill /f /pid %%a >nul 2>&1

:: Start backend in a new window
echo [1/2] Starting backend (Rust)...
start "Kanban Backend" cmd /k "cd /d "%~dp0backend" && cargo run --release 2>&1"

:: Wait for backend to be ready
echo Waiting for backend...
:wait_backend
timeout /t 2 /nobreak >nul
curl -s http://localhost:3000/api/boards >nul 2>&1
if errorlevel 1 goto wait_backend
echo Backend is up!

:: Start frontend in a new window
echo [2/2] Starting frontend (SvelteKit)...
start "Kanban Frontend" cmd /k "cd /d "%~dp0frontend" && npm run dev 2>&1"

echo.
echo ====================================
echo  Kanban Board running!
echo  Frontend : http://localhost:5173
echo  Backend  : http://localhost:3000
echo ====================================
echo.
echo Press any key to stop all servers...
pause >nul

:: Cleanup on exit
echo Stopping servers...
for /f "tokens=5" %%a in ('netstat -aon 2^>nul ^| findstr ":3000 "') do taskkill /f /pid %%a >nul 2>&1
for /f "tokens=5" %%a in ('netstat -aon 2^>nul ^| findstr ":5173 "') do taskkill /f /pid %%a >nul 2>&1
echo Done.
