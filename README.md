# NP Signal Trading System

## 🚀 개요
NP Signal은 MT5 트레이딩 플랫폼과 연동되는 AI 기반 자동 트레이딩 시스템입니다.
- **Infinox MT5**: 신호 생성 및 모니터링
- **Bybit MT5**: 실제 거래 실행
- **듀얼 브로커 연동**: 한 계정에서 신호를 받아 다른 계정에서 거래

## 📁 프로젝트 구조
```
NP_Signal/
├── NP_signal_desktop/                      # Tauri 데스크톱 애플리케이션
│   ├── src/                               # React 프론트엔드
│   ├── src-tauri/                         # Rust 백엔드
│   └── target/release/                    # 빌드된 실행파일
│       └── NP Signal Desktop.exe          # 메인 데스크톱 앱
├── flask_server/                          # Flask 웹 서버
│   ├── app.py                            # 메인 Flask 앱 (완전한 UI + MT5 연동)
│   ├── mt5_manager.py                    # Bybit MT5 관리 (거래용)
│   ├── infinox_signal_handler.py         # Infinox MT5 신호 모니터링
│   └── requirements.txt                  # Python 의존성
└── start_trading_system.bat              # 시스템 시작 스크립트
```

## ✅ 완료된 작업

### 1. **Tauri 데스크톱 애플리케이션 빌드 완료** ✅
   - 실행 파일: `NP_signal_desktop\src-tauri\target\release\NP Signal Desktop.exe`
   - 시스템 트레이 기능 구현
   - Flask 서버 연동 준비 완료

### 2. **완전한 Flask 웹 서버 구축** ✅
   - 계정 설정 UI (Bybit + Infinox 계정 정보 입력/저장)
   - 실시간 대시보드 (계정 정보, 포지션, 거래 내역)
   - MT5 연결 상태 모니터링
   - 탭 기반 인터페이스 (대시보드, 계정 설정, 포지션, 거래 내역)

### 3. **듀얼 MT5 브로커 연동 완료** ✅
   - **Bybit MT5**: 실제 거래 실행 (주문, 포지션 관리, 계정 정보)
   - **Infinox MT5**: 신호 모니터링 (별도 프로세스)
   - 자동 신호 처리 (Infinox → Flask → Bybit)

### 4. **자동 트레이딩 시스템** ✅
   - 포지션 변경 감지 (신규 오픈/종료)
   - 실시간 신호 전송 (HTTP API)
   - 자동 거래 실행 (신호 기반)

## 🔧 설치 및 실행

### 필수 요구사항
- Python 3.11+
- MetaTrader 5 (Bybit + Infinox 터미널 설치)
- 각 브로커의 계정 정보

### 간편 실행
```bash
# 프로젝트 루트에서 실행
start_trading_system.bat
```
이 스크립트는 자동으로:
1. Flask 서버 시작 (http://localhost:5000)
2. Infinox 신호 모니터링 시작
3. 웹 브라우저에서 대시보드 열기

### 수동 실행
```bash
# 1. Flask 서버 시작
cd flask_server
python app.py

# 2. Infinox 신호 모니터링 시작 (별도 터미널)
cd flask_server
python infinox_signal_handler.py

# 3. 데스크톱 애플리케이션 (선택사항)
cd NP_signal_desktop\src-tauri\target\release
"NP Signal Desktop.exe"
```

## 📊 주요 기능

### 🎯 **완전한 웹 대시보드**
- **계정 설정**: Bybit/Infinox MT5 계정 정보 입력 및 저장
- **실시간 모니터링**: 연결 상태, 계정 정보, 잔고, 손익
- **포지션 관리**: 현재 포지션 조회 및 수동 종료
- **거래 내역**: 최근 7일 거래 기록 조회

### 🔄 **듀얼 브로커 자동 거래**
- **신호 감지**: Infinox MT5에서 포지션 변경 실시간 감지
- **자동 실행**: Infinox 신호 → Bybit 자동 거래
- **심볼/볼륨/SL/TP**: 완전한 거래 파라미터 복사

### 🖥️ **데스크톱 애플리케이션**
- **시스템 트레이**: 백그라운드 실행
- **Flask 연동**: 웹 대시보드 접근

## 🌐 API 엔드포인트

### 기본 엔드포인트
- `GET /` - 웹 대시보드 (완전한 UI)
- `GET /health` - 서버 상태 확인
- `GET /api/status` - MT5 연결 상태 및 계정 정보

### 계정 관리
- `POST /api/save_bybit_account` - Bybit 계정 정보 저장
- `POST /api/save_infinox_account` - Infinox 계정 정보 저장
- `GET /api/connect_mt5` - MT5 연결 시도

### 거래 관리
- `GET /api/positions` - 현재 포지션 조회
- `GET /api/history` - 거래 내역 조회
- `POST /api/close_position/<ticket>` - 특정 포지션 종료
- `POST /api/place_order` - 수동 주문 실행

### 자동 거래
- `GET /api/start_trading` - 자동 트레이딩 시작
- `GET /api/stop_trading` - 자동 트레이딩 중지
- `POST /api/process_signal` - Infinox 신호 처리 (내부 API)

## 🔧 시스템 설정

### 1. MT5 계정 설정
1. 웹 대시보드 접속: http://localhost:5000
2. "계정 설정" 탭 클릭
3. Bybit MT5 계정 정보 입력 및 저장
4. Infinox MT5 계정 정보 입력 및 저장

### 2. 연결 테스트
1. "대시보드" 탭에서 "MT5 연결" 버튼 클릭
2. Bybit 연결 상태 확인
3. 계정 정보 (잔고, 자산, 마진) 확인

### 3. 신호 모니터링 시작
- `infinox_signal_handler.py` 실행하여 Infinox MT5 모니터링 시작

## 📝 사용 방법

### 실제 거래 시나리오
1. **Infinox MT5**에서 수동으로 포지션 오픈
2. **시스템이 자동으로 감지**하여 신호 생성
3. **Bybit MT5**에서 동일한 거래 자동 실행
4. **Infinox MT5**에서 포지션 종료시 **Bybit**에서도 자동 종료

### 수동 제어
- 웹 대시보드에서 개별 포지션 수동 종료 가능
- 거래 내역 실시간 조회
- 시스템 상태 모니터링

## 🛠 기술 스택
- **Frontend**: React, TypeScript, Vite
- **Desktop**: Tauri (Rust + WebView)
- **Backend**: Flask (Python)
- **Trading**: MetaTrader5 Python API
- **Communication**: HTTP REST API
- **Data Storage**: JSON configuration files

## ⚠️ 중요 사항
- **두 개의 MT5 터미널**이 필요합니다 (Bybit + Infinox)
- **별도 프로세스**로 실행되므로 CPU 사용량 고려
- **실제 거래**시 충분한 테스트 후 사용
- **계정 정보**는 로컬 JSON 파일에 저장 (암호화 권장)

## 📞 문의
NP Signal 팀에 문의사항이 있으시면 이슈를 생성해주세요.