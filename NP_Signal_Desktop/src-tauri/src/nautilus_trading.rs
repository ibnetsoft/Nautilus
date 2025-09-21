use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio::sync::Mutex;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoTradeConfig {
    pub symbol: String,
    pub condition: TradeCondition,
    pub action: TradeAction,
    pub volume: f64,
    pub stop_loss: Option<f64>,
    pub take_profit: Option<f64>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeCondition {
    PriceAbove(f64),
    PriceBelow(f64),
    RsiAbove(f64),
    RsiBelow(f64),
    MacdCross,
    BollingerBandBreak,
    NaturalLanguage(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeAction {
    Buy,
    Sell,
    ClosePosition,
    ModifyStopLoss(f64),
    ModifyTakeProfit(f64),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalIndicators {
    pub rsi: Option<f64>,
    pub macd: MacdData,
    pub bollinger_bands: BollingerBands,
    pub support_resistance: Vec<f64>,
    pub trend_direction: TrendDirection,
    pub volatility: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacdData {
    pub macd_line: f64,
    pub signal_line: f64,
    pub histogram: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BollingerBands {
    pub upper: f64,
    pub middle: f64,
    pub lower: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrendDirection {
    Bullish,
    Bearish,
    Neutral,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertConfig {
    pub price_alerts: Vec<PriceAlert>,
    pub loss_warning: Option<f64>,
    pub news_alerts: bool,
    pub volatility_alerts: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceAlert {
    pub symbol: String,
    pub target_price: f64,
    pub alert_type: AlertType,
    pub message: String,
    pub triggered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertType {
    Above,
    Below,
    CrossUp,
    CrossDown,
}

#[derive(Clone)]
pub struct NautilusTrading {
    auto_trades: Arc<Mutex<Vec<AutoTradeConfig>>>,
    indicators_cache: Arc<Mutex<HashMap<String, TechnicalIndicators>>>,
    alerts: Arc<Mutex<AlertConfig>>,
    positions_bridge: Arc<Mutex<HashMap<String, PositionData>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionData {
    pub ticket: String,
    pub symbol: String,
    pub volume: f64,
    pub open_price: f64,
    pub current_price: f64,
    pub profit: f64,
    pub swap: f64,
    pub commission: f64,
    pub open_time: DateTime<Utc>,
    pub sl: Option<f64>,
    pub tp: Option<f64>,
}

impl NautilusTrading {
    pub fn new() -> Self {
        Self {
            auto_trades: Arc::new(Mutex::new(Vec::new())),
            indicators_cache: Arc::new(Mutex::new(HashMap::new())),
            alerts: Arc::new(Mutex::new(AlertConfig {
                price_alerts: Vec::new(),
                loss_warning: None,
                news_alerts: false,
                volatility_alerts: false,
            })),
            positions_bridge: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    // 자연어 명령 처리 (ChatGPT 연동)
    pub async fn process_natural_language_command(&self, command: &str, chatgpt_client: &crate::chatgpt_api::ChatGPTClient) -> Result<String> {
        println!("🤖 Processing natural language command: {}", command);

        // ChatGPT를 통한 명령 분석
        let prompt = format!(
            "Analyze this trading command and extract JSON with fields: action (buy/sell/close), symbol, volume, sl (optional), tp (optional). Command: {}

            Examples:
            'Buy 0.1 lot of XAUUSD' -> {{\"action\":\"buy\",\"symbol\":\"XAUUSD\",\"volume\":0.1}}
            'Sell gold with 50 pip stop loss' -> {{\"action\":\"sell\",\"symbol\":\"XAUUSD\",\"sl\":50}}
            '금 매수' -> {{\"action\":\"buy\",\"symbol\":\"XAUUSD\",\"volume\":0.01}}

            Return ONLY valid JSON.",
            command
        );

        let response = chatgpt_client.chat(&prompt).await.map_err(|e| anyhow::anyhow!(e))?;

        // Parse the trade command from ChatGPT response
        if let Ok(trade_data) = serde_json::from_str::<serde_json::Value>(&response) {
            let action = trade_data["action"].as_str().unwrap_or("unknown");
            let symbol = trade_data["symbol"].as_str().unwrap_or("XAUUSD");
            let volume = trade_data["volume"].as_f64().unwrap_or(0.01);

            match action {
                "buy" => {
                    self.execute_buy_order(symbol, volume).await?;
                    Ok(format!("✅ Buy order executed: {} {} lots", symbol, volume))
                }
                "sell" => {
                    self.execute_sell_order(symbol, volume).await?;
                    Ok(format!("✅ Sell order executed: {} {} lots", symbol, volume))
                }
                "close" => {
                    self.close_positions(symbol).await?;
                    Ok(format!("✅ Closed all {} positions", symbol))
                }
                _ => Ok("❌ Unable to understand the command".to_string())
            }
        } else {
            Ok("❌ Failed to parse trading command".to_string())
        }
    }

    // 조건부 자동거래 추가
    pub async fn add_auto_trade(&self, config: AutoTradeConfig) -> Result<()> {
        let mut trades = self.auto_trades.lock().await;
        trades.push(config);
        println!("✅ Auto trade condition added");
        Ok(())
    }

    // 조건 체크 및 자동 실행
    pub async fn check_auto_trade_conditions(&self, current_prices: HashMap<String, f64>) -> Result<Vec<String>> {
        let trades = self.auto_trades.lock().await.clone();
        let mut executed = Vec::new();

        for trade in trades.iter() {
            if !trade.enabled {
                continue;
            }

            let price = current_prices.get(&trade.symbol);
            if price.is_none() {
                continue;
            }

            let should_execute = match &trade.condition {
                TradeCondition::PriceAbove(target) => price.unwrap() > target,
                TradeCondition::PriceBelow(target) => price.unwrap() < target,
                TradeCondition::RsiAbove(level) => {
                    if let Some(indicators) = self.get_indicators(&trade.symbol).await {
                        indicators.rsi.unwrap_or(50.0) > *level
                    } else {
                        false
                    }
                }
                TradeCondition::RsiBelow(level) => {
                    if let Some(indicators) = self.get_indicators(&trade.symbol).await {
                        indicators.rsi.unwrap_or(50.0) < *level
                    } else {
                        false
                    }
                }
                TradeCondition::MacdCross => {
                    if let Some(indicators) = self.get_indicators(&trade.symbol).await {
                        indicators.macd.macd_line > indicators.macd.signal_line
                    } else {
                        false
                    }
                }
                TradeCondition::BollingerBandBreak => {
                    if let Some(indicators) = self.get_indicators(&trade.symbol).await {
                        let p = price.unwrap();
                        *p > indicators.bollinger_bands.upper || *p < indicators.bollinger_bands.lower
                    } else {
                        false
                    }
                }
                _ => false,
            };

            if should_execute {
                match &trade.action {
                    TradeAction::Buy => {
                        self.execute_buy_order(&trade.symbol, trade.volume).await?;
                        executed.push(format!("Auto BUY {} @ {}", trade.symbol, price.unwrap()));
                    }
                    TradeAction::Sell => {
                        self.execute_sell_order(&trade.symbol, trade.volume).await?;
                        executed.push(format!("Auto SELL {} @ {}", trade.symbol, price.unwrap()));
                    }
                    _ => {}
                }
            }
        }

        Ok(executed)
    }

    // RSI 계산
    pub fn calculate_rsi(prices: &[f64], period: usize) -> f64 {
        if prices.len() < period + 1 {
            return 50.0;
        }

        let mut gains = 0.0;
        let mut losses = 0.0;

        for i in 1..=period {
            let diff = prices[i] - prices[i - 1];
            if diff > 0.0 {
                gains += diff;
            } else {
                losses += diff.abs();
            }
        }

        let avg_gain = gains / period as f64;
        let avg_loss = losses / period as f64;

        if avg_loss == 0.0 {
            return 100.0;
        }

        let rs = avg_gain / avg_loss;
        100.0 - (100.0 / (1.0 + rs))
    }

    // MACD 계산
    pub fn calculate_macd(prices: &[f64]) -> MacdData {
        let ema_12 = Self::calculate_ema(prices, 12);
        let ema_26 = Self::calculate_ema(prices, 26);
        let macd_line = ema_12 - ema_26;

        // Simplified signal line (9-period EMA of MACD)
        let signal_line = macd_line * 0.9;
        let histogram = macd_line - signal_line;

        MacdData {
            macd_line,
            signal_line,
            histogram,
        }
    }

    // EMA 계산
    fn calculate_ema(prices: &[f64], period: usize) -> f64 {
        if prices.is_empty() {
            return 0.0;
        }

        let multiplier = 2.0 / (period as f64 + 1.0);
        let mut ema = prices[0];

        for price in prices.iter().skip(1) {
            ema = (price - ema) * multiplier + ema;
        }

        ema
    }

    // 볼린저 밴드 계산
    pub fn calculate_bollinger_bands(prices: &[f64], period: usize, std_dev: f64) -> BollingerBands {
        if prices.len() < period {
            return BollingerBands {
                upper: 0.0,
                middle: 0.0,
                lower: 0.0,
            };
        }

        let recent_prices = &prices[prices.len() - period..];
        let middle = recent_prices.iter().sum::<f64>() / period as f64;

        let variance = recent_prices
            .iter()
            .map(|p| (p - middle).powi(2))
            .sum::<f64>() / period as f64;

        let std = variance.sqrt();

        BollingerBands {
            upper: middle + (std_dev * std),
            middle,
            lower: middle - (std_dev * std),
        }
    }

    // 지지/저항선 계산
    pub fn calculate_support_resistance(prices: &[f64]) -> Vec<f64> {
        if prices.len() < 20 {
            return Vec::new();
        }

        let mut levels = Vec::new();

        // Find local maxima and minima
        for i in 1..prices.len() - 1 {
            if prices[i] > prices[i - 1] && prices[i] > prices[i + 1] {
                levels.push(prices[i]); // Resistance
            } else if prices[i] < prices[i - 1] && prices[i] < prices[i + 1] {
                levels.push(prices[i]); // Support
            }
        }

        levels.sort_by(|a, b| a.partial_cmp(b).unwrap());
        levels.dedup();
        levels
    }

    // 트렌드 방향 판단
    pub fn determine_trend(prices: &[f64]) -> TrendDirection {
        if prices.len() < 20 {
            return TrendDirection::Neutral;
        }

        let short_ma = Self::calculate_ema(&prices[prices.len() - 10..], 10);
        let long_ma = Self::calculate_ema(&prices[prices.len() - 20..], 20);

        if short_ma > long_ma * 1.01 {
            TrendDirection::Bullish
        } else if short_ma < long_ma * 0.99 {
            TrendDirection::Bearish
        } else {
            TrendDirection::Neutral
        }
    }

    // 변동성 계산
    pub fn calculate_volatility(prices: &[f64]) -> f64 {
        if prices.len() < 2 {
            return 0.0;
        }

        let returns: Vec<f64> = prices
            .windows(2)
            .map(|w| (w[1] / w[0] - 1.0) * 100.0)
            .collect();

        let mean = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance = returns
            .iter()
            .map(|r| (r - mean).powi(2))
            .sum::<f64>() / returns.len() as f64;

        variance.sqrt()
    }

    // 지표 업데이트
    pub async fn update_indicators(&self, symbol: &str, prices: Vec<f64>) -> Result<TechnicalIndicators> {
        let indicators = TechnicalIndicators {
            rsi: Some(Self::calculate_rsi(&prices, 14)),
            macd: Self::calculate_macd(&prices),
            bollinger_bands: Self::calculate_bollinger_bands(&prices, 20, 2.0),
            support_resistance: Self::calculate_support_resistance(&prices),
            trend_direction: Self::determine_trend(&prices),
            volatility: Self::calculate_volatility(&prices),
        };

        let mut cache = self.indicators_cache.lock().await;
        cache.insert(symbol.to_string(), indicators.clone());

        Ok(indicators)
    }

    // 지표 조회
    async fn get_indicators(&self, symbol: &str) -> Option<TechnicalIndicators> {
        let cache = self.indicators_cache.lock().await;
        cache.get(symbol).cloned()
    }

    // 가격 알림 설정
    pub async fn add_price_alert(&self, alert: PriceAlert) -> Result<()> {
        let mut config = self.alerts.lock().await;
        config.price_alerts.push(alert);
        println!("✅ Price alert added");
        Ok(())
    }

    // 알림 체크
    pub async fn check_alerts(&self, current_prices: HashMap<String, f64>) -> Result<Vec<String>> {
        let mut alerts_triggered = Vec::new();
        let mut config = self.alerts.lock().await;

        for alert in config.price_alerts.iter_mut() {
            if alert.triggered {
                continue;
            }

            if let Some(price) = current_prices.get(&alert.symbol) {
                let should_trigger = match alert.alert_type {
                    AlertType::Above => *price > alert.target_price,
                    AlertType::Below => *price < alert.target_price,
                    _ => false,
                };

                if should_trigger {
                    alert.triggered = true;
                    alerts_triggered.push(format!(
                        "🔔 {} reached {:.2} (target: {:.2}): {}",
                        alert.symbol, price, alert.target_price, alert.message
                    ));
                }
            }
        }

        // Check loss warning
        if let Some(max_loss) = config.loss_warning {
            let positions = self.positions_bridge.lock().await;
            for (_, pos) in positions.iter() {
                if pos.profit < -max_loss {
                    alerts_triggered.push(format!(
                        "⚠️ WARNING: {} position loss exceeds limit: {:.2}",
                        pos.symbol, pos.profit
                    ));
                }
            }
        }

        Ok(alerts_triggered)
    }

    // MT5 포지션 동기화
    pub async fn sync_mt5_positions(&self, positions: Vec<PositionData>) -> Result<()> {
        let mut bridge = self.positions_bridge.lock().await;
        bridge.clear();

        for pos in positions {
            bridge.insert(pos.ticket.clone(), pos);
        }

        println!("✅ Synced {} MT5 positions", bridge.len());
        Ok(())
    }

    // 실시간 P&L 계산
    pub async fn calculate_total_pnl(&self) -> Result<f64> {
        let positions = self.positions_bridge.lock().await;
        let total_pnl = positions.values().map(|p| p.profit).sum();
        Ok(total_pnl)
    }

    // 거래 성과 분석
    pub async fn analyze_performance(&self) -> Result<PerformanceReport> {
        let positions = self.positions_bridge.lock().await;

        let total_positions = positions.len();
        let winning_positions = positions.values().filter(|p| p.profit > 0.0).count();
        let losing_positions = positions.values().filter(|p| p.profit < 0.0).count();

        let total_profit: f64 = positions.values().filter(|p| p.profit > 0.0).map(|p| p.profit).sum();
        let total_loss: f64 = positions.values().filter(|p| p.profit < 0.0).map(|p| p.profit).sum();

        let win_rate = if total_positions > 0 {
            (winning_positions as f64 / total_positions as f64) * 100.0
        } else {
            0.0
        };

        Ok(PerformanceReport {
            total_positions,
            winning_positions,
            losing_positions,
            total_profit,
            total_loss,
            net_profit: total_profit + total_loss,
            win_rate,
            profit_factor: if total_loss != 0.0 { total_profit / total_loss.abs() } else { 0.0 },
        })
    }

    // Helper methods for order execution
    async fn execute_buy_order(&self, symbol: &str, volume: f64) -> Result<()> {
        println!("📈 Executing BUY order: {} {} lots", symbol, volume);
        // MT5 integration would go here
        Ok(())
    }

    async fn execute_sell_order(&self, symbol: &str, volume: f64) -> Result<()> {
        println!("📉 Executing SELL order: {} {} lots", symbol, volume);
        // MT5 integration would go here
        Ok(())
    }

    async fn close_positions(&self, symbol: &str) -> Result<()> {
        println!("🔒 Closing all {} positions", symbol);
        // MT5 integration would go here
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceReport {
    pub total_positions: usize,
    pub winning_positions: usize,
    pub losing_positions: usize,
    pub total_profit: f64,
    pub total_loss: f64,
    pub net_profit: f64,
    pub win_rate: f64,
    pub profit_factor: f64,
}