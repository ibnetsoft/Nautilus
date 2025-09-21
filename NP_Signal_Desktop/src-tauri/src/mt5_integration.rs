use std::path::{Path, PathBuf};
use std::fs;
use std::io::{Read, Seek};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use chrono::Utc;
use regex::Regex;
use std::sync::{Arc, Mutex};
use rand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MT5AccountInfo {
    pub login: String,
    pub balance: f64,
    pub equity: f64,
    pub margin: f64,
    pub free_margin: f64,
    pub margin_level: f64,
    pub profit: f64,
    pub server: String,
    pub connected: bool,
    pub currency: String,
    pub leverage: f64,
    pub open_positions: i32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceData {
    pub symbol: String,
    pub timeframe: String,
    pub time: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalData {
    pub symbol: String,
    pub signal_type: String, // Buy/Sell
    pub timeframe: String,
    pub timestamp: String,
    pub price: f64,
    pub message: String,
    pub confidence: f64,
    pub source: String,
}

#[derive(Clone)]
pub struct MT5Integration {
    pub account_info: Arc<Mutex<Option<MT5AccountInfo>>>,
    pub price_data: Arc<Mutex<HashMap<String, Vec<PriceData>>>>,
    pub signals: Arc<Mutex<Vec<SignalData>>>,
    pub mt5_config: HashMap<String, serde_json::Value>,
}

impl Default for MT5Integration {
    fn default() -> Self {
        Self::new()
    }
}

impl MT5Integration {
    pub fn new() -> Self {
        let mut mt5_config = HashMap::new();

        // MT5 설정 파일에서 로드
        if let Ok(config_content) = fs::read_to_string("D:\\NP_Signal\\flask_server\\mt5_config.json") {
            if let Ok(config) = serde_json::from_str::<serde_json::Value>(&config_content) {
                if let Some(obj) = config.as_object() {
                    for (key, value) in obj {
                        mt5_config.insert(key.clone(), value.clone());
                    }
                }
            }
        }

        Self {
            account_info: Arc::new(Mutex::new(None)),
            price_data: Arc::new(Mutex::new(HashMap::new())),
            signals: Arc::new(Mutex::new(Vec::new())),
            mt5_config,
        }
    }

    pub async fn connect_mt5(&self, login: String, password: String, server: String) -> Result<String, String> {
        // 서버에 따른 올바른 MT5 터미널 경로 찾기
        let terminal_path = if server.contains("Bybit") {
            self.mt5_config.get("bybit")
                .and_then(|v| v.get("path"))
                .and_then(|p| p.as_str())
                .unwrap_or("C:\\Program Files\\Bybit MT5 Terminal\\terminal64.exe")
        } else if server.contains("Infinox") {
            self.mt5_config.get("infinox")
                .and_then(|v| v.get("path"))
                .and_then(|p| p.as_str())
                .unwrap_or("C:\\Program Files\\MetaTrader 5\\terminal64.exe")
        } else {
            return Err("지원하지 않는 서버입니다".to_string());
        };

        // MT5 터미널 존재 확인
        if !Path::new(terminal_path).exists() {
            return Err(format!("MT5 터미널을 찾을 수 없습니다: {}", terminal_path));
        }

        // 연결 정보 파일 생성 (MT5 Expert Advisor가 읽을 수 있도록)
        let connection_info = serde_json::json!({
            "login": login,
            "password": password,
            "server": server,
            "action": "connect",
            "timestamp": SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
        });

        let connection_file = if server.contains("Bybit") {
            "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\1D66438650AC158D2CF94C521FB08859\\MQL5\\Files\\connection_request.json"
        } else {
            "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Files\\connection_request.json"
        };

        if let Err(e) = fs::write(connection_file, connection_info.to_string()) {
            return Err(format!("연결 파일 작성 실패: {}", e));
        }

        // MT5에서 응답 대기
        let response_file = if server.contains("Bybit") {
            "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\1D66438650AC158D2CF94C521FB08859\\MQL5\\Files\\connection_response.json"
        } else {
            "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Files\\connection_response.json"
        };

        // 최대 10초 동안 응답 대기
        for _ in 0..100 {
            if let Ok(response_content) = fs::read_to_string(response_file) {
                if let Ok(response) = serde_json::from_str::<serde_json::Value>(&response_content) {
                    if let Some(success) = response.get("success").and_then(|v| v.as_bool()) {
                        if success {
                            // 응답에서 계좌 정보 파싱
                            let account_info = MT5AccountInfo {
                                login: login.clone(),
                                balance: response.get("balance").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                equity: response.get("equity").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                margin: response.get("margin").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                free_margin: response.get("free_margin").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                margin_level: response.get("margin_level").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                profit: response.get("profit").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                server: server.clone(),
                                connected: true,
                                currency: response.get("currency").and_then(|v| v.as_str()).unwrap_or("USD").to_string(),
                                leverage: response.get("leverage").and_then(|v| v.as_f64()).unwrap_or(100.0),
                                open_positions: response.get("open_positions").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                                message: format!("{} 서버에 연결됨", server),
                            };

                            *self.account_info.lock().unwrap() = Some(account_info);

                            // CSV 파일 및 로그 모니터링 시작
                            self.start_monitoring(&server).await;

                            return Ok("연결 성공".to_string());
                        } else {
                            let error = response.get("error").and_then(|v| v.as_str()).unwrap_or("알 수 없는 오류");
                            return Err(error.to_string());
                        }
                    }
                }
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        Err("연결 시간 초과".to_string())
    }

    // EA 파라미터에서 자동으로 연결 (입력 필요 없음)
    pub async fn auto_connect(&self) -> Result<String, String> {
        self.auto_connect_with_path(None).await
    }

    // 동적 경로를 사용한 자동 연결
    pub async fn auto_connect_with_path(&self, mt5_account_info_path: Option<&str>) -> Result<String, String> {
        // connection_response.json 파일에서 현재 연결 상태 확인
        let response_file = mt5_account_info_path.unwrap_or("C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\1D66438650AC158D2CF94C521FB08859\\MQL5\\Files\\connection_response.json");

        if Path::new(response_file).exists() {
            // MT5가 UTF-16 LE로 저장하므로 바이너리로 읽고 UTF-16 LE로 디코딩
            if let Ok(bytes) = fs::read(response_file) {
                // BOM 제거 후 UTF-16 LE 디코딩
                let content = if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
                    // BOM이 있는 경우 제거하고 디코딩
                    String::from_utf16_lossy(&bytes[2..].chunks_exact(2).map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]])).collect::<Vec<u16>>())
                } else {
                    // BOM이 없는 경우 그대로 디코딩
                    String::from_utf16_lossy(&bytes.chunks_exact(2).map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]])).collect::<Vec<u16>>())
                };

                if let Ok(response) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(success) = response.get("success") {
                        if success.as_bool() == Some(true) {
                            // 계좌 정보 업데이트
                            let account_info = MT5AccountInfo {
                                login: response.get("login").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string(),
                                balance: response.get("balance").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                equity: response.get("equity").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                margin: response.get("margin").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                free_margin: response.get("free_margin").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                margin_level: response.get("margin_level").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                profit: response.get("profit").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                server: response.get("server").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string(),
                                connected: true,
                                currency: response.get("currency").and_then(|v| v.as_str()).unwrap_or("USD").to_string(),
                                leverage: response.get("leverage").and_then(|v| v.as_f64()).unwrap_or(100.0),
                                open_positions: response.get("open_positions").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                                message: response.get("message").and_then(|v| v.as_str()).unwrap_or("자동 연결됨").to_string(),
                            };

                            *self.account_info.lock().unwrap() = Some(account_info);
                            return Ok("EA에서 자동 연결됨".to_string());
                        }
                    }
                }
            }
        }

        Err("EA가 연결되지 않았습니다. MT5에서 UnifiedNautilusAI EA를 실행해주세요.".to_string())
    }

    pub async fn start_monitoring(&self, server: &str) {
        self.start_monitoring_with_paths(server, None, None).await;
    }

    pub async fn start_monitoring_with_paths(&self, _server: &str, chart_data_csv_path: Option<&str>, signal_logs_path: Option<&str>) {
        println!("🔥 start_monitoring 함수가 호출되었습니다!");

        // 터미널 모니터링 경로 설정 (동적 경로 또는 기본값)
        let bybit_csv_path = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\CABF08FFC624AD14FCEA56D62169A3E3\\MQL5\\Files\\ChartDatasender\\csv";
        let infinox_csv_path = chart_data_csv_path.unwrap_or("C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Files\\ChartDatasender\\csv");
        // Infinox 터미널 로그만 모니터링
        let infinox_log_path = signal_logs_path.unwrap_or("C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Logs");

        // Arc 참조 복제 (백그라운드 작업용)
        let price_data = Arc::clone(&self.price_data);
        let signals = Arc::clone(&self.signals);

        // Bybit CSV 모니터링 시작 (Forex)
        let bybit_csv_path_clone = bybit_csv_path.to_string();
        let price_data_clone1 = Arc::clone(&price_data);
        tokio::spawn(async move {
            Self::monitor_csv_files_simple(bybit_csv_path_clone, price_data_clone1).await;
        });

        // Infinox CSV 모니터링 시작 (Crypto + Additional)
        let infinox_csv_path_clone = infinox_csv_path.to_string();
        let price_data_clone2 = Arc::clone(&price_data);
        tokio::spawn(async move {
            Self::monitor_csv_files_simple(infinox_csv_path_clone, price_data_clone2).await;
        });

        // 신호 파싱 테스트
        println!("🧪 신호 파싱 테스트 시작");
        let test_lines = vec![
            "MR 0 18:11:00.146 Gold Stuff mt5 (XAUUSD,M1) Alert: XAUUSD Gold stuff M1 signal Buy",
            "FH 0 18:20:00.262 Gold Stuff mt5 (BTCUSD,M1) Alert: BTCUSD Gold stuff M1 signal Buy"
        ];

        for line in &test_lines {
            if let Some(signal) = Self::parse_signal_from_log(line) {
                println!("✅ 테스트 신호 파싱 성공: {} - {}", signal.symbol, signal.signal_type);
            } else {
                println!("❌ 테스트 신호 파싱 실패: {}", line);
            }
        }

        // 실제 로그에서만 신호를 감지하고 가짜 테스트 신호는 생성하지 않음
        println!("📡 실제 MT5 로그 신호만 모니터링 시작");

        // Infinox 로그 모니터링만 시작 (신호용)
        let infinox_log_path_clone = infinox_log_path.to_string();
        let signals_clone = Arc::clone(&signals);
        tokio::spawn(async move {
            println!("🔍 신호 모니터링 시작: {}", infinox_log_path_clone);
            Self::monitor_log_files_simple(infinox_log_path_clone, signals_clone).await;
        });
    }

    // 간단한 CSV 파일 모니터링 (파일 시스템 이벤트 대신 주기적 체크)
    async fn monitor_csv_files_simple(csv_path: String, price_data: Arc<Mutex<HashMap<String, Vec<PriceData>>>>) {
        let mut last_check = std::time::SystemTime::now();

        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

            if let Ok(entries) = fs::read_dir(&csv_path) {
                for entry in entries.flatten() {
                    if let Some(extension) = entry.path().extension() {
                        if extension == "csv" {
                            if let Ok(metadata) = entry.metadata() {
                                if let Ok(modified) = metadata.modified() {
                                    if modified > last_check {
                                        Self::process_csv_file(&entry.path(), &price_data).await;
                                    }
                                }
                            }
                        }
                    }
                }
            }

            last_check = std::time::SystemTime::now();
        }
    }

    async fn process_csv_file(file_path: &Path, price_data: &Arc<Mutex<HashMap<String, Vec<PriceData>>>>) {
        if let Ok(content) = fs::read_to_string(file_path) {
            let mut reader = csv::Reader::from_reader(content.as_bytes());

            let file_name = file_path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string();

            // 중요한 타임프레임만 필터링
            let important_timeframes = ["H1", "H4", "D1"];
            let is_important = important_timeframes.iter().any(|&tf| file_name.contains(tf));

            if !is_important {
                return;
            }

            for result in reader.records() {
                if let Ok(record) = result {
                    if record.len() >= 6 {
                        let price_entry = PriceData {
                            symbol: file_name.clone(),
                            timeframe: Self::extract_timeframe(&file_name),
                            time: record[0].to_string(),
                            open: record[1].parse().unwrap_or(0.0),
                            high: record[2].parse().unwrap_or(0.0),
                            low: record[3].parse().unwrap_or(0.0),
                            close: record[4].parse().unwrap_or(0.0),
                            volume: record[5].parse().unwrap_or(0),
                        };

                        let mut data = price_data.lock().unwrap();
                        data.entry(file_name.clone())
                            .or_insert_with(Vec::new)
                            .push(price_entry);

                        // 마지막 1000개 항목만 유지
                        if let Some(entries) = data.get_mut(&file_name) {
                            if entries.len() > 1000 {
                                entries.drain(0..entries.len() - 1000);
                            }
                        }
                    }
                }
            }
        }
    }

    // 최적화된 로그 파일 모니터링 - 최신 파일만 감시
    async fn monitor_log_files_simple(log_path: String, signals: Arc<Mutex<Vec<SignalData>>>) {
        let mut last_signals: HashMap<String, std::time::Instant> = HashMap::new(); // 중복 신호 필터링용
        let mut last_file_size: HashMap<String, u64> = HashMap::new(); // 파일 크기 추적

        println!("📂 로그 모니터링 시작 (최신 파일만): {}", log_path);

        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

            // 1. 최신 날짜의 로그 파일만 찾기
            if let Some(latest_log_file) = Self::find_latest_log_file(&log_path).await {
                let file_name = latest_log_file.file_name().unwrap_or_default().to_string_lossy().to_string();

                // 2. 파일 크기 변화 확인 (새로운 내용이 추가되었는지)
                if let Ok(metadata) = fs::metadata(&latest_log_file) {
                    let current_size = metadata.len();
                    let previous_size = last_file_size.get(&file_name).copied().unwrap_or(0);

                    if current_size > previous_size {
                        println!("📝 새로운 로그 감지: {} ({}→{} bytes)", file_name, previous_size, current_size);

                        // 3. 파일 끝부분만 읽어서 새로운 내용만 처리
                        Self::process_log_file_tail(&latest_log_file, previous_size, &signals, &mut last_signals).await;
                        last_file_size.insert(file_name, current_size);
                    }
                }
            } else {
                println!("⚠️ 로그 파일이 없습니다: {}", log_path);
            }
        }
    }

    // 최신 날짜의 로그 파일 찾기
    async fn find_latest_log_file(log_path: &str) -> Option<PathBuf> {
        if let Ok(entries) = fs::read_dir(log_path) {
            let mut latest_file: Option<(PathBuf, std::time::SystemTime)> = None;

            for entry in entries.flatten() {
                if let Some(extension) = entry.path().extension() {
                    if extension == "log" {
                        if let Ok(metadata) = entry.metadata() {
                            if let Ok(modified) = metadata.modified() {
                                if let Some((_, latest_time)) = &latest_file {
                                    if modified > *latest_time {
                                        latest_file = Some((entry.path(), modified));
                                    }
                                } else {
                                    latest_file = Some((entry.path(), modified));
                                }
                            }
                        }
                    }
                }
            }

            latest_file.map(|(path, _)| path)
        } else {
            None
        }
    }

    // 파일 끝부분만 읽어서 새로운 내용만 처리 (최적화)
    async fn process_log_file_tail(file_path: &Path, previous_size: u64, signals: &Arc<Mutex<Vec<SignalData>>>, last_signals: &mut HashMap<String, std::time::Instant>) {
        if let Ok(mut file) = fs::File::open(file_path) {
            // 파일 끝부분만 읽기 (새로운 내용만)
            if let Err(_) = file.seek(std::io::SeekFrom::Start(previous_size)) {
                return;
            }

            let mut buffer = Vec::new();
            if let Err(_) = file.read_to_end(&mut buffer) {
                return;
            }

            // UTF-16 디코딩
            let content = if buffer.len() >= 2 && buffer[0] == 0xFF && buffer[1] == 0xFE {
                // UTF-16 LE BOM 처리
                let utf16_bytes: Vec<u16> = buffer[2..].chunks(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk.get(1).copied().unwrap_or(0)]))
                    .collect();
                String::from_utf16_lossy(&utf16_bytes)
            } else if buffer.len() % 2 == 0 && buffer.iter().enumerate().any(|(i, &b)| i % 2 == 1 && b == 0) {
                // UTF-16 LE로 추정
                let utf16_bytes: Vec<u16> = buffer.chunks(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk.get(1).copied().unwrap_or(0)]))
                    .collect();
                String::from_utf16_lossy(&utf16_bytes)
            } else {
                String::from_utf8_lossy(&buffer).to_string()
            };

            // 새로운 라인들만 처리
            Self::process_new_lines(&content, signals, last_signals).await;
        }
    }

    // 새로운 라인들을 처리하고 신호 감지
    async fn process_new_lines(content: &str, signals: &Arc<Mutex<Vec<SignalData>>>, last_signals: &mut HashMap<String, std::time::Instant>) {
        let lines: Vec<&str> = content.lines().collect();

        for line in lines {
            if line.trim().is_empty() {
                continue;
            }

            // Alert 라인 감지 - 모든 라인을 로그에 출력해보기 (디버깅용)
            if line.contains("Gold Stuff mt5") && line.contains("Alert") {
                println!("🔥 새로운 Alert 감지: {}", line);

                // 신호 파싱 및 중복 체크
                if let Some(signal) = Self::parse_signal_from_log(line) {
                    let signal_key = format!("{}-{}", signal.symbol, signal.signal_type);
                    let now = std::time::Instant::now();

                    // 50초 내 같은 신호 무시
                    if let Some(last_time) = last_signals.get(&signal_key) {
                        if now.duration_since(*last_time).as_secs() < 50 {
                            println!("⏰ 중복 신호 무시: {} ({}초 전 발생)", signal_key, now.duration_since(*last_time).as_secs());
                            continue;
                        }
                    }

                    // 새로운 신호 추가
                    last_signals.insert(signal_key.clone(), now);

                    let mut signals_guard = signals.lock().unwrap();
                    signals_guard.push(signal.clone());

                    // 최대 100개 신호만 보관
                    let current_len = signals_guard.len();
                    if current_len > 100 {
                        signals_guard.drain(0..current_len - 100);
                    }

                    println!("✅ 새로운 거래 신호 추가: {} {} {}", signal.symbol, signal.signal_type, signal.price);
                }
            }
        }
    }

    // MT5에서 가격 히스토리 데이터를 가져오는 함수
    pub async fn get_price_history(&self, symbol: &str, timeframe: &str, count: usize) -> Result<Vec<PriceData>, Box<dyn std::error::Error>> {
        self.get_price_history_with_path(symbol, timeframe, count, None).await
    }

    pub async fn get_price_history_with_path(&self, symbol: &str, timeframe: &str, count: usize, chart_data_csv_path: Option<&str>) -> Result<Vec<PriceData>, Box<dyn std::error::Error>> {
        println!("📊 {} {} 가격 데이터 요청 중 ({}개)", symbol, timeframe, count);

        // 실제 MT5 데이터 파일에서 가격 정보를 읽어오는 로직
        // CSV 파일이나 공유 데이터에서 가격 정보 추출
        let base_path = chart_data_csv_path.unwrap_or(r"C:\Users\Pc\AppData\Roaming\MetaQuotes\Terminal\9DE44EFC77A6A3ABBD348AFCCFB49D70\MQL5\Files\ChartDatasender\csv");
        let csv_filename = format!("{}_{}.csv", symbol, timeframe);
        let csv_path = format!("{}\\{}", base_path, csv_filename);

        let mut price_data = Vec::new();

        // CSV 파일에서 가격 데이터 읽기 시도
        if let Ok(content) = std::fs::read_to_string(csv_path) {
            let lines: Vec<&str> = content.lines().collect();

            // 헤더 제외하고 최신 데이터부터 처리
            for line in lines.iter().rev().take(count) {
                if let Some(price) = self.parse_price_line(line) {
                    price_data.push(price);
                }
            }

            // 시간 순서로 정렬 (오래된 것부터)
            price_data.reverse();
        }

        // CSV 파일이 없거나 데이터가 부족한 경우 모의 데이터 생성
        if price_data.len() < count / 2 {
            println!("📈 {} 모의 가격 데이터 생성 중...", symbol);
            price_data = self.generate_mock_price_data(symbol, count);
        }

        println!("✅ {} 가격 데이터 준비 완료: {}개", symbol, price_data.len());
        Ok(price_data)
    }

    // CSV 라인을 파싱하여 PriceData로 변환
    fn parse_price_line(&self, line: &str) -> Option<PriceData> {
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() >= 5 {
            // CSV 형식: DateTime,Open,High,Low,Close,Volume
            if let (Ok(open), Ok(high), Ok(low), Ok(close)) = (
                parts[1].parse::<f64>(),
                parts[2].parse::<f64>(),
                parts[3].parse::<f64>(),
                parts[4].parse::<f64>()
            ) {
                return Some(PriceData {
                    time: parts[0].to_string(),
                    open,
                    high,
                    low,
                    close,
                    volume: parts.get(5).and_then(|v| v.parse().ok()).unwrap_or(0),
                    symbol: "UNKNOWN".to_string(), // 나중에 실제 심볼로 수정 필요
                    timeframe: "H1".to_string(),   // 기본 타임프레임
                });
            }
        }
        None
    }

    // 모의 가격 데이터 생성 (CSV 파일이 없을 때 사용)
    fn generate_mock_price_data(&self, symbol: &str, count: usize) -> Vec<PriceData> {
        let mut price_data: Vec<PriceData> = Vec::new();
        let base_price = match symbol {
            "XAUUSD" => 2650.0, // 금 기준가
            "BTCUSD" => 95000.0, // 비트코인 기준가
            _ => 1.0000, // 기타 통화쌍
        };

        let mut current_price = base_price;
        let volatility = base_price * 0.001; // 0.1% 변동성

        for i in 0..count {
            // 간단한 랜덤 워크 시뮬레이션
            let change = (rand::random::<f64>() - 0.5) * volatility;
            current_price += change;

            let high = current_price + (rand::random::<f64>() * volatility * 0.5);
            let low = current_price - (rand::random::<f64>() * volatility * 0.5);
            let open = if i == 0 { current_price } else { price_data[i-1].close };

            price_data.push(PriceData {
                time: format!("2024-09-18 {:02}:00:00", i % 24),
                open,
                high: high.max(current_price).max(open),
                low: low.min(current_price).min(open),
                close: current_price,
                volume: (1000.0 + rand::random::<f64>() * 5000.0) as i64,
                symbol: symbol.to_string(),
                timeframe: "H1".to_string(),
            });
        }

        price_data
    }

    // 초기 로그 파일 처리 (첫 실행시만 사용, 디버깅 목적)
    async fn process_log_file(file_path: &Path, _signals: &Arc<Mutex<Vec<SignalData>>>, _last_signals: &mut HashMap<String, std::time::Instant>) {
        // 이 함수는 디버깅 및 초기 설정용으로만 사용
        // 실제 모니터링에서는 process_log_file_tail을 사용
        println!("🔧 초기 로그 파일 분석: {:?}", file_path.file_name().unwrap_or_default());

        // 파일 크기만 확인하고 처리하지 않음 (최적화)
        if let Ok(metadata) = fs::metadata(file_path) {
            println!("📏 파일 크기: {} bytes", metadata.len());
        }
    }

    fn parse_signal_from_log(line: &str) -> Option<SignalData> {
        // 실제 MT5 로그 형식에 맞는 패턴: "Alert: BTCUSD Gold stuff M1 signal Sell"
        println!("🔍 신호 파싱 시도: {}", line);

        // Gold Stuff mt5 로그 형식에 최적화된 패턴들
        let patterns = vec![
            // Gold Stuff mt5 패턴: "Alert: SYMBOL ... signal Buy/Sell"
            r"Alert:\s*([A-Z]{6}|[A-Z]{3}USD|USD[A-Z]{3}|XAUUSD|BTCUSD|ETHUSD)\s+.*?signal\s+(Buy|Sell|BUY|SELL)",
            // 심볼이 괄호 안에 있는 경우: "(BTCUSD,M1)"
            r"Gold Stuff mt5 \(([A-Z]{6}|[A-Z]{3}USD|USD[A-Z]{3}|XAUUSD|BTCUSD|ETHUSD),\w+\)\s+Alert:.*?(Buy|Sell|BUY|SELL)",
            // 일반적인 Alert 패턴
            r"Alert:?\s*([A-Z]{6}|[A-Z]{3}USD|USD[A-Z]{3}|XAUUSD|BTCUSD|ETHUSD).*?signal.*?(Buy|Sell|BUY|SELL)",
            // 라인 끝에 Buy/Sell이 있는 경우
            r".*?([A-Z]{6}|[A-Z]{3}USD|USD[A-Z]{3}|XAUUSD|BTCUSD|ETHUSD).*?(Buy|Sell|BUY|SELL)\s*$",
            // 더 유연한 패턴
            r"(?i).*?Alert.*?([A-Z]{6}|[A-Z]{3}USD|USD[A-Z]{3}|XAUUSD|BTCUSD|ETHUSD).*?(Buy|Sell|BUY|SELL)",
        ];

        for (i, pattern) in patterns.iter().enumerate() {
            if let Ok(re) = Regex::new(pattern) {
                if let Some(captures) = re.captures(line) {
                    let symbol = captures.get(1)?.as_str().to_uppercase();
                    let signal_str = captures.get(2)?.as_str();

                    // 신호 타입 정규화
                    let signal_type = match signal_str.to_lowercase().as_str() {
                        "buy" | "매수" => "Buy".to_string(),
                        "sell" | "매도" => "Sell".to_string(),
                        _ => signal_str.to_string(),
                    };

                    // 타임프레임 추출 (괄호 안의 정보나 로그에서 찾기)
                    let timeframe = if line.contains(",M1)") || line.contains("M1") {
                        "M1".to_string()
                    } else if line.contains(",M5)") || line.contains("M5") {
                        "M5".to_string()
                    } else if line.contains(",M15)") || line.contains("M15") {
                        "M15".to_string()
                    } else if line.contains(",H1)") || line.contains("H1") {
                        "H1".to_string()
                    } else if line.contains(",H4)") || line.contains("H4") {
                        "H4".to_string()
                    } else {
                        "M1".to_string() // 기본값
                    };

                    println!("✅ 신호 파싱 성공 (패턴 {}): {} {} {}", i+1, symbol, signal_type, timeframe);

                    return Some(SignalData {
                        symbol,
                        signal_type,
                        timeframe,
                        timestamp: Utc::now().to_rfc3339(),
                        price: 0.0,
                        message: line.to_string(),
                        confidence: 0.8,
                        source: "MT5 Log".to_string(),
                    });
                }
            }
        }

        println!("❌ 신호 파싱 실패: {}", line);
        None
    }

    fn extract_timeframe(filename: &str) -> String {
        if filename.contains("H1") {
            "H1".to_string()
        } else if filename.contains("H4") {
            "H4".to_string()
        } else if filename.contains("D1") {
            "D1".to_string()
        } else {
            "M1".to_string()
        }
    }

    pub fn get_account_info(&self) -> Option<MT5AccountInfo> {
        self.account_info.lock().unwrap().clone()
    }

    pub fn get_price_data(&self) -> HashMap<String, Vec<PriceData>> {
        self.price_data.lock().unwrap().clone()
    }

    pub fn get_signals(&self) -> Vec<SignalData> {
        self.signals.lock().unwrap().clone()
    }

    pub fn clear_signals(&self) {
        println!("🧹 모든 신호 클리어");
        self.signals.lock().unwrap().clear();
    }
}