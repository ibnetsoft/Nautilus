# 노틸러스AI Desktop

**완전 복구된 MT5 연동 거래 플랫폼** 🚀

## 📋 프로젝트 개요

노틸러스AI Desktop은 MetaTrader 5 (MT5)와 완전 연동되는 전문적인 데스크톱 거래 플랫폼입니다. Tauri + React + TypeScript + Rust로 구축되었으며, 실시간 거래 데이터, 신호 분석, 기술 분석, 경제 뉴스 등을 제공합니다.

## ✨ 주요 기능

### 🏠 대시보드
- 실시간 MT5 계정 정보 표시
- 포지션 요약 및 손익 현황
- 최신 거래 신호 미리보기

### 📡 시그널 관리
- MT5 로그 파일 실시간 모니터링
- Buy/Sell 신호 자동 감지
- 중복 신호 필터링 시스템
- 신뢰도별 신호 분류

### 📊 포지션 관리
- 실시간 오픈 포지션 2건 표시
- 현재가 및 손익 실시간 업데이트
- 진입가, SL, TP 정보

### 📋 거래내역
- CSV 파일 기반 거래 히스토리
- UTF-16 인코딩 완벽 지원
- 오픈/청산 포지션 구분 표시

### 📈 기술분석
- 6개 주요 기술 지표 (RSI, MACD, 볼린저밴드, 이동평균, 스토캐스틱, ATR)
- 실시간 가격 정보 및 변동률
- 종합 신호 및 거래 권장사항

### 📰 경제뉴스
- 실시간 경제뉴스 피드 (5개 주요 뉴스)
- 경제캘린더 (오늘 + 내일 주요 이벤트)
- 영향도별 분류 (HIGH/MED/LOW)

### ⚙️ 설정
- MT5 계정 연동 상태 확인
- 실시간 연결 상태 모니터링
- 계정 정보 새로고침

## 🛠️ 기술 스택

### Frontend
- **React 18** + **TypeScript**
- **Vite** (개발 서버)
- **CSS Grid/Flexbox** (반응형 디자인)

### Backend
- **Rust** + **Tauri**
- **Serde** (JSON 직렬화)
- **UTF-16 인코딩** 처리

### 데이터 소스
- `connection_response.json` (계정 정보)
- `positions.json` (현재 포지션)
- `trade_history.csv` (거래 내역)
- MT5 로그 파일 (거래 신호)

## 🚀 설치 및 실행

### 사전 요구사항
- **Node.js** 18+
- **Rust** 1.70+
- **MT5 터미널** 실행 및 로그인
- **Expert Advisor** 활성화

### 설치
```bash
cd NP_Signal_Desktop
npm install
```

### 개발 서버 실행
```bash
# 터미널 1 - Vite 개발 서버
npm run dev

# 터미널 2 - Tauri 앱
npx tauri dev
```

### 접속
- **웹**: http://localhost:8000
- **데스크톱 앱**: 자동 실행

## 📊 실시간 데이터 확인

### 현재 연동된 MT5 계정
```json
{
  "login": "1598558",
  "server": "Bybit-Demo",
  "balance": 10042.32,
  "equity": 10080.57,
  "profit": 38.25,
  "open_positions": 2,
  "connected": true
}
```

### 현재 포지션
- **XAUUSD+ SELL**: +$43.68 수익 (0.01 lot)
- **EURUSD+ BUY**: -$6.97 손실 (0.01 lot)

## 🔧 주요 구현 기능

### ✅ UTF-16 인코딩 처리
- Windows MT5 파일 형식 완벽 지원
- BOM 자동 감지 및 디코딩
- connection_response.json + trade_history.csv

### ✅ 실시간 업데이트 시스템
- 5초 간격 자동 데이터 갱신
- MT5 → JSON → React 상태 업데이트
- 포지션 손익 실시간 반영

### ✅ 신호 필터링 시스템
- HashSet 기반 중복 제거
- 종목-신호타입 조합 키
- 첫 번째 신호만 유지

### ✅ 반응형 디자인
- 모바일/태블릿 완벽 대응
- CSS Grid 기반 레이아웃
- 바이낸스 스타일 UI/UX

## 📁 프로젝트 구조

```
NP_Signal_Desktop/
├── src/
│   ├── App.tsx                 # 메인 React 컴포넌트 (1,486줄)
│   ├── App.css                 # 전체 스타일링 (2,976줄)
│   ├── main.tsx                # React 엔트리 포인트
│   └── index.css               # 글로벌 스타일
├── src-tauri/
│   ├── src/
│   │   ├── main.rs             # Tauri 백엔드 (2,457줄)
│   │   ├── mt5_integration.rs  # MT5 연동 로직
│   │   ├── auto_trading.rs     # 자동매매 시스템
│   │   ├── technical_analysis.rs # 기술분석 모듈
│   │   └── economic_calendar.rs # 경제캘린더 모듈
│   ├── Cargo.toml              # Rust 의존성
│   └── tauri.conf.json         # Tauri 설정
├── package.json                # Node.js 의존성
├── vite.config.ts              # Vite 설정
└── README.md                   # 프로젝트 문서
```

## 🔗 MT5 연동 경로

### 필수 파일 경로
```
C:\Users\Pc\AppData\Roaming\MetaQuotes\Terminal\Common\Files\
├── connection_response.json    # 계정 정보 (UTF-16)
├── trade_history.csv          # 거래 내역 (UTF-16)
└── shared_data\
    └── positions.json         # 현재 포지션 (UTF-8)
```

### 로그 파일 경로
```
C:\Users\Pc\AppData\Roaming\MetaQuotes\Terminal\[터미널ID]\MQL5\Logs\
└── YYYYMMDD.log              # 거래 신호 로그
```

## 🛡️ 문제 해결

### 연결 안 될 때
1. MT5 터미널 실행 상태 확인
2. EA (Expert Advisor) 활성화 확인
3. connection_response.json 파일 존재 확인
4. 설정 메뉴에서 "새로고침" 클릭

### 데이터 업데이트 안 될 때
1. MT5에서 거래 활동 수행
2. 앱 새로고침 (F5)
3. 개발 서버 재시작

## 📈 성능 지표

- **코드 라인 수**: 6,919줄 (TS: 1,486 + CSS: 2,976 + Rust: 2,457)
- **메뉴 완성도**: 7/7 (100%)
- **실시간 연동**: 3개 데이터 소스
- **업데이트 주기**: 5초
- **인코딩 지원**: UTF-16 + UTF-8

## 🎯 완료된 기능

- ✅ **실시간 MT5 연동** (3개 데이터 소스)
- ✅ **전문 거래 플랫폼 UI** (바이낸스 스타일)
- ✅ **UTF-16 인코딩 처리** (Windows MT5 호환)
- ✅ **실시간 업데이트 시스템** (5초 간격)
- ✅ **반응형 디자인** (모든 디바이스)
- ✅ **중복 신호 필터링** (고급 신호 처리)
- ✅ **경제뉴스 통합** (피드 + 캘린더)

## 📄 라이선스

이 프로젝트는 개인 사용 목적으로 개발되었습니다.

## 🤝 기여

프로젝트 개선 제안이나 버그 리포트는 언제든 환영합니다!

---

**노틸러스AI Desktop v1.0** - 완전 복구된 MT5 연동 거래 플랫폼 🎉