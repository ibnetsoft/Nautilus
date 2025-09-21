use serde::{Deserialize, Serialize};
use chrono::Utc;
use reqwest;
use scraper::{Html, Selector};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EconomicEvent {
    pub time: String,
    pub currency: String,
    pub impact: String, // High, Medium, Low
    pub event: String,
    pub actual: String,
    pub forecast: String,
    pub previous: String,
    pub timestamp: String,
}

pub struct EconomicCalendar;

impl EconomicCalendar {
    pub fn new() -> Self {
        Self
    }

    pub async fn fetch_today_events(&self) -> Result<Vec<EconomicEvent>, String> {
        println!("📅 Fetching economic calendar data...");

        // Try Python scraper first for real data
        match self.call_python_scraper().await {
            Ok(events) if !events.is_empty() => {
                println!("✅ Successfully fetched {} events from Python scraper", events.len());
                Ok(events)
            }
            _ => {
                println!("⚠️ Python scraper failed, trying ForexFactory...");
                match self.fetch_forexfactory_events().await {
                    Ok(events) if !events.is_empty() => {
                        println!("✅ Successfully fetched {} events from ForexFactory", events.len());
                        Ok(events)
                    }
                    _ => {
                        println!("❌ All economic calendar sources failed");
                        Ok(vec![])
                    }
                }
            }
        }
    }

    async fn fetch_forexfactory_events(&self) -> Result<Vec<EconomicEvent>, String> {
        let today = chrono::Utc::now().format("%Y-%m-%d");
        let url = format!("https://nfs.faireconomy.media/ff_calendar_thisweek.json?version={}", today);

        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .timeout(std::time::Duration::from_secs(10))
            .build().map_err(|e| e.to_string())?;

        let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
        let json_data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;

        self.parse_forexfactory_json(&json_data)
    }

    async fn fetch_investing_events(&self) -> Result<Vec<EconomicEvent>, String> {
        // Call Python scraper for real data
        self.call_python_scraper().await
    }

    async fn call_python_scraper(&self) -> Result<Vec<EconomicEvent>, String> {
        println!("🐍 Calling Python economic calendar scraper...");

        // Call the existing Python scraper
        let output = std::process::Command::new("python")
            .arg("D:\\NP_Signal\\NP_signal\\services\\economicCalendarScraper.py")
            .arg("--json")
            .output()
            .map_err(|e| format!("Failed to execute Python scraper: {}", e))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Python scraper failed: {}", error));
        }

        let json_output = String::from_utf8_lossy(&output.stdout);
        let parsed_events: serde_json::Value = serde_json::from_str(&json_output)
            .map_err(|e| format!("Failed to parse Python scraper output: {}", e))?;

        let mut events = Vec::new();

        if let Some(events_array) = parsed_events.as_array() {
            for event_data in events_array {
                if let Some(event) = self.parse_python_event(event_data) {
                    events.push(event);
                }
            }
        }

        println!("✅ Successfully parsed {} events from Python scraper", events.len());
        Ok(events)
    }

    fn parse_python_event(&self, event_data: &serde_json::Value) -> Option<EconomicEvent> {
        Some(EconomicEvent {
            time: event_data["time"].as_str().unwrap_or("").to_string(),
            currency: event_data["currency"].as_str().unwrap_or("USD").to_string(),
            impact: event_data["importance"].as_str().unwrap_or("Low").to_string(),
            event: event_data["event"].as_str().unwrap_or("").to_string(),
            actual: event_data["actual"].as_str().unwrap_or("-").to_string(),
            forecast: event_data["forecast"].as_str().unwrap_or("-").to_string(),
            previous: event_data["previous"].as_str().unwrap_or("-").to_string(),
            timestamp: event_data["scraped_at"].as_str().unwrap_or(&chrono::Utc::now().to_rfc3339()).to_string(),
        })
    }

    fn parse_forexfactory_json(&self, json_data: &serde_json::Value) -> Result<Vec<EconomicEvent>, String> {
        let mut events = Vec::new();
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();

        if let Some(data_array) = json_data.as_array() {
            for item in data_array {
                // Parse ForexFactory JSON structure
                if let (Some(title), Some(country), Some(date), Some(time)) = (
                    item["title"].as_str(),
                    item["country"].as_str(),
                    item["date"].as_str(),
                    item["time"].as_str()
                ) {
                    // Only include today's events
                    if date == today {
                        let impact = match item["impact"].as_str().unwrap_or("") {
                            "Holiday" => "Low",
                            "Low" => "Low",
                            "Medium" => "Medium",
                            "High" => "High",
                            _ => "Medium"
                        };

                        let event = EconomicEvent {
                            time: time.to_string(),
                            currency: self.country_to_currency(country),
                            impact: impact.to_string(),
                            event: title.to_string(),
                            actual: item["actual"].as_str().unwrap_or("-").to_string(),
                            forecast: item["forecast"].as_str().unwrap_or("-").to_string(),
                            previous: item["previous"].as_str().unwrap_or("-").to_string(),
                            timestamp: chrono::Utc::now().to_rfc3339(),
                        };

                        events.push(event);
                    }
                }
            }
        }

        println!("📊 Parsed {} ForexFactory events for today", events.len());
        Ok(events)
    }

    fn country_to_currency(&self, country: &str) -> String {
        match country {
            "USD" | "United States" => "USD",
            "EUR" | "European Union" | "Germany" | "France" => "EUR",
            "GBP" | "United Kingdom" => "GBP",
            "JPY" | "Japan" => "JPY",
            "CAD" | "Canada" => "CAD",
            "AUD" | "Australia" => "AUD",
            "CHF" | "Switzerland" => "CHF",
            "NZD" | "New Zealand" => "NZD",
            _ => "USD" // Default to USD
        }.to_string()
    }

    fn parse_tradingview_html(&self, html: &str) -> Result<Vec<EconomicEvent>, String> {
        println!("🔍 Parsing TradingView HTML...");

        let document = Html::parse_document(html);
        let mut events = Vec::new();

        // TradingView uses dynamic loading, so we'll look for data in script tags
        let script_selector = Selector::parse("script").unwrap();

        for script in document.select(&script_selector) {
            let script_content = script.text().collect::<String>();

            // Look for JSON data embedded in the page
            if script_content.contains("window.__initialData__") || script_content.contains("economic-calendar") {
                // Try to extract JSON data
                if let Some(json_start) = script_content.find('[') {
                    if let Some(json_end) = script_content.rfind(']') {
                        let json_str = &script_content[json_start..=json_end];
                        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(json_str) {
                            if let Some(arr) = parsed.as_array() {
                                for item in arr {
                                    if let Some(event) = self.parse_tradingview_item(item) {
                                        events.push(event);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // If no events found in scripts, try table parsing
        if events.is_empty() {
            println!("⚠️ No events found in scripts, trying table parsing...");

            // TradingView calendar table selectors
            let selectors = vec![
                "div[class*='calendar']",
                "table[class*='calendar']",
                "div[class*='event']",
                "tr[class*='calendar-row']",
                "div[data-name='calendar-event']",
            ];

            for selector_str in selectors {
                if let Ok(selector) = Selector::parse(selector_str) {
                    let elements: Vec<_> = document.select(&selector).collect();
                    if !elements.is_empty() {
                        println!("✅ Found {} elements with selector '{}'", elements.len(), selector_str);
                        for element in elements {
                            if let Some(event) = self.parse_tradingview_element(&element) {
                                events.push(event);
                            }
                        }
                        break;
                    }
                }
            }
        }

        // If still no events, return empty (no fake data)
        if events.is_empty() {
            println!("❌ Unable to fetch real economic events from TradingView");
        }

        println!("📊 Total {} economic events parsed", events.len());
        Ok(events)
    }

    fn parse_tradingview_item(&self, item: &serde_json::Value) -> Option<EconomicEvent> {
        // Parse JSON format from TradingView
        let title = item["title"].as_str()
            .or_else(|| item["event"].as_str())
            .or_else(|| item["name"].as_str())?.to_string();

        let country = item["country"].as_str()
            .or_else(|| item["currency"].as_str())
            .unwrap_or("").to_string();

        let time = item["time"].as_str()
            .or_else(|| item["date"].as_str())
            .unwrap_or("").to_string();

        let impact = item["importance"].as_str()
            .or_else(|| item["impact"].as_str())
            .unwrap_or("Low").to_string();

        let actual = item["actual"].as_str().unwrap_or("-").to_string();
        let forecast = item["forecast"].as_str().unwrap_or("-").to_string();
        let previous = item["previous"].as_str().unwrap_or("-").to_string();

        if title.is_empty() {
            return None;
        }

        Some(EconomicEvent {
            time,
            currency: country,
            impact: self.normalize_impact(&impact),
            event: title,
            actual,
            forecast,
            previous,
            timestamp: Utc::now().to_rfc3339(),
        })
    }

    fn parse_tradingview_element(&self, element: &scraper::ElementRef) -> Option<EconomicEvent> {
        // Parse HTML element from TradingView
        let text = element.text().collect::<String>();

        // Basic parsing - this would need refinement based on actual HTML structure
        if text.len() > 10 {
            Some(EconomicEvent {
                time: "TBD".to_string(),
                currency: "USD".to_string(),
                impact: "Medium".to_string(),
                event: text.trim().to_string(),
                actual: "-".to_string(),
                forecast: "-".to_string(),
                previous: "-".to_string(),
                timestamp: Utc::now().to_rfc3339(),
            })
        } else {
            None
        }
    }

    fn normalize_impact(&self, impact: &str) -> String {
        match impact.to_lowercase().as_str() {
            "high" | "3" | "red" => "High".to_string(),
            "medium" | "2" | "orange" | "yellow" => "Medium".to_string(),
            "low" | "1" | "green" => "Low".to_string(),
            _ => "Low".to_string(),
        }
    }

    fn parse_calendar_html(&self, html: &str) -> Result<Vec<EconomicEvent>, String> {
        let document = Html::parse_document(html);
        let mut events = Vec::new();

        // investing.com의 경제달력 테이블 선택자
        let _table_selector = Selector::parse("table#economicCalendarData, .js-event-item, tr.js-event-item").unwrap();
        let _row_selector = Selector::parse("tr").unwrap();

        println!("🔍 HTML 파싱 시작...");

        // 대체 선택자들을 시도
        let selectors_to_try = vec![
            "tr.js-event-item",
            ".economicCalendar__event",
            "tr[data-event-datetime]",
            "tbody tr",
            ".calendar-row",
        ];

        for selector_str in selectors_to_try {
            if let Ok(selector) = Selector::parse(selector_str) {
                let rows: Vec<_> = document.select(&selector).collect();
                if !rows.is_empty() {
                    println!("✅ 선택자 '{}' 로 {} 개의 행 발견", selector_str, rows.len());

                    for row in rows {
                        if let Some(event) = self.parse_event_row(&row) {
                            events.push(event);
                        }
                    }
                    break;
                }
            }
        }

        // 만약 위의 방법으로 이벤트를 찾지 못했다면, 실제 HTML 내용을 분석
        if events.is_empty() {
            println!("⚠️ 표준 선택자로 이벤트를 찾지 못함. HTML 내용 분석...");

            // HTML 내용의 일부를 출력하여 디버깅
            let html_preview = &html[..std::cmp::min(1000, html.len())];
            println!("HTML 미리보기: {}", html_preview);

            // 실제 데이터가 없으면 빈 벡터 반환 (가짜 데이터 대신)
            println!("❌ 실제 경제 이벤트 데이터를 가져올 수 없음");
        }

        println!("📊 총 {} 개의 경제 이벤트 파싱 완료", events.len());
        Ok(events)
    }

    fn parse_event_row(&self, row: &scraper::ElementRef) -> Option<EconomicEvent> {
        // 다양한 셀 선택자 시도
        let cell_selectors = vec![
            "td",
            ".calendar-cell",
            "span",
            "div",
        ];

        let mut cells = Vec::new();
        for selector_str in cell_selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                cells = row.select(&selector).collect();
                if cells.len() >= 6 {
                    break;
                }
            }
        }

        if cells.len() < 6 {
            return None;
        }

        // 데이터 추출
        let time = cells[0].text().collect::<String>().trim().to_string();
        let currency = cells[1].text().collect::<String>().trim().to_string();
        let impact = self.extract_impact(&cells[2]);
        let event = cells[3].text().collect::<String>().trim().to_string();
        let actual = cells[4].text().collect::<String>().trim().to_string();
        let forecast = cells[5].text().collect::<String>().trim().to_string();
        let previous = if cells.len() > 6 {
            cells[6].text().collect::<String>().trim().to_string()
        } else {
            "-".to_string()
        };

        // 빈 이벤트는 제외
        if event.is_empty() || event.len() < 3 {
            return None;
        }

        Some(EconomicEvent {
            time,
            currency,
            impact,
            event,
            actual,
            forecast,
            previous,
            timestamp: Utc::now().to_rfc3339(),
        })
    }

    fn extract_impact(&self, cell: &scraper::ElementRef) -> String {
        // 임팩트는 보통 class 이름이나 특별한 아이콘으로 표시됨
        let html = cell.html();

        if html.contains("high") || html.contains("red") {
            "High".to_string()
        } else if html.contains("medium") || html.contains("orange") || html.contains("yellow") {
            "Medium".to_string()
        } else if html.contains("low") || html.contains("green") {
            "Low".to_string()
        } else {
            "Unknown".to_string()
        }
    }


    // 특정 통화의 이벤트만 필터링
    pub fn filter_by_currency(&self, events: &[EconomicEvent], currencies: &[&str]) -> Vec<EconomicEvent> {
        events.iter()
            .filter(|event| currencies.contains(&event.currency.as_str()))
            .cloned()
            .collect()
    }

    // 영향도로 필터링
    pub fn filter_by_impact(&self, events: &[EconomicEvent], impacts: &[&str]) -> Vec<EconomicEvent> {
        events.iter()
            .filter(|event| impacts.contains(&event.impact.as_str()))
            .cloned()
            .collect()
    }
}