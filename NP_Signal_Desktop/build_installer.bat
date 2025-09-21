@echo off
echo NP Signal Desktop 인스톨러 빌드 시작...

:: 프로덕션 빌드
echo 프로덕션 빌드 중...
cd src-tauri
cargo tauri build

echo.
echo 빌드 완료!
echo.
echo 생성된 파일:
echo 1. 실행파일: src-tauri\target\release\np-signal-desktop.exe
echo 2. MSI 인스톨러: src-tauri\target\release\bundle\msi\*.msi
echo.
pause