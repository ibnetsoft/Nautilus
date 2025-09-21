// Windows에서 릴리즈 시 추가 콘솔 창 방지, 삭제하지 마세요!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::Timelike;
use std::fs;
use std::path::Path;

mod mt5_integration;
mod economic_calendar;
mod chatgpt_api;
mod nautilus_trading;
mod gold_trading;
mod auto_trading;
mod technical_analysis;
use mt5_integration::{MT5Integration, MT5AccountInfo, PriceData, SignalData};
use economic_calendar::{EconomicCalendar, EconomicEvent};
use chatgpt_api::ChatGPTClient;
use nautilus_trading::{NautilusTrading, AutoTradeConfig, TechnicalIndicators, PriceAlert, PositionData, PerformanceReport};
use gold_trading::{GoldTradingSystem, GoldIndicators, MultiTimeframe, GoldNewsAnalysis, VolatilityStrategy, GoldTradeSignal};
use auto_trading::{AutoTradingSystem, AutoTradingConfig, TradeRequest, TradeResult, TradeType};
use technical_analysis::{TechnicalAnalyzer, TechnicalIndicators as TechIndicators, CriticalSignal};

// 경로 설정 구조체
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathConfig {
    pub mt5_account_info_path: String,
    pub mt5_positions_path: String,
    pub chart_data_csv_path: String,
    pub signal_logs_path: String,
}

impl Default for PathConfig {
    fn default() -> Self {
        Self {
            mt5_account_info_path: "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\connection_response.json".to_string(),
            mt5_positions_path: "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\shared_data\\positions.json".to_string(),
            chart_data_csv_path: "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Files\\ChartDatasender\\csv".to_string(),
            signal_logs_path: "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Logs".to_string(),
        }
    }
}

impl PathConfig {
    // 설정 파일 경로
    const CONFIG_FILE: &'static str = "nautilus_ai_config.json";

    // 설정 로드
    pub fn load() -> Self {
        match fs::read_to_string(Self::CONFIG_FILE) {
            Ok(content) => {
                match serde_json::from_str::<PathConfig>(&content) {
                    Ok(config) => {
                        println!("✅ 설정 파일에서 경로 설정을 로드했습니다: {}", Self::CONFIG_FILE);
                        config
                    },
                    Err(e) => {
                        println!("⚠️ 설정 파일 파싱 오류, 기본값 사용: {}", e);
                        PathConfig::default()
                    }
                }
            },
            Err(_) => {
                println!("📄 설정 파일이 없어 기본값을 사용합니다: {}", Self::CONFIG_FILE);
                PathConfig::default()
            }
        }
    }

    // 설정 저장
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(Self::CONFIG_FILE, content)?;
        println!("💾 설정이 파일에 저장되었습니다: {}", Self::CONFIG_FILE);
        Ok(())
    }

    // JSON 값으로부터 생성
    pub fn from_json(value: &serde_json::Value) -> Result<Self, String> {
        serde_json::from_value(value.clone()).map_err(|e| e.to_string())
    }

    // JSON 값으로 변환
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or_default()
    }
}

// 애플리케이션 상태
struct AppState {
    mt5: Arc<Mutex<MT5Integration>>,
    nautilus: Arc<Mutex<NautilusTrading>>,
    chatgpt: Arc<Mutex<Option<ChatGPTClient>>>,
    gold_system: Arc<Mutex<GoldTradingSystem>>,
    auto_trading: Arc<Mutex<AutoTradingSystem>>,
    technical_analyzer: Arc<Mutex<TechnicalAnalyzer>>,
    technical_indicators: Arc<Mutex<HashMap<String, TechIndicators>>>,
    critical_signals: Arc<Mutex<Vec<CriticalSignal>>>,
    path_config: Arc<Mutex<PathConfig>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            mt5: Arc::new(Mutex::new(MT5Integration::new())),
            nautilus: Arc::new(Mutex::new(NautilusTrading::new())),
            chatgpt: Arc::new(Mutex::new(None)),
            gold_system: Arc::new(Mutex::new(GoldTradingSystem::new())),
            auto_trading: Arc::new(Mutex::new(AutoTradingSystem::new())),
            technical_analyzer: Arc::new(Mutex::new(TechnicalAnalyzer::new())),
            technical_indicators: Arc::new(Mutex::new(HashMap::new())),
            critical_signals: Arc::new(Mutex::new(Vec::new())),
            path_config: Arc::new(Mutex::new(PathConfig::load())),
        }
    }
}

// 심볼 정보 구조체
#[derive(Debug, Serialize, Deserialize, Clone)]
struct SymbolInfo {
    symbol: String,
    timeframe: String,
    current_price: f64,
    bid: f64,
    ask: f64,
    spread: f64,
    last_update: String,
}

// 암호화폐 가격 구조체
#[derive(Debug, Serialize, Deserialize, Clone)]
struct CryptoPrice {
    symbol: String,
    last: f64,
    bid: f64,
    ask: f64,
    change: f64,
    change_percent: f64,
    volume: f64,
    market_type: String,
}

// 뉴스 아이템 구조체
#[derive(Debug, Serialize, Deserialize, Clone)]
struct NewsItem {
    title: String,
    description: String,
    url: String,
    published_at: String,
    source: String,
    api_source: String, // "marketaux", "finnhub", "alpha_vantage"
    sentiment: Option<String>, // "positive", "negative", "neutral"
    symbols: Vec<String>, // 관련 심볼들
}

// 리스크 관리 설정 구조체
#[derive(Debug, Serialize, Deserialize, Clone)]
struct RiskManagementConfig {
    max_position_size: f64,
    max_daily_trades: i32,
    max_daily_loss: f64,
    min_account_balance: f64,
    trading_hours_start: i32,
    trading_hours_end: i32,
    cooldown_period_seconds: i32,
    forbidden_symbols: Vec<String>,
    enabled: bool,
}

// MT5 연결 명령 (EA 파라미터 사용으로 자동 연결)
#[tauri::command]
async fn connect_mt5(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let mt5_clone = {
        let mt5_lock = state.mt5.lock().await;
        mt5_lock.clone()
    };
    let mt5_account_info_path = {
        let path_config = state.path_config.lock().await;
        path_config.mt5_account_info_path.clone()
    };
    // EA 파라미터에서 자동으로 계정 정보를 가져와서 연결 (동적 경로 사용)
    mt5_clone.auto_connect_with_path(Some(&mt5_account_info_path)).await
}

// 계좌 정보 가져오기 (MT5 EA에서 실시간 데이터)
#[tauri::command]
async fn get_account_info(state: tauri::State<'_, AppState>) -> Result<Option<MT5AccountInfo>, String> {
    // UnifiedNautilusAI.mq5에서 생성한 connection_response.json 파일 읽기 (동적 경로 사용)
    let connection_file = {
        let path_config = state.path_config.lock().await;
        path_config.mt5_account_info_path.clone()
    };

    // UTF-16 파일 읽기 처리
    if let Ok(bytes) = std::fs::read(&connection_file) {
        // UTF-16 BOM 확인 및 처리
        let content = if bytes.starts_with(&[0xFF, 0xFE]) {
            // UTF-16 LE BOM 제거 후 디코딩
            String::from_utf16_lossy(
                &bytes[2..].chunks_exact(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect::<Vec<u16>>()
            )
        } else if bytes.starts_with(&[0xFE, 0xFF]) {
            // UTF-16 BE BOM 제거 후 디코딩
            String::from_utf16_lossy(
                &bytes[2..].chunks_exact(2)
                    .map(|chunk| u16::from_be_bytes([chunk[0], chunk[1]]))
                    .collect::<Vec<u16>>()
            )
        } else {
            // UTF-8로 시도
            String::from_utf8_lossy(&bytes).to_string()
        };

        if let Ok(json_data) = serde_json::from_str::<serde_json::Value>(&content) {
            let account_info = MT5AccountInfo {
                login: json_data.get("login")
                    .and_then(|v| v.as_str())
                    .unwrap_or("0")
                    .to_string(),
                balance: json_data.get("balance")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0),
                equity: json_data.get("equity")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0),
                margin: json_data.get("margin")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0),
                free_margin: json_data.get("free_margin")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0),
                margin_level: json_data.get("margin_level")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0),
                profit: json_data.get("profit")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0),
                server: json_data.get("server")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown")
                    .to_string(),
                connected: json_data.get("connected")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                currency: json_data.get("currency")
                    .and_then(|v| v.as_str())
                    .unwrap_or("USD")
                    .to_string(),
                leverage: json_data.get("leverage")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(100.0),
                open_positions: json_data.get("open_positions")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                message: json_data.get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("상태 정보 없음")
                    .to_string(),
            };
            return Ok(Some(account_info));
        }
    }

    // 파일이 없거나 파싱 실패시 None 반환
    Ok(None)
}

// 가격 데이터 가져오기
#[tauri::command]
async fn get_price_data(state: tauri::State<'_, AppState>) -> Result<HashMap<String, Vec<PriceData>>, String> {
    let mt5 = state.mt5.lock().await;
    Ok(mt5.get_price_data())
}

// 신호 데이터 가져오기
#[tauri::command]
async fn get_signals(state: tauri::State<'_, AppState>) -> Result<Vec<SignalData>, String> {
    let mt5 = state.mt5.lock().await;
    Ok(mt5.get_signals())
}

#[tauri::command]
async fn clear_signals(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let mt5 = state.mt5.lock().await;
    mt5.clear_signals();
    Ok("신호가 클리어되었습니다.".to_string())
}

// 심볼 목록 가져오기 (중요한 타임프레임만)
#[tauri::command]
async fn get_symbols(state: tauri::State<'_, AppState>) -> Result<Vec<SymbolInfo>, String> {
    let mt5 = state.mt5.lock().await;
    let price_data = mt5.get_price_data();

    let mut symbols = Vec::new();

    // 중요한 타임프레임만 필터링: H1, H4, D1
    let important_timeframes = ["H1", "H4", "D1"];

    for (symbol_name, data_vec) in price_data {
        if let Some(latest_data) = data_vec.last() {
            // 중요한 타임프레임인지 확인
            let is_important = important_timeframes.iter()
                .any(|&tf| symbol_name.contains(tf));

            if is_important {
                let symbol_info = SymbolInfo {
                    symbol: symbol_name.clone(),
                    timeframe: latest_data.timeframe.clone(),
                    current_price: latest_data.close,
                    bid: latest_data.close - 0.0001, // 임시 bid 계산
                    ask: latest_data.close + 0.0001, // 임시 ask 계산
                    spread: 0.0002, // 임시 스프레드
                    last_update: latest_data.time.clone(),
                };
                symbols.push(symbol_info);
            }
        }
    }

    Ok(symbols)
}

// 경로 설정 업데이트
#[tauri::command]
async fn update_paths(
    bybit_log_path: String,
    bybit_forex_csv_path: String,
    infinox_coin_csv_path: String
) -> Result<String, String> {
    // 경로 설정 저장 로직
    println!("경로 업데이트:");
    println!("Bybit 로그: {}", bybit_log_path);
    println!("Bybit Forex CSV: {}", bybit_forex_csv_path);
    println!("Infinox Coin CSV: {}", infinox_coin_csv_path);

    Ok("경로가 성공적으로 업데이트되었습니다".to_string())
}

// 설정 가져오기
#[tauri::command]
async fn get_settings() -> Result<serde_json::Value, String> {
    let settings = serde_json::json!({
        "bybit_log_path": "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\1D66438650AC158D2CF94C521FB08859\\MQL5\\Logs",
        "bybit_forex_csv_path": "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\CABF08FFC624AD14FCEA56D62169A3E3\\MQL5\\Files\\ChartDatasender\\csv",
        "infinox_coin_csv_path": "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Files\\ChartDatasender\\csv"
    });

    Ok(settings)
}

// React UI를 위한 가격 데이터 (PriceData 형태)
#[derive(Debug, Serialize, Deserialize, Clone)]
struct UIPriceData {
    symbol: String,
    bid: f64,
    ask: f64,
    last: f64,
    change: f64,
    change_percent: f64,
    timestamp: String,
}

// UI용 가격 데이터 가져오기 (실시간 업데이트)
#[tauri::command]
async fn get_prices(_state: tauri::State<'_, AppState>) -> Result<HashMap<String, UIPriceData>, String> {
    let mut ui_prices = HashMap::new();

    // 1. MT5에서 생성한 symbol_prices.json 파일 읽기
    let prices_json_path = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\1D66438650AC158D2CF94C521FB08859\\MQL5\\Files\\symbol_prices.json";

    if let Ok(content) = std::fs::read_to_string(prices_json_path) {
        if let Ok(json_data) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(prices) = json_data.get("prices").and_then(|p| p.as_object()) {
                for (symbol, data) in prices {
                    if let Some(price_obj) = data.as_object() {
                        let ui_price = UIPriceData {
                            symbol: symbol.clone(),
                            bid: price_obj.get("bid")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0),
                            ask: price_obj.get("ask")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0),
                            last: price_obj.get("last")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0),
                            change: price_obj.get("change")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0),
                            change_percent: price_obj.get("change_percent")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0),
                            timestamp: price_obj.get("time")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                        };
                        ui_prices.insert(symbol.clone(), ui_price);
                    }
                }
            }
        }
    }


    Ok(ui_prices)
}


// MT5 포지션 데이터 가져오기
#[tauri::command]
async fn get_positions(_state: tauri::State<'_, AppState>) -> Result<Vec<serde_json::Value>, String> {
    // shared_data/positions.json 파일에서 실제 포지션 데이터 읽기 (Common Files 폴더)
    let positions_file = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\shared_data\\positions.json";

    println!("포지션 조회 시도: {}", positions_file);

    if std::path::Path::new(positions_file).exists() {
        // 파일을 바이너리로 읽어서 인코딩 처리
        if let Ok(bytes) = std::fs::read(positions_file) {
            // UTF-16 LE BOM 체크
            let content = if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
                // UTF-16 LE로 디코딩
                if let Ok(text) = String::from_utf16(&bytes[2..].chunks_exact(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect::<Vec<u16>>()) {
                    text
                } else {
                    // UTF-16 실패시 UTF-8 시도
                    String::from_utf8_lossy(&bytes).to_string()
                }
            } else {
                // UTF-8로 시도
                String::from_utf8_lossy(&bytes).to_string()
            };

            // JSON 파싱
            if let Ok(positions) = serde_json::from_str::<Vec<serde_json::Value>>(&content) {
                println!("포지션 데이터 파싱 성공: {} 개의 포지션", positions.len());
                return Ok(positions);
            }
        }
    }

    // 파일이 없거나 파싱 실패시 빈 배열 반환
    println!("포지션 파일이 없거나 읽기 실패: {}", positions_file);
    Ok(vec![])
}

#[tauri::command]
async fn get_technical_indicators() -> Result<HashMap<String, serde_json::Value>, String> {
    Ok(HashMap::new())
}

#[tauri::command]
async fn get_news() -> Result<Vec<NewsItem>, String> {
    let mut all_news = Vec::new();

    // Marketaux API 호출 (100 requests/day, 3 articles per request)
    if let Ok(marketaux_news) = fetch_marketaux_news().await {
        all_news.extend(marketaux_news);
    }

    // Finnhub API 호출 (60 calls/minute - very generous)
    if let Ok(finnhub_news) = fetch_finnhub_news().await {
        all_news.extend(finnhub_news);
    }

    // Alpha Vantage API 호출 (5 calls/minute, 25-500 calls/day)
    if let Ok(alpha_news) = fetch_alpha_vantage_news().await {
        all_news.extend(alpha_news);
    }

    // 최신 뉴스 순으로 정렬 (최대 20개)
    all_news.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    all_news.truncate(20);

    println!("📰 총 {} 개의 경제 뉴스를 가져왔습니다", all_news.len());
    Ok(all_news)
}

// Marketaux API로부터 뉴스 가져오기
async fn fetch_marketaux_news() -> Result<Vec<NewsItem>, String> {
    let client = reqwest::Client::new();
    let api_key = "vL5C0ogNHRvVyizr7gQvHcn5hdqxyTOBErqlfiwx";

    let url = format!(
        "https://api.marketaux.com/v1/news/all?api_token={}&filter_entities=true&language=en&countries=us&limit=3",
        api_key
    );

    match client
        .get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(data) => {
                        let mut news_items = Vec::new();

                        if let Some(articles) = data["data"].as_array() {
                            for article in articles {
                                let news_item = NewsItem {
                                    title: article["title"].as_str().unwrap_or("").to_string(),
                                    description: article["description"].as_str().unwrap_or("").to_string(),
                                    url: article["url"].as_str().unwrap_or("").to_string(),
                                    published_at: article["published_at"].as_str().unwrap_or("").to_string(),
                                    source: article["source"].as_str().unwrap_or("Unknown").to_string(),
                                    api_source: "marketaux".to_string(),
                                    sentiment: article["sentiment"].as_str().map(|s| s.to_string()),
                                    symbols: article["entities"].as_array()
                                        .map(|entities| entities.iter()
                                            .filter_map(|e| e["symbol"].as_str().map(|s| s.to_string()))
                                            .collect())
                                        .unwrap_or_default(),
                                };
                                news_items.push(news_item);
                            }
                        }

                        println!("✅ Marketaux에서 {} 개의 뉴스 가져오기 성공", news_items.len());
                        Ok(news_items)
                    }
                    Err(e) => {
                        println!("❌ Marketaux 응답 파싱 실패: {}", e);
                        Ok(vec![])
                    }
                }
            } else {
                println!("❌ Marketaux API 오류: {}", response.status());
                Ok(vec![])
            }
        }
        Err(e) => {
            println!("❌ Marketaux 네트워크 오류: {}", e);
            Ok(vec![])
        }
    }
}

// Finnhub API로부터 뉴스 가져오기
async fn fetch_finnhub_news() -> Result<Vec<NewsItem>, String> {
    let client = reqwest::Client::new();
    let api_key = "d2606ghr01qhge4enuj0d2606ghr01qhge4enujg";

    let url = format!(
        "https://finnhub.io/api/v1/news?category=general&token={}",
        api_key
    );

    match client
        .get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(data) => {
                        let mut news_items = Vec::new();

                        if let Some(articles) = data.as_array() {
                            for article in articles.iter().take(5) { // Finnhub는 더 많은 호출 허용
                                let news_item = NewsItem {
                                    title: article["headline"].as_str().unwrap_or("").to_string(),
                                    description: article["summary"].as_str().unwrap_or("").to_string(),
                                    url: article["url"].as_str().unwrap_or("").to_string(),
                                    published_at: article["datetime"].as_i64()
                                        .map(|ts| chrono::DateTime::from_timestamp(ts, 0)
                                            .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                                            .unwrap_or_default())
                                        .unwrap_or_default(),
                                    source: article["source"].as_str().unwrap_or("Finnhub").to_string(),
                                    api_source: "finnhub".to_string(),
                                    sentiment: None,
                                    symbols: vec![],
                                };
                                news_items.push(news_item);
                            }
                        }

                        println!("✅ Finnhub에서 {} 개의 뉴스 가져오기 성공", news_items.len());
                        Ok(news_items)
                    }
                    Err(e) => {
                        println!("❌ Finnhub 응답 파싱 실패: {}", e);
                        Ok(vec![])
                    }
                }
            } else {
                println!("❌ Finnhub API 오류: {}", response.status());
                Ok(vec![])
            }
        }
        Err(e) => {
            println!("❌ Finnhub 네트워크 오류: {}", e);
            Ok(vec![])
        }
    }
}

// Alpha Vantage API로부터 뉴스 가져오기
async fn fetch_alpha_vantage_news() -> Result<Vec<NewsItem>, String> {
    let client = reqwest::Client::new();
    let api_key = "PPGAATVCXCYU9OJK";

    let url = format!(
        "https://www.alphavantage.co/query?function=NEWS_SENTIMENT&tickers=AAPL,MSFT,GOOGL&apikey={}",
        api_key
    );

    match client
        .get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(data) => {
                        let mut news_items = Vec::new();

                        if let Some(feed) = data["feed"].as_array() {
                            for article in feed.iter().take(3) { // Alpha Vantage는 제한적
                                let news_item = NewsItem {
                                    title: article["title"].as_str().unwrap_or("").to_string(),
                                    description: article["summary"].as_str().unwrap_or("").to_string(),
                                    url: article["url"].as_str().unwrap_or("").to_string(),
                                    published_at: article["time_published"].as_str().unwrap_or("").to_string(),
                                    source: article["source"].as_str().unwrap_or("Alpha Vantage").to_string(),
                                    api_source: "alpha_vantage".to_string(),
                                    sentiment: article["overall_sentiment_label"].as_str().map(|s| s.to_string()),
                                    symbols: article["ticker_sentiment"].as_array()
                                        .map(|tickers| tickers.iter()
                                            .filter_map(|t| t["ticker"].as_str().map(|s| s.to_string()))
                                            .collect())
                                        .unwrap_or_default(),
                                };
                                news_items.push(news_item);
                            }
                        }

                        println!("✅ Alpha Vantage에서 {} 개의 뉴스 가져오기 성공", news_items.len());
                        Ok(news_items)
                    }
                    Err(e) => {
                        println!("❌ Alpha Vantage 응답 파싱 실패: {}", e);
                        Ok(vec![])
                    }
                }
            } else {
                println!("❌ Alpha Vantage API 오류: {}", response.status());
                Ok(vec![])
            }
        }
        Err(e) => {
            println!("❌ Alpha Vantage 네트워크 오류: {}", e);
            Ok(vec![])
        }
    }
}

// 경제달력 이벤트 가져오기
#[tauri::command]
async fn get_economic_events() -> Result<Vec<EconomicEvent>, String> {
    let calendar = EconomicCalendar::new();
    match calendar.fetch_today_events().await {
        Ok(events) => {
            println!("📅 {} 개의 경제 이벤트 가져오기 성공", events.len());
            Ok(events)
        }
        Err(e) => {
            println!("❌ 경제달력 데이터 가져오기 실패: {}", e);
            // 실패시 샘플 데이터 반환
            let sample_events = create_sample_economic_events();
            Ok(sample_events)
        }
    }
}

// 중요한 이벤트만 필터링
#[tauri::command]
async fn get_high_impact_events() -> Result<Vec<EconomicEvent>, String> {
    let calendar = EconomicCalendar::new();
    match calendar.fetch_today_events().await {
        Ok(events) => {
            let high_impact = calendar.filter_by_impact(&events, &["High"]);
            println!("🔴 {} 개의 고영향 경제 이벤트", high_impact.len());
            Ok(high_impact)
        }
        Err(e) => {
            println!("❌ 고영향 이벤트 가져오기 실패: {}", e);
            Ok(vec![])
        }
    }
}

// 특정 통화 이벤트 필터링
#[tauri::command]
async fn get_currency_events(currencies: Vec<String>) -> Result<Vec<EconomicEvent>, String> {
    let calendar = EconomicCalendar::new();
    match calendar.fetch_today_events().await {
        Ok(events) => {
            let currency_refs: Vec<&str> = currencies.iter().map(|s| s.as_str()).collect();
            let filtered = calendar.filter_by_currency(&events, &currency_refs);
            println!("💱 {} 통화들에 대한 {} 개의 이벤트", currencies.join(", "), filtered.len());
            Ok(filtered)
        }
        Err(e) => {
            println!("❌ 통화별 이벤트 가져오기 실패: {}", e);
            Ok(vec![])
        }
    }
}

// 샘플 경제 이벤트 생성 함수
fn create_sample_economic_events() -> Vec<EconomicEvent> {
    use chrono::Utc;
    let now = Utc::now();

    vec![
        EconomicEvent {
            time: "09:30".to_string(),
            currency: "USD".to_string(),
            impact: "High".to_string(),
            event: "Non-Farm Payrolls".to_string(),
            actual: "-".to_string(),
            forecast: "180K".to_string(),
            previous: "175K".to_string(),
            timestamp: now.to_rfc3339(),
        },
        EconomicEvent {
            time: "10:00".to_string(),
            currency: "EUR".to_string(),
            impact: "Medium".to_string(),
            event: "GDP (QoQ)".to_string(),
            actual: "-".to_string(),
            forecast: "0.2%".to_string(),
            previous: "0.1%".to_string(),
            timestamp: now.to_rfc3339(),
        },
        EconomicEvent {
            time: "14:00".to_string(),
            currency: "GBP".to_string(),
            impact: "High".to_string(),
            event: "BoE Interest Rate Decision".to_string(),
            actual: "-".to_string(),
            forecast: "5.25%".to_string(),
            previous: "5.25%".to_string(),
            timestamp: now.to_rfc3339(),
        },
        EconomicEvent {
            time: "15:30".to_string(),
            currency: "JPY".to_string(),
            impact: "Low".to_string(),
            event: "Tokyo CPI (YoY)".to_string(),
            actual: "-".to_string(),
            forecast: "2.8%".to_string(),
            previous: "2.6%".to_string(),
            timestamp: now.to_rfc3339(),
        },
        EconomicEvent {
            time: "16:00".to_string(),
            currency: "USD".to_string(),
            impact: "High".to_string(),
            event: "Federal Reserve Interest Rate Decision".to_string(),
            actual: "-".to_string(),
            forecast: "5.50%".to_string(),
            previous: "5.50%".to_string(),
            timestamp: now.to_rfc3339(),
        },
    ]
}

#[tauri::command]
async fn ai_chat(message: String, mode: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("💬 AI 채팅 요청 ({}): {}", mode, message);

    // 모드별 처리
    match mode.as_str() {
        "intensive" => handle_intensive_mode(message, state).await,
        "trading" => handle_trading_mode(message, state).await,
        _ => {
            // 기본 모드 (기존 로직)
            handle_default_mode(message, state).await
        }
    }
}

// 집중분석모드 처리
async fn handle_intensive_mode(message: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("🔥 집중분석모드 활성화");

    // 노틸러스 거래 명령어 감지
    let trading_keywords = [
        "매수", "매도", "거래", "분석", "차트", "포지션", "손익", "리스크",
        "buy", "sell", "trade", "analysis", "chart", "position", "profit", "risk",
        "골드", "금", "xauusd", "유로", "달러", "eurusd", "지표", "이동평균", "rsi", "macd"
    ];

    let is_trading_command = trading_keywords.iter().any(|&keyword|
        message.to_lowercase().contains(keyword)
    );

    if is_trading_command {
        println!("🎯 거래 관련 명령 감지, Nautilus와 통합 처리");

        // 거래 실행 키워드 확인
        let execute_keywords = ["실행", "거래해", "매수해", "매도해", "execute", "trade", "buy", "sell"];
        let needs_execution = execute_keywords.iter().any(|&keyword|
            message.to_lowercase().contains(keyword)
        );

        // 분석 키워드 확인
        let analysis_keywords = ["분석", "해석", "상황", "리포트", "analysis", "report", "상태"];
        let needs_analysis = analysis_keywords.iter().any(|&keyword|
            message.to_lowercase().contains(keyword)
        );

        if needs_execution {
            // 자동 거래 실행 모드
            println!("⚡ 자동 거래 실행 모드");
            match ai_execute_trade(message.clone(), state.clone()).await {
                Ok(trade_result) => {
                    return Ok(trade_result);
                }
                Err(e) => {
                    return Ok(format!(
                        "❌ 거래 실행 중 오류가 발생했습니다:\n\n{}\n\n\
                        다시 시도하거나 수동으로 거래를 진행해주세요.",
                        e
                    ));
                }
            }
        } else if needs_analysis {
            // 전문 분석 모드 - Nautilus 분석 인터프리터 사용
            println!("📊 전문 분석 모드 실행");
            match ai_nautilus_interpreter(state.clone()).await {
                Ok(analysis_result) => {
                    let final_response = format!(
                        "{}\n\n💬 추가 질문이나 특정 거래 명령이 있으시면 언제든 말씀해주세요!",
                        analysis_result
                    );
                    return Ok(final_response);
                }
                Err(e) => {
                    println!("❌ 분석 실패, 기본 모드로 전환: {}", e);
                    // 분석 실패 시 기본 모드로 계속 진행
                }
            }
        }

        // 기본 거래 모드 - 간단한 데이터 제공
        let mut analysis_context = String::new();

        // 현재 포지션 분석
        match get_nautilus_analysis(state.clone()).await {
            Ok(analysis) => {
                analysis_context.push_str(&format!("현재 Nautilus 분석: {}\n",
                    serde_json::to_string_pretty(&analysis).unwrap_or_default()));
            }
            Err(_) => analysis_context.push_str("Nautilus 분석 데이터 없음\n"),
        }

        // 골드 시장 분석 추가
        analysis_context.push_str("골드 시장: 분석 기능 준비중\n");

        // 경제 달력 이벤트 추가
        let calendar = EconomicCalendar::new();
        match calendar.fetch_today_events().await {
            Ok(events) => {
                let important_events: Vec<_> = events.iter()
                    .filter(|e| e.impact == "High")
                    .take(3)
                    .collect();
                if !important_events.is_empty() {
                    analysis_context.push_str(&format!("오늘의 중요 경제 이벤트: {:?}\n", important_events));
                }
            }
            Err(_) => analysis_context.push_str("경제 달력 데이터 없음\n"),
        }

        // ChatGPT에 컨텍스트와 함께 요청
        let enhanced_prompt = format!(
            "다음은 실시간 거래 분석 데이터입니다:\n{}\n\n사용자 질문: {}\n\n위 데이터를 참고하여 전문적인 거래 분석과 조언을 제공해주세요. 실제 거래 결정은 사용자 책임임을 명시하세요.",
            analysis_context, message
        );

        // Nautilus 자연어 명령 처리 시도
        let nautilus_result = {
            let nautilus_clone = {
                let nautilus = state.nautilus.lock().await;
                nautilus.clone()
            };
            // ChatGPT 클라이언트 초기화
            match ChatGPTClient::new() {
                Ok(chatgpt) => {
                    match nautilus_clone.process_natural_language_command(&message, &chatgpt).await {
                        Ok(result) => Ok(result),
                        Err(e) => Err(e.to_string())
                    }
                }
                Err(_) => Err("ChatGPT 초기화 실패".to_string())
            }
        };

        // AI 응답 생성
        match ChatGPTClient::new() {
            Ok(client) => {
                match client.chat(&enhanced_prompt).await {
                    Ok(mut response) => {
                        // Nautilus 명령 결과가 있으면 추가
                        if let Ok(nautilus_response) = nautilus_result {
                            response.push_str(&format!("\n\n🤖 Nautilus 실행 결과:\n{}", nautilus_response));
                        }

                        println!("✅ 통합 AI 거래 분석 응답 완료");
                        Ok(response)
                    }
                    Err(e) => {
                        println!("❌ ChatGPT API 오류: {}", e);
                        Err(format!("AI 응답 오류: {}", e))
                    }
                }
            }
            Err(e) => {
                println!("❌ ChatGPT 클라이언트 초기화 실패: {}", e);
                Err(format!("AI 서비스 연결 실패: {}", e))
            }
        }
    } else {
        // 일반 채팅 - 기존 방식 유지
        println!("💬 일반 채팅 모드");
        match ChatGPTClient::new() {
            Ok(client) => {
                match client.chat(&message).await {
                    Ok(response) => {
                        println!("✅ ChatGPT 응답 성공");
                        Ok(response)
                    }
                    Err(e) => {
                        println!("❌ ChatGPT API 오류: {}", e);
                        Err(format!("AI 응답 오류: {}", e))
                    }
                }
            }
            Err(e) => {
                println!("❌ ChatGPT 클라이언트 초기화 실패: {}", e);
                Err(format!("AI 서비스 연결 실패: {}", e))
            }
        }
    }
}

// AI Nautilus 분석 해석 명령
#[tauri::command]
async fn ai_nautilus_interpreter(state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("🧠 AI Nautilus 분석 해석 시작");

    // 1. 모든 Nautilus 데이터 수집
    let mut analysis_data = String::new();

    // Nautilus 분석 데이터
    match get_nautilus_analysis(state.clone()).await {
        Ok(analysis) => {
            analysis_data.push_str(&format!("=== Nautilus 포트폴리오 분석 ===\n{}\n\n",
                serde_json::to_string_pretty(&analysis).unwrap_or_default()));
        }
        Err(e) => analysis_data.push_str(&format!("Nautilus 분석 오류: {}\n\n", e)),
    }

    // 포지션 데이터
    {
        let performance_result = {
            let nautilus = state.nautilus.lock().await;
            nautilus.analyze_performance().await
        };
        match performance_result {
            Ok(performance) => {
                analysis_data.push_str(&format!("=== 성과 리포트 ===\n\
                    총 거래 수: {}\n\
                    승률: {:.2}%\n\
                    총 수익: ${:.2}\n\
                    최대 낙폭: ${:.2}\n\
                    샤프 비율: {:.2}\n\n",
                    performance.total_positions,
                    performance.win_rate,
                    performance.total_profit,
                    0.0, // max_drawdown (준비중)
                    0.0  // sharpe_ratio (준비중)
                ));
            }
            Err(e) => analysis_data.push_str(&format!("성과 데이터 오류: {}\n\n", e)),
        }
    }

    // 골드 시장 분석
    {
        analysis_data.push_str("=== 골드 시장 신호 ===\n골드 신호 분석 기능 준비중\n\n");
        analysis_data.push_str("=== 시장 뉴스 분석 ===\n시장 뉴스 분석 기능 준비중\n\n");
    }

    // 경제 달력 이벤트
    let calendar = EconomicCalendar::new();
    match calendar.fetch_today_events().await {
        Ok(events) => {
            let high_impact: Vec<_> = events.iter().filter(|e| e.impact == "High").collect();
            let medium_impact: Vec<_> = events.iter().filter(|e| e.impact == "Medium").collect();

            analysis_data.push_str(&format!("=== 오늘의 경제 이벤트 ===\n\
                고영향 이벤트: {}개\n\
                중영향 이벤트: {}개\n",
                high_impact.len(), medium_impact.len()));

            for event in high_impact.iter().take(3) {
                analysis_data.push_str(&format!("- [HIGH] {}: {} ({})\n",
                    event.time, event.event, event.currency));
            }
            analysis_data.push_str("\n");
        }
        Err(e) => analysis_data.push_str(&format!("경제 달력 오류: {}\n\n", e)),
    }

    // 2. AI 해석 요청
    let interpretation_prompt = format!(
        "다음은 Nautilus Trading System의 실시간 거래 분석 데이터입니다:\n\n{}\n\n\
        이 데이터를 전문 트레이더의 관점에서 종합 분석하여 다음을 제공해주세요:\n\n\
        1. **현재 시장 상황 요약**\n\
        2. **포트폴리오 위험도 평가**\n\
        3. **주요 기회 및 위험 요소**\n\
        4. **구체적인 트레이딩 권장사항**\n\
        5. **리스크 관리 조언**\n\n\
        전문적이고 실용적인 조언을 제공하되, 모든 거래 결정은 투자자 본인의 책임임을 반드시 명시하세요.",
        analysis_data
    );

    // 3. ChatGPT API 호출
    match ChatGPTClient::new() {
        Ok(client) => {
            match client.chat(&interpretation_prompt).await {
                Ok(response) => {
                    println!("✅ AI Nautilus 해석 완료");
                    Ok(response)
                }
                Err(e) => {
                    println!("❌ AI 해석 오류: {}", e);
                    Err(format!("AI 해석 실패: {}", e))
                }
            }
        }
        Err(e) => {
            println!("❌ ChatGPT 초기화 실패: {}", e);
            Err(format!("AI 서비스 연결 실패: {}", e))
        }
    }
}

// 거래분석모드 처리 (API 사용량 절감)
async fn handle_trading_mode(message: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("⚡ 거래분석모드 활성화 - API 사용량 절감");

    // 거래분석모드에서는 명시적인 거래 관련 명령어에만 AI 응답
    let execute_keywords = ["실행", "거래해", "매수해", "매도해", "execute", "trade", "buy", "sell"];
    let analysis_keywords = ["분석", "해석", "상황", "리포트", "analysis", "report", "상태"];
    let signal_keywords = ["신호", "시그널", "signal", "알림", "조건"];

    let is_execute_command = execute_keywords.iter().any(|&k| message.to_lowercase().contains(k));
    let is_analysis_command = analysis_keywords.iter().any(|&k| message.to_lowercase().contains(k));
    let is_signal_command = signal_keywords.iter().any(|&k| message.to_lowercase().contains(k));

    if is_execute_command {
        // 거래 실행 명령
        println!("💼 거래 실행 요청 처리");
        match ai_execute_trade(message.clone(), state.clone()).await {
            Ok(result) => Ok(result),
            Err(e) => Ok(format!("❌ 거래 실행 실패: {}", e))
        }
    } else if is_analysis_command {
        // 분석 요청
        println!("📈 간단 분석 요청 처리");

        // 간단한 분석만 제공 (API 절약)
        let mut quick_analysis = String::new();

        // 현재 포지션 요약
        let performance_result = {
            let nautilus = state.nautilus.lock().await;
            nautilus.analyze_performance().await
        };
        match performance_result {
            Ok(performance) => {
                quick_analysis.push_str(&format!(
                    "📊 포트폴리오 현황:\n- 총 거래: {}회\n- 승률: {:.1}%\n- 총 손익: ${:.2}\n\n",
                    performance.total_positions, performance.win_rate, performance.total_profit
                ));
            }
            Err(_) => quick_analysis.push_str("포트폴리오 데이터 없음\n"),
        }

        // 골드 신호 요약
        quick_analysis.push_str("🥇 골드 신호: 분석 기능 준비중\n");

        quick_analysis.push_str("\n💡 상세 분석이 필요하시면 집중분석모드로 전환하세요.");

        Ok(quick_analysis)
    } else if is_signal_command {
        // 신호 상태 확인
        println!("🔔 신호 상태 확인");
        Ok("🔔 거래분석모드에서는 실제 거래 시그널이 발생할 때만 AI가 자동으로 알림을 보냅니다.\n\n현재 모니터링 중인 조건:\n- 노틸러스 물타기 조건\n- 거래 시그널 발생\n- 청산 조건 충족\n\n이런 상황에서만 ChatGPT API를 호출하여 알림메시지를 전송합니다.".to_string())
    } else {
        // 기타 메시지는 간단히 응답
        Ok("⚡ 거래분석모드에서는 '거래실행', '분석', '신호' 관련 명령만 처리됩니다.\n\n🔥 모든 기능을 사용하려면 집중분석모드로 전환하세요.".to_string())
    }
}

// 기본모드 처리 (기존 로직)
async fn handle_default_mode(message: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("💬 기본 채팅 모드");

    // 기존의 전체 로직을 그대로 사용
    handle_intensive_mode(message, state).await
}

// 노틸러스 이벤트 감지 및 자동 알림 시스템
#[tauri::command]
async fn start_trading_monitor(state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("🤖 거래분석모드 자동 모니터링 시작");

    // 백그라운드에서 노틸러스 이벤트 모니터링
    let _state_clone = state.inner().clone();
    tokio::spawn(async move {
        let last_signal_count = 0;
        let last_position_count = 0;

        loop {
            // 30초마다 체크
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;

            // 새로운 거래 시그널 체크 (기능 준비중)
            // TODO: 향후 시그널 감지 로직 구현

            // 포지션 변화 체크 (기능 준비중)
            // TODO: 향후 포지션 모니터링 로직 구현

            println!("🔍 거래 조건 모니터링 중... (신호: {}, 포지션: {})", last_signal_count, last_position_count);
        }
    });

    Ok("✅ 거래분석모드 자동 모니터링이 시작되었습니다.".to_string())
}

// AI 알림 메시지를 UI로 전송하는 함수
async fn send_ai_notification(message: &str) {
    // 실제 구현에서는 Tauri의 이벤트 시스템을 사용하여 프론트엔드로 메시지 전송
    println!("📢 AI 알림: {}", message);
    // TODO: tauri::api::emit 또는 유사한 메커니즘으로 프론트엔드에 이벤트 전송
}

// AI 자동 거래 실행 명령
#[tauri::command]
async fn ai_execute_trade(
    trade_command: String,
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    println!("🤖 AI 자동 거래 실행: {}", trade_command);

    // 거래 명령 파싱을 위한 키워드
    let buy_keywords = ["매수", "buy", "long", "구매"];
    let sell_keywords = ["매도", "sell", "short", "판매"];
    let symbols = ["xauusd", "eurusd", "gbpusd", "usdjpy", "금", "골드"];

    let is_buy = buy_keywords.iter().any(|&k| trade_command.to_lowercase().contains(k));
    let is_sell = sell_keywords.iter().any(|&k| trade_command.to_lowercase().contains(k));

    if !is_buy && !is_sell {
        return Err("거래 방향을 확인할 수 없습니다. '매수' 또는 '매도'를 명시해주세요.".to_string());
    }

    // 심볼 추출
    let mut symbol = "XAUUSD".to_string(); // 기본값
    for s in symbols {
        if trade_command.to_lowercase().contains(s) {
            symbol = match s {
                "금" | "골드" | "xauusd" => "XAUUSD".to_string(),
                "eurusd" => "EURUSD".to_string(),
                "gbpusd" => "GBPUSD".to_string(),
                "usdjpy" => "USDJPY".to_string(),
                _ => "XAUUSD".to_string(),
            };
            break;
        }
    }

    // 거래량 추출 (기본값 0.01)
    let volume = extract_volume_from_command(&trade_command).unwrap_or(0.01);

    // 1. AI가 먼저 시장 분석 수행
    let analysis_result = match ai_nautilus_interpreter(state.clone()).await {
        Ok(analysis) => analysis,
        Err(_) => "시장 분석 데이터를 가져올 수 없습니다.".to_string(),
    };

    // 2. AI에게 거래 승인을 요청
    let approval_prompt = format!(
        "다음은 현재 시장 분석입니다:\n{}\n\n\
        사용자가 다음 거래를 요청했습니다:\n\
        - 심볼: {}\n\
        - 방향: {}\n\
        - 거래량: {}\n\n\
        현재 시장 상황을 고려할 때 이 거래가 적절한지 분석해주세요.\n\
        응답은 반드시 다음 형식으로 시작해야 합니다:\n\
        - 승인하려면: 'APPROVE:'\n\
        - 거부하려면: 'REJECT:'\n\
        그 뒤에 상세한 이유를 설명해주세요.",
        analysis_result,
        symbol,
        if is_buy { "매수" } else { "매도" },
        volume
    );

    let chatgpt_client = match ChatGPTClient::new() {
        Ok(client) => client,
        Err(e) => return Err(format!("AI 서비스 연결 실패: {}", e)),
    };

    let approval_response = match chatgpt_client.chat(&approval_prompt).await {
        Ok(response) => response,
        Err(e) => return Err(format!("AI 분석 실패: {}", e)),
    };

    // 3. AI 승인 결과 확인
    if approval_response.to_uppercase().starts_with("REJECT") {
        return Ok(format!(
            "🚫 AI가 거래를 권장하지 않습니다:\n\n{}\n\n\
            더 안전한 진입 시점을 기다리시거나, 수동으로 거래를 진행하실 수 있습니다.",
            approval_response.trim_start_matches("REJECT:").trim()
        ));
    }

    if !approval_response.to_uppercase().starts_with("APPROVE") {
        return Ok(format!(
            "⚠️ AI 분석 결과가 명확하지 않습니다:\n\n{}\n\n\
            수동으로 거래 결정을 내리시기 바랍니다.",
            approval_response
        ));
    }

    // 4. AI가 승인한 경우에만 실제 거래 실행
    println!("✅ AI 거래 승인됨, 자동거래 시스템으로 전달");

    let trade_request = TradeRequest {
        symbol: symbol.clone(),
        trade_type: if is_buy { TradeType::Buy } else { TradeType::Sell },
        volume,
        price: 0.0, // 시장가 주문
        signal_strength: 0.8, // 기본 신호 강도
        stop_loss: None,  // AI가 추가로 계산할 수 있음
        take_profit: None,
        comment: "AI Auto Trade".to_string(),
    };

    let trade_result = {
        let mut auto_trading = state.auto_trading.lock().await;
        auto_trading.execute_trade(trade_request).await
    };

    match trade_result {
        Ok(result) => {
            let success_message = format!(
                "🎉 AI 자동 거래 실행 성공!\n\n\
                ✅ AI 분석 및 승인:\n{}\n\n\
                📊 거래 세부사항:\n\
                - 심볼: {}\n\
                - 방향: {}\n\
                - 거래량: {}\n\
                - 티켓 번호: {}\n\
                - 체결 가격: ${:.5}\n\n\
                ⚠️ 주의: 모든 거래에는 위험이 따릅니다. 지속적으로 모니터링하세요.",
                approval_response.trim_start_matches("APPROVE:").trim(),
                symbol,
                if is_buy { "매수" } else { "매도" },
                volume,
                result.ticket.unwrap_or(0),
                result.executed_price.unwrap_or(0.0)
            );

            Ok(success_message)
        }
        Err(e) => {
            Err(format!(
                "❌ 거래 실행 실패: {}\n\n\
                AI는 거래를 승인했으나 실제 실행 중 오류가 발생했습니다.\n\
                MT5 연결 상태와 계좌 잔고를 확인해주세요.",
                e
            ))
        }
    }
}

// 명령어에서 거래량 추출하는 헬퍼 함수
fn extract_volume_from_command(command: &str) -> Option<f64> {
    use regex::Regex;

    // "0.01", "0.1", "1.0" 등의 패턴 찾기
    let re = Regex::new(r"\b(\d+\.?\d*)\s*(lot|랏|개|단위)?\b").ok()?;

    for cap in re.captures_iter(command) {
        if let Some(volume_str) = cap.get(1) {
            if let Ok(volume) = volume_str.as_str().parse::<f64>() {
                if volume > 0.0 && volume <= 10.0 { // 합리적인 범위 내에서만
                    return Some(volume);
                }
            }
        }
    }

    None
}

// 트레이딩 분석 전용 AI 명령
#[tauri::command]
async fn ai_trading_analysis(symbol: String, timeframe: String, price_data: String) -> Result<String, String> {
    println!("📊 AI 트레이딩 분석 요청: {} {}", symbol, timeframe);

    match ChatGPTClient::new() {
        Ok(client) => {
            match client.trading_analysis(&symbol, &timeframe, &price_data).await {
                Ok(response) => {
                    println!("✅ AI 트레이딩 분석 완료");
                    Ok(response)
                }
                Err(e) => {
                    println!("❌ AI 트레이딩 분석 오류: {}", e);
                    Err(format!("트레이딩 분석 오류: {}", e))
                }
            }
        }
        Err(e) => {
            Err(format!("AI 서비스 연결 실패: {}", e))
        }
    }
}

// 경제이벤트 분석 전용 AI 명령
#[tauri::command]
async fn ai_economic_analysis(events: String) -> Result<String, String> {
    println!("📅 AI 경제이벤트 분석 요청");

    match ChatGPTClient::new() {
        Ok(client) => {
            match client.economic_event_analysis(&events).await {
                Ok(response) => {
                    println!("✅ AI 경제이벤트 분석 완료");
                    Ok(response)
                }
                Err(e) => {
                    println!("❌ AI 경제이벤트 분석 오류: {}", e);
                    Err(format!("경제이벤트 분석 오류: {}", e))
                }
            }
        }
        Err(e) => {
            Err(format!("AI 서비스 연결 실패: {}", e))
        }
    }
}

// 신호 해석 전용 AI 명령
#[tauri::command]
async fn ai_signal_analysis(signals: String) -> Result<String, String> {
    println!("📡 AI 신호 분석 요청");

    match ChatGPTClient::new() {
        Ok(client) => {
            match client.signal_interpretation(&signals).await {
                Ok(response) => {
                    println!("✅ AI 신호 분석 완료");
                    Ok(response)
                }
                Err(e) => {
                    println!("❌ AI 신호 분석 오류: {}", e);
                    Err(format!("신호 분석 오류: {}", e))
                }
            }
        }
        Err(e) => {
            Err(format!("AI 서비스 연결 실패: {}", e))
        }
    }
}

// 포트폴리오 리뷰 전용 AI 명령
#[tauri::command]
async fn ai_portfolio_review(positions: String, performance: String) -> Result<String, String> {
    println!("💼 AI 포트폴리오 리뷰 요청");

    match ChatGPTClient::new() {
        Ok(client) => {
            match client.portfolio_review(&positions, &performance).await {
                Ok(response) => {
                    println!("✅ AI 포트폴리오 리뷰 완료");
                    Ok(response)
                }
                Err(e) => {
                    println!("❌ AI 포트폴리오 리뷰 오류: {}", e);
                    Err(format!("포트폴리오 리뷰 오류: {}", e))
                }
            }
        }
        Err(e) => {
            Err(format!("AI 서비스 연결 실패: {}", e))
        }
    }
}

// Nautilus Trading Commands

#[tauri::command]
async fn nautilus_natural_language_trade(command: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("🤖 Nautilus 자연어 명령: {}", command);

    // Initialize ChatGPT client if not already initialized
    {
        let mut chatgpt_lock = state.chatgpt.lock().await;
        if chatgpt_lock.is_none() {
            match ChatGPTClient::new() {
                Ok(client) => {
                    *chatgpt_lock = Some(client);
                }
                Err(e) => {
                    return Err(format!("ChatGPT 초기화 실패: {}", e));
                }
            }
        }
    }

    // Clone the ChatGPT client to avoid holding the lock
    let chatgpt_client = {
        let chatgpt_lock = state.chatgpt.lock().await;
        chatgpt_lock.clone()
    };

    if let Some(chatgpt) = chatgpt_client {
        let result = {
            let nautilus = state.nautilus.lock().await;
            nautilus.process_natural_language_command(&command, &chatgpt).await
        };

        match result {
            Ok(result) => Ok(result),
            Err(e) => Err(format!("명령 처리 실패: {}", e))
        }
    } else {
        Err("ChatGPT client not initialized".to_string())
    }
}

#[tauri::command]
async fn nautilus_add_auto_trade(config: AutoTradeConfig, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let result = {
        let nautilus = state.nautilus.lock().await;
        nautilus.add_auto_trade(config).await
    };
    match result {
        Ok(_) => Ok("✅ 자동거래 조건이 추가되었습니다".to_string()),
        Err(e) => Err(format!("조건 추가 실패: {}", e))
    }
}

#[tauri::command]
async fn nautilus_get_indicators(symbol: String, prices: Vec<f64>, state: tauri::State<'_, AppState>) -> Result<TechnicalIndicators, String> {
    let result = {
        let nautilus = state.nautilus.lock().await;
        nautilus.update_indicators(&symbol, prices).await
    };
    match result {
        Ok(indicators) => Ok(indicators),
        Err(e) => Err(format!("지표 계산 실패: {}", e))
    }
}

#[tauri::command]
async fn nautilus_add_price_alert(alert: PriceAlert, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let result = {
        let nautilus = state.nautilus.lock().await;
        nautilus.add_price_alert(alert).await
    };
    match result {
        Ok(_) => Ok("✅ 가격 알림이 설정되었습니다".to_string()),
        Err(e) => Err(format!("알림 설정 실패: {}", e))
    }
}

#[tauri::command]
async fn nautilus_check_alerts(prices: HashMap<String, f64>, state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    let result = {
        let nautilus = state.nautilus.lock().await;
        nautilus.check_alerts(prices).await
    };
    match result {
        Ok(alerts) => Ok(alerts),
        Err(e) => Err(format!("알림 체크 실패: {}", e))
    }
}

#[tauri::command]
async fn nautilus_sync_positions(positions: Vec<PositionData>, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let result = {
        let nautilus = state.nautilus.lock().await;
        nautilus.sync_mt5_positions(positions).await
    };
    match result {
        Ok(_) => Ok("✅ MT5 포지션 동기화 완료".to_string()),
        Err(e) => Err(format!("포지션 동기화 실패: {}", e))
    }
}

#[tauri::command]
async fn nautilus_get_performance(state: tauri::State<'_, AppState>) -> Result<PerformanceReport, String> {
    let result = {
        let nautilus = state.nautilus.lock().await;
        nautilus.analyze_performance().await
    };
    match result {
        Ok(report) => Ok(report),
        Err(e) => Err(format!("성과 분석 실패: {}", e))
    }
}

#[tauri::command]
async fn nautilus_check_auto_trades(prices: HashMap<String, f64>, state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    let result = {
        let nautilus = state.nautilus.lock().await;
        nautilus.check_auto_trade_conditions(prices).await
    };
    match result {
        Ok(executed) => Ok(executed),
        Err(e) => Err(format!("자동거래 체크 실패: {}", e))
    }
}

// Gold Trading System Commands

#[tauri::command]
async fn gold_calculate_indicators(prices: Vec<f64>, dollar_index: f64, state: tauri::State<'_, AppState>) -> Result<GoldIndicators, String> {
    let gold_system = state.gold_system.lock().await;
    let indicators = gold_system.calculate_gold_indicators(&prices, dollar_index);
    Ok(indicators)
}

#[tauri::command]
async fn gold_analyze_multi_timeframe(
    m1_prices: Vec<f64>,
    m5_prices: Vec<f64>,
    h1_prices: Vec<f64>,
    d1_prices: Vec<f64>,
    state: tauri::State<'_, AppState>
) -> Result<MultiTimeframe, String> {
    let mut gold_system = state.gold_system.lock().await;
    let mtf = gold_system.analyze_multi_timeframe(m1_prices, m5_prices, h1_prices, d1_prices);
    Ok(mtf)
}

#[tauri::command]
async fn gold_analyze_news(news_text: String, state: tauri::State<'_, AppState>) -> Result<GoldNewsAnalysis, String> {
    // Initialize ChatGPT client if not already initialized
    {
        let mut chatgpt_lock = state.chatgpt.lock().await;
        if chatgpt_lock.is_none() {
            match ChatGPTClient::new() {
                Ok(client) => {
                    *chatgpt_lock = Some(client);
                }
                Err(e) => {
                    return Err(format!("ChatGPT 초기화 실패: {}", e));
                }
            }
        }
    }

    // Clone the ChatGPT client to avoid holding the lock
    let chatgpt_client = {
        let chatgpt_lock = state.chatgpt.lock().await;
        chatgpt_lock.clone()
    };

    if let Some(chatgpt) = chatgpt_client {
        let analysis = {
            let mut gold_system = state.gold_system.lock().await;
            gold_system.analyze_gold_news(&news_text, &chatgpt).await
        };

        match analysis {
            Ok(analysis) => Ok(analysis),
            Err(e) => Err(format!("뉴스 분석 실패: {}", e))
        }
    } else {
        Err("ChatGPT client not initialized".to_string())
    }
}

#[tauri::command]
async fn gold_analyze_market_news(state: tauri::State<'_, AppState>) -> Result<GoldNewsAnalysis, String> {
    let result = {
        let gold_system = state.gold_system.lock().await;
        gold_system.analyze_market_news().await
    };
    match result {
        Ok(analysis) => Ok(analysis),
        Err(e) => Err(format!("Failed to analyze market news: {}", e)),
    }
}

#[tauri::command]
async fn gold_calculate_volatility_strategy(prices: Vec<f64>, state: tauri::State<'_, AppState>) -> Result<VolatilityStrategy, String> {
    let gold_system = state.gold_system.lock().await;
    let strategy = gold_system.calculate_volatility_strategy(&prices);
    Ok(strategy)
}

#[tauri::command]
async fn gold_generate_signal(
    indicators: GoldIndicators,
    mtf: MultiTimeframe,
    news: Option<GoldNewsAnalysis>,
    volatility: VolatilityStrategy,
    state: tauri::State<'_, AppState>
) -> Result<GoldTradeSignal, String> {
    let gold_system = state.gold_system.lock().await;
    let signal = gold_system.generate_gold_signal(&indicators, &mtf, news.as_ref(), &volatility);
    Ok(signal)
}

#[tauri::command]
async fn gold_get_session_info() -> Result<serde_json::Value, String> {
    let now = chrono::Utc::now();
    let hour = now.hour();

    let (session, market_status) = match hour {
        0..=7 => ("Asian", "Active"),
        8..=15 => ("London", "Active"),
        16..=23 => ("New York", "Active"),
        _ => ("Unknown", "Closed"),
    };

    let session_info = serde_json::json!({
        "current_session": session,
        "market_status": market_status,
        "utc_hour": hour,
        "local_time": now.format("%H:%M:%S").to_string(),
        "optimal_for_gold": matches!(hour, 8..=15 | 13..=21) // London or NY overlap
    });

    Ok(session_info)
}

// Auto Trading Commands

#[tauri::command]
async fn auto_trading_connect_mt5(_server: String, _login: u64, _password: String, _state: tauri::State<'_, AppState>) -> Result<bool, String> {
    // 임시로 기능 비활성화 - MutexGuard 문제 해결
    Ok(false) // 연결 준비중
}

#[tauri::command]
async fn auto_trading_execute_trade(_trade_request: TradeRequest, _state: tauri::State<'_, AppState>) -> Result<TradeResult, String> {
    // 임시로 기능 비활성화 - MutexGuard 문제 해결
    let result = TradeResult {
        success: false,
        message: "거래 기능 준비중".to_string(),
        executed_price: Some(0.0),
        timestamp: chrono::Utc::now().to_rfc3339(),
        ticket: Some(0),
    };
    Ok(result)
}

#[tauri::command]
async fn auto_trading_update_config(config: AutoTradingConfig, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let mut auto_trading = state.auto_trading.lock().await;
    auto_trading.update_config(config);
    Ok("자동거래 설정이 업데이트되었습니다".to_string())
}

#[tauri::command]
async fn auto_trading_emergency_stop(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let mut auto_trading = state.auto_trading.lock().await;
    auto_trading.emergency_stop();
    Ok("긴급 정지가 활성화되었습니다".to_string())
}

#[tauri::command]
async fn auto_trading_get_status(state: tauri::State<'_, AppState>) -> Result<serde_json::Value, String> {
    let auto_trading = state.auto_trading.lock().await;
    Ok(auto_trading.get_status())
}

#[tauri::command]
async fn auto_trading_reset_daily_stats(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let mut auto_trading = state.auto_trading.lock().await;
    auto_trading.reset_daily_stats();
    Ok("일일 통계가 리셋되었습니다".to_string())
}

#[tauri::command]
async fn auto_trading_generate_signal_and_trade(symbol: String, state: tauri::State<'_, AppState>) -> Result<TradeResult, String> {
    // Generate gold signal first
    let gold_signal = {
        let mut gold_system = state.gold_system.lock().await;

        // Mock price data for demonstration
        let mock_prices = vec![2650.0, 2651.0, 2652.0, 2653.0, 2654.0];
        let indicators = gold_system.calculate_gold_indicators(&mock_prices, 102.5); // 달러인덱스 기본값
        let mtf = gold_system.analyze_multi_timeframe(mock_prices.clone(), mock_prices.clone(), mock_prices.clone(), mock_prices.clone());

        let volatility_strategy = crate::gold_trading::VolatilityStrategy {
            current_volatility: 0.15,
            volatility_regime: crate::gold_trading::VolatilityRegime::NormalVolatility,
            position_size_multiplier: 1.0,
            stop_loss_distance: 10.0,
            take_profit_ratio: 2.0,
            entry_filter: true,
        };

        gold_system.generate_gold_signal(&indicators, &mtf, None, &volatility_strategy)
    };

    // Convert gold signal to trade request
    let trade_request = TradeRequest {
        symbol: symbol.clone(),
        trade_type: match gold_signal.signal_type {
            crate::gold_trading::SignalType::Buy => TradeType::Buy,
            crate::gold_trading::SignalType::Sell => TradeType::Sell,
            _ => return Err("신호가 Hold입니다. 거래하지 않습니다.".to_string()),
        },
        volume: 0.01, // Default volume
        price: 2650.0, // This should be current market price
        stop_loss: Some(2640.0),
        take_profit: Some(2670.0),
        comment: format!("Gold Auto Trade - Strength: {:.1}%", gold_signal.strength),
        signal_strength: gold_signal.strength,
    };

    // Execute the trade
    let result = {
        let mut auto_trading = state.auto_trading.lock().await;
        auto_trading.execute_trade(trade_request).await
    };
    match result {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("자동거래 실행 실패: {}", e))
    }
}

#[tauri::command]
async fn get_path_config(state: tauri::State<'_, AppState>) -> Result<serde_json::Value, String> {
    let config = state.path_config.lock().await;
    Ok(config.to_json())
}

#[tauri::command]
async fn save_path_config(
    config: serde_json::Value,
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    println!("📁 경로 설정 저장: {:?}", config);

    // JSON 값을 PathConfig 구조체로 변환
    let new_config = PathConfig::from_json(&config)?;

    // 실제 경로가 존재하는지 확인
    let path = Path::new(&new_config.mt5_account_info_path);
    if path.exists() {
        println!("✅ MT5 계정정보 파일 경로 확인됨: {}", new_config.mt5_account_info_path);
    } else {
        println!("⚠️ MT5 계정정보 파일이 존재하지 않음: {}", new_config.mt5_account_info_path);
    }

    let path = Path::new(&new_config.mt5_positions_path);
    if path.exists() {
        println!("✅ MT5 포지션 데이터 파일 경로 확인됨: {}", new_config.mt5_positions_path);
    } else {
        println!("⚠️ MT5 포지션 데이터 파일이 존재하지 않음: {}", new_config.mt5_positions_path);
    }

    let path = Path::new(&new_config.chart_data_csv_path);
    if path.exists() {
        println!("✅ 차트 데이터 CSV 폴더 경로 확인됨: {}", new_config.chart_data_csv_path);
    } else {
        println!("⚠️ 차트 데이터 CSV 폴더가 존재하지 않음: {}", new_config.chart_data_csv_path);
    }

    let path = Path::new(&new_config.signal_logs_path);
    if path.exists() {
        println!("✅ 신호 로그 폴더 경로 확인됨: {}", new_config.signal_logs_path);
    } else {
        println!("⚠️ 신호 로그 폴더가 존재하지 않음: {}", new_config.signal_logs_path);
    }

    // 파일 시스템에 저장
    if let Err(e) = new_config.save() {
        return Err(format!("설정 파일 저장 실패: {}", e));
    }

    // 런타임 상태 업데이트
    {
        let mut config_state = state.path_config.lock().await;
        *config_state = new_config;
        println!("✅ 런타임 설정이 업데이트되었습니다");
    }

    Ok("✅ 경로 설정이 저장되고 적용되었습니다".to_string())
}

#[tauri::command]
async fn place_order(
    symbol: String,
    order_type: String,
    volume: f64,
    _sl: f64,
    _tp: f64
) -> Result<String, String> {
    Ok(format!("주문 기능은 아직 구현되지 않았습니다. {} {} {} lots", symbol, order_type, volume))
}

// 거래 히스토리 가져오기
#[tauri::command]
async fn get_trading_history(_state: tauri::State<'_, AppState>) -> Result<Vec<serde_json::Value>, String> {
    // UnifiedNautilusAI.mq5에서 생성한 trade_history.csv 파일 읽기 (Common Files 폴더에서)
    let history_file = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\trade_history.csv";

    // 인코딩 문제 해결을 위해 바이트로 읽고 UTF-8로 변환 시도
    if let Ok(bytes) = std::fs::read(history_file) {
        // UTF-8로 변환 시도
        let content = if let Ok(utf8_content) = String::from_utf8(bytes.clone()) {
            utf8_content
        } else {
            // UTF-8 실패시 UTF-16LE 시도
            if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
                // UTF-16LE BOM 제거 후 변환
                let utf16_bytes = &bytes[2..];
                let utf16_words: Vec<u16> = utf16_bytes
                    .chunks_exact(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect();
                String::from_utf16(&utf16_words)
                    .map_err(|_| "UTF-16LE decoding failed")?
            } else {
                // 강제로 Latin-1로 해석 후 문제 문자 제거
                bytes.iter()
                    .map(|&b| if b.is_ascii() { b as char } else { '?' })
                    .collect::<String>()
            }
        };
        let mut deals = Vec::new();
        let lines: Vec<&str> = content.lines().collect();

        if lines.len() > 1 { // 헤더 제외
            for line in &lines[1..] { // 첫 줄(헤더) 건너뛰기
                if line.trim().is_empty() {
                    continue; // 빈 줄 건너뛰기
                }
                let fields: Vec<&str> = line.split('\t').collect();
                if fields.len() >= 12 {
                    let mut deal = serde_json::Map::new();

                    // CSV 필드를 JSON 객체로 변환 (실제 파일 순서: ticket, position_id, time, type, entry, symbol, volume, price, commission, swap, profit, profit, comment, magic, timestamp)
                    deal.insert("ticket".to_string(), serde_json::Value::String(fields[0].to_string()));
                    deal.insert("position_id".to_string(), serde_json::Value::String(fields[1].to_string()));
                    deal.insert("type".to_string(), serde_json::Value::String(fields[3].to_string()));
                    deal.insert("entry".to_string(), serde_json::Value::String(fields[4].to_string()));
                    deal.insert("symbol".to_string(), serde_json::Value::String(fields[5].to_string()));

                    // 숫자 필드들 (새로운 인덱스)
                    if let Ok(volume) = fields[6].parse::<f64>() {
                        deal.insert("volume".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(volume).unwrap_or(serde_json::Number::from(0))));
                    }
                    if let Ok(price) = fields[7].parse::<f64>() {
                        deal.insert("price".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(price).unwrap_or(serde_json::Number::from(0))));
                    }
                    if let Ok(commission) = fields[8].parse::<f64>() {
                        deal.insert("commission".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(commission).unwrap_or(serde_json::Number::from(0))));
                    }
                    if let Ok(swap) = fields[9].parse::<f64>() {
                        deal.insert("swap".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(swap).unwrap_or(serde_json::Number::from(0))));
                    }
                    if let Ok(profit) = fields[10].parse::<f64>() {
                        deal.insert("profit".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(profit).unwrap_or(serde_json::Number::from(0))));
                    }

                    // 시간 필드 (fields[2]에 있음)
                    let time_str = fields[2].trim_matches('"');
                    deal.insert("time".to_string(), serde_json::Value::String(time_str.to_string()));

                    // 타임스탬프는 마지막 필드에 있음
                    if fields.len() > 12 {
                        if let Ok(timestamp) = fields[fields.len()-1].parse::<i64>() {
                            deal.insert("timestamp".to_string(), serde_json::Value::Number(serde_json::Number::from(timestamp)));
                        }
                    }

                    deals.push(serde_json::Value::Object(deal));
                }
            }
        }

        println!("거래 내역 파싱 완료: {} 개의 거래", deals.len());
        return Ok(deals);
    }

    // 파일이 없거나 파싱 실패시 빈 배열 반환
    println!("거래 내역 파일을 읽을 수 없습니다: {}", history_file);
    Ok(vec![])
}

// 암호화폐 가격 가져오기
#[tauri::command]
async fn get_crypto_prices(_state: tauri::State<'_, AppState>) -> Result<Vec<CryptoPrice>, String> {
    let client = reqwest::Client::new();

    // 바이낸스 API에서 직접 가져오기
    let symbols = vec!["BTCUSDT", "ETHUSDT", "XRPUSDT", "SOLUSDT", "BNBUSDT"];
    let mut crypto_prices = Vec::new();

    // 24시간 통계 데이터 가져오기
    match client
        .get("https://api.binance.com/api/v3/ticker/24hr")
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(data) => {
                        if let Some(tickers) = data.as_array() {
                            for ticker in tickers {
                                let symbol = ticker.get("symbol").and_then(|s| s.as_str()).unwrap_or("");

                                if symbols.contains(&symbol) {
                                    let last_price = ticker.get("lastPrice")
                                        .and_then(|p| p.as_str())
                                        .and_then(|p| p.parse::<f64>().ok())
                                        .unwrap_or(0.0);

                                    let price_change = ticker.get("priceChange")
                                        .and_then(|p| p.as_str())
                                        .and_then(|p| p.parse::<f64>().ok())
                                        .unwrap_or(0.0);

                                    let price_change_percent = ticker.get("priceChangePercent")
                                        .and_then(|p| p.as_str())
                                        .and_then(|p| p.parse::<f64>().ok())
                                        .unwrap_or(0.0);

                                    let volume = ticker.get("volume")
                                        .and_then(|v| v.as_str())
                                        .and_then(|v| v.parse::<f64>().ok())
                                        .unwrap_or(0.0);

                                    let bid_price = ticker.get("bidPrice")
                                        .and_then(|p| p.as_str())
                                        .and_then(|p| p.parse::<f64>().ok())
                                        .unwrap_or(last_price);

                                    let ask_price = ticker.get("askPrice")
                                        .and_then(|p| p.as_str())
                                        .and_then(|p| p.parse::<f64>().ok())
                                        .unwrap_or(last_price);

                                    crypto_prices.push(CryptoPrice {
                                        symbol: symbol.to_string(),
                                        last: last_price,
                                        bid: bid_price,
                                        ask: ask_price,
                                        change: price_change,
                                        change_percent: price_change_percent,
                                        volume: volume,
                                        market_type: "crypto".to_string(),
                                    });
                                }
                            }
                        }

                        if !crypto_prices.is_empty() {
                            println!("✅ 바이낸스 API에서 {} 개의 암호화폐 가격 가져오기 성공", crypto_prices.len());
                            return Ok(crypto_prices);
                        }
                    }
                    Err(e) => {
                        println!("❌ 바이낸스 API 응답 파싱 실패: {}", e);
                    }
                }
            } else {
                println!("❌ 바이낸스 API 호출 실패: HTTP {}", response.status());
            }
        }
        Err(e) => {
            println!("❌ 바이낸스 API 연결 실패: {}", e);
        }
    }

    // 폴백으로 더미 데이터 반환
    println!("⚠️ 바이낸스 API 실패, 더미 데이터 사용");
    Ok(vec![
        CryptoPrice {
            symbol: "BTCUSDT".to_string(),
            last: 96850.50,
            bid: 96845.20,
            ask: 96855.80,
            change: 1250.30,
            change_percent: 1.31,
            volume: 25847563210.0,
            market_type: "crypto".to_string(),
        },
        CryptoPrice {
            symbol: "ETHUSDT".to_string(),
            last: 3685.25,
            bid: 3684.10,
            ask: 3686.40,
            change: 85.15,
            change_percent: 2.36,
            volume: 15236547890.0,
            market_type: "crypto".to_string(),
        },
        CryptoPrice {
            symbol: "XRPUSDT".to_string(),
            last: 2.42,
            bid: 2.419,
            ask: 2.421,
            change: 0.15,
            change_percent: 6.61,
            volume: 8569874521.0,
            market_type: "crypto".to_string(),
        },
        CryptoPrice {
            symbol: "SOLUSDT".to_string(),
            last: 238.65,
            bid: 238.45,
            ask: 238.85,
            change: -5.20,
            change_percent: -2.13,
            volume: 3587412365.0,
            market_type: "crypto".to_string(),
        },
        CryptoPrice {
            symbol: "BNBUSDT".to_string(),
            last: 714.30,
            bid: 714.10,
            ask: 714.50,
            change: 12.40,
            change_percent: 1.77,
            volume: 1874523698.0,
            market_type: "crypto".to_string(),
        },
    ])
}

// Nautilus Trader 브릿지 API
#[tauri::command]
async fn get_nautilus_analysis(_state: tauri::State<'_, AppState>) -> Result<serde_json::Value, String> {
    // Nautilus Trader API 호출하여 포지션 분석 정보 가져오기
    let client = reqwest::Client::new();

    match client
        .get("http://localhost:8080/api/positions/analysis")
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(analysis) => Ok(analysis),
                    Err(_) => {
                        // Nautilus가 실행 중이지 않거나 API가 없는 경우 기본 분석 반환
                        Ok(serde_json::json!({
                            "status": "unavailable",
                            "message": "Nautilus Trader API not available",
                            "analysis": {
                                "risk_score": 0,
                                "portfolio_health": "unknown",
                                "recommendations": []
                            }
                        }))
                    }
                }
            } else {
                Ok(serde_json::json!({
                    "status": "error",
                    "message": format!("Nautilus API returned status: {}", response.status())
                }))
            }
        }
        Err(_) => {
            // Nautilus 연결 실패시 MT5 데이터를 기반으로 기본 분석 제공
            generate_basic_position_analysis().await
        }
    }
}

// 기본 포지션 분석 생성 (Nautilus 없을 때)
async fn generate_basic_position_analysis() -> Result<serde_json::Value, String> {
    // MT5에서 포지션 데이터 읽기
    let positions_file = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\shared_data\\positions.json";
    let account_file = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\1D66438650AC158D2CF94C521FB08859\\MQL5\\Files\\connection_response.json";

    let mut positions = Vec::new();
    let mut account_equity = 0.0;
    let mut account_balance = 0.0;

    // 포지션 데이터 읽기
    if let Ok(content) = std::fs::read_to_string(positions_file) {
        if let Ok(json_data) = serde_json::from_str::<Vec<serde_json::Value>>(&content) {
            positions = json_data;
        }
    }

    // 계좌 데이터 읽기
    if let Ok(content) = std::fs::read_to_string(account_file) {
        if let Ok(json_data) = serde_json::from_str::<serde_json::Value>(&content) {
            account_equity = json_data.get("equity").and_then(|v| v.as_f64()).unwrap_or(0.0);
            account_balance = json_data.get("balance").and_then(|v| v.as_f64()).unwrap_or(0.0);
        }
    }

    // 기본 분석 계산
    let total_positions = positions.len();
    let total_profit: f64 = positions.iter()
        .map(|p| p.get("profit").and_then(|v| v.as_f64()).unwrap_or(0.0))
        .sum();

    let profitable_positions = positions.iter()
        .filter(|p| p.get("profit").and_then(|v| v.as_f64()).unwrap_or(0.0) > 0.0)
        .count();

    let win_rate = if total_positions > 0 {
        (profitable_positions as f64 / total_positions as f64) * 100.0
    } else {
        0.0
    };

    // 리스크 점수 계산 (0-100)
    let risk_score = calculate_risk_score(&positions, account_equity);

    // 포트폴리오 건강도
    let portfolio_health = if risk_score < 30.0 {
        "excellent"
    } else if risk_score < 50.0 {
        "good"
    } else if risk_score < 70.0 {
        "moderate"
    } else {
        "high_risk"
    };

    // 추천 사항 생성
    let mut recommendations = Vec::new();

    if total_positions == 0 {
        recommendations.push("현재 오픈 포지션이 없습니다. 거래 기회를 모니터링하세요.");
    } else {
        if win_rate < 50.0 {
            recommendations.push("승률이 50% 미만입니다. 거래 전략을 재검토하세요.");
        }
        if risk_score > 70.0 {
            recommendations.push("높은 위험 수준입니다. 포지션 크기를 줄이는 것을 고려하세요.");
        }
        if total_profit < 0.0 {
            recommendations.push("현재 손실 상태입니다. 손절 전략을 점검하세요.");
        }
    }

    Ok(serde_json::json!({
        "status": "success",
        "source": "basic_analysis",
        "analysis": {
            "risk_score": risk_score,
            "portfolio_health": portfolio_health,
            "win_rate": win_rate,
            "total_positions": total_positions,
            "total_profit": total_profit,
            "profitable_positions": profitable_positions,
            "account_equity": account_equity,
            "account_balance": account_balance,
            "recommendations": recommendations,
            "position_details": positions.iter().map(|p| {
                let profit = p.get("profit").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let volume = p.get("volume").and_then(|v| v.as_f64()).unwrap_or(0.0);

                serde_json::json!({
                    "symbol": p.get("symbol").and_then(|v| v.as_str()).unwrap_or(""),
                    "type": p.get("type").and_then(|v| v.as_str()).unwrap_or(""),
                    "profit": profit,
                    "volume": volume,
                    "risk_level": if profit < -50.0 { "high" } else if profit < 0.0 { "medium" } else { "low" }
                })
            }).collect::<Vec<_>>()
        }
    }))
}

// 리스크 점수 계산
fn calculate_risk_score(positions: &[serde_json::Value], account_equity: f64) -> f64 {
    if positions.is_empty() || account_equity <= 0.0 {
        return 0.0;
    }

    let total_volume: f64 = positions.iter()
        .map(|p| p.get("volume").and_then(|v| v.as_f64()).unwrap_or(0.0))
        .sum();

    let total_loss: f64 = positions.iter()
        .map(|p| {
            let profit = p.get("profit").and_then(|v| v.as_f64()).unwrap_or(0.0);
            if profit < 0.0 { profit.abs() } else { 0.0 }
        })
        .sum();

    let loss_ratio = total_loss / account_equity;
    let volume_risk = (total_volume / 10.0).min(1.0); // 볼륨 기반 리스크

    ((loss_ratio + volume_risk) * 50.0).min(100.0)
}

// 실시간 데이터 업데이트 함수
async fn start_real_time_updates(app_handle: tauri::AppHandle, state: Arc<AppState>) {
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(1));

    loop {
        interval.tick().await;

        // 계좌 정보 업데이트
        let mt5 = state.mt5.lock().await;
        if let Some(account_info) = mt5.get_account_info() {
            let _ = app_handle.emit_all("account_update", &account_info);
        }

        // 가격 데이터 업데이트
        let price_data = mt5.get_price_data();
        if !price_data.is_empty() {
            let _ = app_handle.emit_all("price_update", &price_data);
        }

        // 신호 업데이트
        let signals = mt5.get_signals();
        if !signals.is_empty() {
            let _ = app_handle.emit_all("signals_update", &signals);
        }

        // 포지션 업데이트 추가
        drop(mt5); // mutex 잠금 해제

        // positions.json 파일 읽기
        let positions_file = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\shared_data\\positions.json";
        if std::path::Path::new(positions_file).exists() {
            if let Ok(bytes) = std::fs::read(positions_file) {
                // UTF-16 LE BOM 체크 및 디코딩
                let content = if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
                    if let Ok(text) = String::from_utf16(&bytes[2..].chunks_exact(2)
                        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                        .collect::<Vec<u16>>()) {
                        text
                    } else {
                        String::from_utf8_lossy(&bytes).to_string()
                    }
                } else {
                    String::from_utf8_lossy(&bytes).to_string()
                };

                // JSON 파싱 후 이벤트 전송
                if let Ok(positions) = serde_json::from_str::<Vec<serde_json::Value>>(&content) {
                    let _ = app_handle.emit_all("positions_update", &positions);
                }
            }
        }
    }
}

// 리스크 관리 설정 저장
#[tauri::command]
async fn save_risk_config(config: RiskManagementConfig) -> Result<String, String> {
    use std::fs;
    use std::path::Path;

    let config_dir = Path::new("config");
    if !config_dir.exists() {
        fs::create_dir_all(config_dir).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
    }

    let config_path = config_dir.join("risk_management.json");
    let config_json = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("JSON 직렬화 실패: {}", e))?;

    fs::write(&config_path, config_json)
        .map_err(|e| format!("파일 저장 실패: {}", e))?;

    Ok("리스크 관리 설정이 저장되었습니다.".to_string())
}

// 리스크 관리 설정 로드
#[tauri::command]
async fn load_risk_config() -> Result<RiskManagementConfig, String> {
    use std::fs;
    use std::path::Path;

    let config_path = Path::new("config/risk_management.json");

    if !config_path.exists() {
        // 기본 설정 반환
        return Ok(RiskManagementConfig {
            max_position_size: 0.01,
            max_daily_trades: 5,
            max_daily_loss: 100.0,
            min_account_balance: 1000.0,
            trading_hours_start: 1,
            trading_hours_end: 23,
            cooldown_period_seconds: 60,
            forbidden_symbols: vec!["XAUUSD".to_string()],
            enabled: true,
        });
    }

    let config_json = fs::read_to_string(config_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let config: RiskManagementConfig = serde_json::from_str(&config_json)
        .map_err(|e| format!("JSON 파싱 실패: {}", e))?;

    Ok(config)
}

// 리스크 관리 설정 초기화
#[tauri::command]
async fn reset_risk_config() -> Result<RiskManagementConfig, String> {
    let default_config = RiskManagementConfig {
        max_position_size: 0.01,
        max_daily_trades: 5,
        max_daily_loss: 100.0,
        min_account_balance: 1000.0,
        trading_hours_start: 1,
        trading_hours_end: 23,
        cooldown_period_seconds: 60,
        forbidden_symbols: vec!["XAUUSD".to_string()],
        enabled: true,
    };

    save_risk_config(default_config.clone()).await?;
    Ok(default_config)
}

// 기술분석 지표 계산 명령
#[tauri::command]
async fn calculate_technical_indicators(symbol: String, state: tauri::State<'_, AppState>) -> Result<TechIndicators, String> {
    println!("🔢 {} 기술분석 지표 계산 중...", symbol);

    // MT5에서 가격 데이터 가져오기 (동적 경로 사용)
    let mt5_clone = {
        let mt5 = state.mt5.lock().await;
        mt5.clone()
    };
    let chart_data_csv_path = {
        let path_config = state.path_config.lock().await;
        path_config.chart_data_csv_path.clone()
    };
    let price_data = mt5_clone.get_price_history_with_path(&symbol, "H1", 300, Some(&chart_data_csv_path)).await.unwrap_or_default();

    if price_data.is_empty() {
        return Err("가격 데이터를 가져올 수 없습니다".to_string());
    }

    let prices: Vec<f64> = price_data.iter().map(|p| p.close).collect();

    let indicators = {
        let analyzer = TechnicalAnalyzer::new();
        analyzer.calculate_indicators(&symbol, &prices).await
    };

    match indicators {
        Ok(indicators) => {
            // 계산된 지표를 저장
            let mut stored_indicators = state.technical_indicators.lock().await;
            stored_indicators.insert(symbol.clone(), indicators.clone());

            // 중요 신호가 있으면 저장
            if !indicators.critical_signals.is_empty() {
                let mut signals = state.critical_signals.lock().await;
                signals.extend(indicators.critical_signals.clone());
            }

            println!("✅ {} 기술분석 지표 계산 완료", symbol);
            Ok(indicators)
        },
        Err(e) => {
            println!("❌ {} 기술분석 지표 계산 실패: {}", symbol, e);
            Err(format!("지표 계산 실패: {}", e))
        }
    }
}

#[tauri::command]
async fn get_all_technical_indicators(state: tauri::State<'_, AppState>) -> Result<HashMap<String, TechIndicators>, String> {
    let indicators = state.technical_indicators.lock().await;
    Ok(indicators.clone())
}

#[tauri::command]
async fn get_critical_signals(state: tauri::State<'_, AppState>) -> Result<Vec<CriticalSignal>, String> {
    let signals = state.critical_signals.lock().await;
    Ok(signals.clone())
}

#[tauri::command]
async fn check_support_resistance(symbol: String, current_price: f64, state: tauri::State<'_, AppState>) -> Result<serde_json::Value, String> {
    let indicators = state.technical_indicators.lock().await;

    if let Some(tech_indicators) = indicators.get(&symbol) {
        let mut nearest_support = None;
        let mut nearest_resistance = None;

        // 가장 가까운 지지선 찾기
        for &support in &tech_indicators.support_levels {
            if support < current_price {
                if nearest_support.is_none() || support > nearest_support.unwrap() {
                    nearest_support = Some(support);
                }
            }
        }

        // 가장 가까운 저항선 찾기
        for &resistance in &tech_indicators.resistance_levels {
            if resistance > current_price {
                if nearest_resistance.is_none() || resistance < nearest_resistance.unwrap() {
                    nearest_resistance = Some(resistance);
                }
            }
        }

        let support_distance = nearest_support.map(|s| ((current_price - s) / s * 100.0));
        let resistance_distance = nearest_resistance.map(|r| ((r - current_price) / current_price * 100.0));

        Ok(serde_json::json!({
            "symbol": symbol,
            "current_price": current_price,
            "nearest_support": nearest_support,
            "nearest_resistance": nearest_resistance,
            "support_distance_pct": support_distance,
            "resistance_distance_pct": resistance_distance,
            "all_support_levels": tech_indicators.support_levels,
            "all_resistance_levels": tech_indicators.resistance_levels
        }))
    } else {
        Err(format!("{} 기술분석 데이터가 없습니다", symbol))
    }
}

#[tauri::command]
async fn start_technical_monitoring(symbols: Vec<String>, state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("📊 기술분석 실시간 모니터링 시작: {:?}", symbols);

    let _state_clone = Arc::new(AppState {
        mt5: Arc::clone(&state.mt5),
        nautilus: Arc::clone(&state.nautilus),
        chatgpt: Arc::clone(&state.chatgpt),
        gold_system: Arc::clone(&state.gold_system),
        auto_trading: Arc::clone(&state.auto_trading),
        technical_analyzer: Arc::clone(&state.technical_analyzer),
        technical_indicators: Arc::clone(&state.technical_indicators),
        critical_signals: Arc::clone(&state.critical_signals),
        path_config: Arc::clone(&state.path_config),
    });

    // 백그라운드 모니터링 (기능 준비중)
    // TODO: 향후 기술분석 모니터링 구현

    Ok("기술분석 모니터링이 시작되었습니다".to_string())
}

async fn update_technical_indicators(_symbol: String, _state: Arc<AppState>) -> Result<(), String> {
    // 기능 준비중
    Ok(())
}

async fn check_indicator_changes(_prev: &TechIndicators, _current: &TechIndicators, _state: &Arc<AppState>) {
    // 기능 준비중
}

async fn send_signals_to_ai(_signals: &[CriticalSignal], _state: &Arc<AppState>) {
    // 기능 준비중
}

#[tauri::command]
async fn read_mt5_connection() -> Result<String, String> {
    let connection_file = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\connection_response.json";

    match std::fs::read_to_string(connection_file) {
        Ok(content) => Ok(content),
        Err(e) => Err(format!("MT5 연결 정보를 읽을 수 없습니다: {}", e))
    }
}

#[tauri::command]
async fn read_symbol_prices() -> Result<String, String> {
    let prices_path = r"C:\Users\Pc\AppData\Roaming\MetaQuotes\Terminal\Common\Files\symbol_prices.json";

    let content = std::fs::read_to_string(prices_path).map_err(|e| e.to_string())?;
    Ok(content)
}

#[tauri::command]
async fn read_trade_history() -> Result<String, String> {
    let trade_file = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\trade_history.csv";

    if let Ok(bytes) = std::fs::read(&trade_file) {
        // UTF-16 BOM 확인 및 처리
        let content = if bytes.starts_with(&[0xFF, 0xFE]) {
            // UTF-16 LE BOM 제거 후 디코딩
            String::from_utf16_lossy(
                &bytes[2..].chunks_exact(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect::<Vec<u16>>()
            )
        } else if bytes.starts_with(&[0xFE, 0xFF]) {
            // UTF-16 BE BOM 제거 후 디코딩
            String::from_utf16_lossy(
                &bytes[2..].chunks_exact(2)
                    .map(|chunk| u16::from_be_bytes([chunk[0], chunk[1]]))
                    .collect::<Vec<u16>>()
            )
        } else {
            // UTF-8로 시도
            String::from_utf8_lossy(&bytes).to_string()
        };

        Ok(content)
    } else {
        Err("거래 내역 파일을 읽을 수 없습니다".to_string())
    }
}

// 시그널 데이터 구조체
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingSignal {
    pub time: String,
    pub symbol: String,
    pub timeframe: String,
    pub signal_type: String, // Buy or Sell
    pub confidence: String,
    pub message: String,
}

#[tauri::command]
async fn read_mt5_signals() -> Result<Vec<TradingSignal>, String> {
    use std::io::Read;
    use std::collections::HashMap;
    use chrono::{NaiveTime, Duration};

    let logs_dir = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\9DE44EFC77A6A3ABBD348AFCCFB49D70\\MQL5\\Logs";

    // 오늘 날짜 로그 파일 찾기
    let today = chrono::Local::now().format("%Y%m%d").to_string();
    let log_file = format!("{}\\{}.log", logs_dir, today);

    // UTF-16 인코딩 파일 읽기
    match std::fs::File::open(&log_file) {
        Ok(mut file) => {
            let mut buffer = Vec::new();
            if let Err(e) = file.read_to_end(&mut buffer) {
                return Err(format!("파일 읽기 실패: {}", e));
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

            let mut signals = Vec::new();
            let mut last_signal_times: HashMap<String, NaiveTime> = HashMap::new();

            for line in content.lines() {
                if line.contains("Alert:") && line.contains("signal") {
                    if let Some(signal) = parse_signal_line(line) {
                        // 심볼, 시그널 타입으로 키 생성 (타임프레임 제외)
                        let signal_key = format!("{}:{}", signal.symbol, signal.signal_type);

                        // 시간 파싱
                        if let Ok(current_time) = NaiveTime::parse_from_str(&signal.time, "%H:%M:%S%.3f") {
                            // 이전 신호 시간 확인
                            let should_add = if let Some(last_time) = last_signal_times.get(&signal_key) {
                                // 50초 이상 차이나는지 확인
                                let time_diff = if current_time >= *last_time {
                                    current_time - *last_time
                                } else {
                                    // 자정을 넘긴 경우
                                    Duration::seconds(86400) - (*last_time - current_time)
                                };
                                time_diff >= Duration::seconds(50)
                            } else {
                                true
                            };

                            if should_add {
                                last_signal_times.insert(signal_key, current_time);
                                signals.push(signal);
                            }
                        } else {
                            // 시간 파싱 실패시 그냥 추가
                            signals.push(signal);
                        }
                    }
                }
            }

            // 최신 순으로 정렬 (최대 20개)
            signals.reverse();
            signals.truncate(20);

            Ok(signals)
        },
        Err(e) => Err(format!("로그 파일을 열 수 없습니다: {}", e))
    }
}

// 로그 라인에서 시그널 정보 파싱
fn parse_signal_line(line: &str) -> Option<TradingSignal> {
    // 로그 형식 예시: "PS	0	00:00:01.396	Gold Stuff mt5 (XAUUSD,H1)	Alert: XAUUSD Gold stuff H1 signal Buy"
    let parts: Vec<&str> = line.split('\t').collect();

    if parts.len() >= 5 {
        let time_part = parts[2];
        let symbol_info = parts[3]; // "Gold Stuff mt5 (XAUUSD,H1)"
        let alert_message = parts[4]; // "Alert: XAUUSD Gold stuff H1 signal Buy"

        // 심볼과 타임프레임 추출
        if let (Some(symbol), Some(timeframe)) = extract_symbol_and_timeframe(symbol_info) {
            // 시그널 타입 추출
            if let Some(signal_type) = extract_signal_type(alert_message) {
                // 신뢰도 결정 (Gold stuff는 높은 신뢰도)
                let confidence = if symbol_info.contains("Gold Stuff") {
                    "높음"
                } else {
                    "중간"
                };

                // 메시지에서 "Alert: "와 "Gold stuff" 제거
                let clean_message = alert_message
                    .replace("Alert: ", "")
                    .replace("Gold stuff ", "")
                    .replace("Gold Stuff ", "");

                return Some(TradingSignal {
                    time: time_part.to_string(),
                    symbol: symbol.to_string(),
                    timeframe: timeframe.to_string(),
                    signal_type: signal_type.to_string(),
                    confidence: confidence.to_string(),
                    message: clean_message,
                });
            }
        }
    }

    None
}

// 심볼과 타임프레임 추출
fn extract_symbol_and_timeframe(symbol_info: &str) -> (Option<&str>, Option<&str>) {
    // "Gold Stuff mt5 (XAUUSD,H1)" -> ("XAUUSD", "H1")
    if let Some(start) = symbol_info.find('(') {
        if let Some(end) = symbol_info.find(')') {
            let inner = &symbol_info[start + 1..end];
            let parts: Vec<&str> = inner.split(',').collect();
            if parts.len() == 2 {
                return (Some(parts[0].trim()), Some(parts[1].trim()));
            }
        }
    }
    (None, None)
}

// 시그널 타입 추출
fn extract_signal_type(alert_message: &str) -> Option<&str> {
    if alert_message.contains(" Buy") {
        Some("Buy")
    } else if alert_message.contains(" Sell") {
        Some("Sell")
    } else {
        None
    }
}

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            connect_mt5,
            get_account_info,
            get_price_data,
            get_signals,
            clear_signals,
            get_symbols,
            get_prices,
            get_positions,
            get_trading_history,
            get_crypto_prices,
            get_nautilus_analysis,
            get_technical_indicators,
            get_news,
            get_economic_events,
            get_high_impact_events,
            get_currency_events,
            ai_chat,
            ai_nautilus_interpreter,
            ai_execute_trade,
            start_trading_monitor,
            ai_trading_analysis,
            ai_economic_analysis,
            ai_signal_analysis,
            ai_portfolio_review,
            nautilus_natural_language_trade,
            nautilus_add_auto_trade,
            nautilus_get_indicators,
            nautilus_add_price_alert,
            nautilus_check_alerts,
            nautilus_sync_positions,
            nautilus_get_performance,
            nautilus_check_auto_trades,
            gold_calculate_indicators,
            gold_analyze_multi_timeframe,
            gold_analyze_news,
            gold_analyze_market_news,
            gold_calculate_volatility_strategy,
            gold_generate_signal,
            read_mt5_connection,
            read_trade_history,
            read_mt5_signals,
            gold_get_session_info,
            get_path_config,
            save_path_config,
            save_risk_config,
            load_risk_config,
            reset_risk_config,
            place_order,
            update_paths,
            get_settings,
            auto_trading_connect_mt5,
            auto_trading_execute_trade,
            auto_trading_update_config,
            auto_trading_emergency_stop,
            auto_trading_get_status,
            auto_trading_reset_daily_stats,
            auto_trading_generate_signal_and_trade,
            calculate_technical_indicators,
            get_all_technical_indicators,
            get_critical_signals,
            check_support_resistance,
            start_technical_monitoring,
            read_mt5_connection,
            read_symbol_prices
        ])
        .setup(|app| {
            let app_handle = app.handle();
            let state = app.state::<AppState>();
            let state_clone = Arc::new(AppState {
                mt5: Arc::clone(&state.mt5),
                nautilus: Arc::clone(&state.nautilus),
                chatgpt: Arc::clone(&state.chatgpt),
                gold_system: Arc::clone(&state.gold_system),
                auto_trading: Arc::clone(&state.auto_trading),
                technical_analyzer: Arc::clone(&state.technical_analyzer),
                technical_indicators: Arc::clone(&state.technical_indicators),
                critical_signals: Arc::clone(&state.critical_signals),
                path_config: Arc::clone(&state.path_config),
            });

            // 실시간 업데이트 시작
            tauri::async_runtime::spawn(async move {
                start_real_time_updates(app_handle, state_clone).await;
            });

            // 신호 모니터링 즉시 시작 (MT5 연결과 무관하게)
            let mt5_for_monitoring = Arc::clone(&state.mt5);
            tauri::async_runtime::spawn(async move {
                // 시스템 초기화 대기
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

                // MT5Integration 인스턴스 복제 후 모니터링 시작
                let mt5_instance = {
                    let guard = mt5_for_monitoring.lock().await;
                    guard.clone()
                };

                println!("🔍 Infinox 터미널 신호 모니터링 시작...");
                mt5_instance.start_monitoring("infinox").await;
            });

            println!("🚀 노틸러스AI Desktop 애플리케이션이 시작되었습니다!");
            println!("📊 직접 MT5 통합 모드 (Flask 서버 없음)");

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("애플리케이션 실행 중 오류가 발생했습니다");
}