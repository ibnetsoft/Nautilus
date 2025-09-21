use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::Result;
use chrono::{Utc, Timelike, Datelike};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoTradingConfig {
    pub enabled: bool,
    pub max_daily_loss: f64,
    pub max_position_size: f64,
    pub risk_per_trade: f64, // Percentage of account
    pub min_signal_strength: f64, // Minimum signal strength to trade
    pub allowed_symbols: Vec<String>,
    pub trading_hours: TradingHours,
    pub emergency_stop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingHours {
    pub start_hour: u32,
    pub end_hour: u32,
    pub enabled_days: Vec<u32>, // 1=Monday, 7=Sunday
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRequest {
    pub symbol: String,
    pub trade_type: TradeType,
    pub volume: f64,
    pub price: f64,
    pub stop_loss: Option<f64>,
    pub take_profit: Option<f64>,
    pub comment: String,
    pub signal_strength: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TradeType {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeResult {
    pub success: bool,
    pub ticket: Option<u64>,
    pub message: String,
    pub executed_price: Option<f64>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskManagement {
    pub daily_loss: f64,
    pub daily_profit: f64,
    pub open_positions: u32,
    pub consecutive_losses: u32,
    pub last_trade_time: Option<String>,
    pub emergency_stop_triggered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MT5Connection {
    pub server: String,
    pub login: u64,
    pub password: String,
    pub connected: bool,
    pub last_ping: Option<String>,
}

#[derive(Clone)]
pub struct AutoTradingSystem {
    pub config: AutoTradingConfig,
    pub risk_management: RiskManagement,
    pub mt5_connection: Option<MT5Connection>,
    pub active_trades: HashMap<u64, TradeRequest>,
    pub trade_history: Vec<TradeResult>,
}

impl Default for AutoTradingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_daily_loss: 100.0, // $100 max loss per day
            max_position_size: 0.1, // 0.1 lots max
            risk_per_trade: 1.0, // 1% of account per trade
            min_signal_strength: 70.0, // Minimum 70% signal strength
            allowed_symbols: vec!["XAUUSD".to_string(), "EURUSD".to_string()],
            trading_hours: TradingHours {
                start_hour: 1, // 01:00 UTC
                end_hour: 22,  // 22:00 UTC
                enabled_days: vec![1, 2, 3, 4, 5], // Monday to Friday
            },
            emergency_stop: false,
        }
    }
}

impl Default for RiskManagement {
    fn default() -> Self {
        Self {
            daily_loss: 0.0,
            daily_profit: 0.0,
            open_positions: 0,
            consecutive_losses: 0,
            last_trade_time: None,
            emergency_stop_triggered: false,
        }
    }
}

impl AutoTradingSystem {
    pub fn new() -> Self {
        Self {
            config: AutoTradingConfig::default(),
            risk_management: RiskManagement::default(),
            mt5_connection: None,
            active_trades: HashMap::new(),
            trade_history: Vec::new(),
        }
    }

    pub async fn initialize_mt5_connection(&mut self, server: String, login: u64, password: String) -> Result<bool> {
        println!("🔌 Initializing MT5 connection...");

        // Create MT5 connection
        let connection = MT5Connection {
            server: server.clone(),
            login,
            password: password.clone(),
            connected: false,
            last_ping: None,
        };

        // Try to connect to MT5 via file-based communication
        match self.test_mt5_connection(&connection).await {
            Ok(_) => {
                self.mt5_connection = Some(MT5Connection {
                    connected: true,
                    last_ping: Some(Utc::now().to_rfc3339()),
                    ..connection
                });
                println!("✅ MT5 connection established successfully");
                Ok(true)
            }
            Err(e) => {
                println!("❌ MT5 connection failed: {}", e);
                self.mt5_connection = Some(connection);
                Ok(false)
            }
        }
    }

    async fn test_mt5_connection(&self, connection: &MT5Connection) -> Result<()> {
        // Test connection by writing a test command and checking response
        let test_command = serde_json::json!({
            "action": "test_connection",
            "login": connection.login,
            "server": connection.server,
            "timestamp": Utc::now().to_rfc3339()
        });

        // Write to MT5 command file
        let command_path = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\auto_trade_commands.json";
        tokio::fs::write(command_path, test_command.to_string()).await?;

        // Wait for response
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

        // Check for response file
        let response_path = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\auto_trade_response.json";
        if tokio::fs::metadata(response_path).await.is_ok() {
            let response = tokio::fs::read_to_string(response_path).await?;
            let response_json: serde_json::Value = serde_json::from_str(&response)?;

            if response_json["status"] == "connected" {
                return Ok(());
            }
        }

        Err(anyhow::anyhow!("MT5 connection test failed"))
    }

    pub async fn execute_trade(&mut self, trade_request: TradeRequest) -> Result<TradeResult> {
        println!("🔄 Processing trade request: {} {} {}",
            trade_request.symbol,
            match trade_request.trade_type {
                TradeType::Buy => "BUY",
                TradeType::Sell => "SELL",
            },
            trade_request.volume
        );

        // Check if trading is enabled
        if !self.config.enabled {
            return Ok(TradeResult {
                success: false,
                ticket: None,
                message: "Auto trading is disabled".to_string(),
                executed_price: None,
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        // Risk management checks
        if let Err(risk_error) = self.check_risk_management(&trade_request) {
            return Ok(TradeResult {
                success: false,
                ticket: None,
                message: format!("Risk management blocked trade: {}", risk_error),
                executed_price: None,
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        // Check trading hours
        if !self.is_trading_time_allowed() {
            return Ok(TradeResult {
                success: false,
                ticket: None,
                message: "Outside trading hours".to_string(),
                executed_price: None,
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        // Execute the trade via MT5
        match self.send_trade_to_mt5(&trade_request).await {
            Ok(result) => {
                if result.success {
                    // Update risk management
                    self.risk_management.open_positions += 1;
                    self.risk_management.last_trade_time = Some(Utc::now().to_rfc3339());

                    // Store active trade
                    if let Some(ticket) = result.ticket {
                        self.active_trades.insert(ticket, trade_request);
                    }
                }

                // Store in trade history
                self.trade_history.push(result.clone());

                Ok(result)
            }
            Err(e) => {
                let error_result = TradeResult {
                    success: false,
                    ticket: None,
                    message: format!("Trade execution failed: {}", e),
                    executed_price: None,
                    timestamp: Utc::now().to_rfc3339(),
                };

                self.trade_history.push(error_result.clone());
                Ok(error_result)
            }
        }
    }

    async fn send_trade_to_mt5(&self, trade_request: &TradeRequest) -> Result<TradeResult> {
        if self.mt5_connection.is_none() || !self.mt5_connection.as_ref().unwrap().connected {
            return Err(anyhow::anyhow!("MT5 not connected"));
        }

        // Create trade command for MT5
        let trade_command = serde_json::json!({
            "action": "open_trade",
            "symbol": trade_request.symbol,
            "trade_type": match trade_request.trade_type {
                TradeType::Buy => "BUY",
                TradeType::Sell => "SELL",
            },
            "volume": trade_request.volume,
            "price": trade_request.price,
            "stop_loss": trade_request.stop_loss,
            "take_profit": trade_request.take_profit,
            "comment": trade_request.comment,
            "timestamp": Utc::now().to_rfc3339()
        });

        // Write command to MT5 file
        let command_path = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\auto_trade_commands.json";
        tokio::fs::write(command_path, trade_command.to_string()).await?;

        // Wait for MT5 response
        let mut attempts = 0;
        while attempts < 30 { // Wait up to 30 seconds
            tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

            let response_path = "C:\\Users\\Pc\\AppData\\Roaming\\MetaQuotes\\Terminal\\Common\\Files\\auto_trade_response.json";
            if let Ok(response_content) = tokio::fs::read_to_string(response_path).await {
                if let Ok(response_json) = serde_json::from_str::<serde_json::Value>(&response_content) {
                    // Check if this response matches our request
                    if response_json["action"] == "open_trade" &&
                       response_json["symbol"] == trade_request.symbol {

                        let success = response_json["success"].as_bool().unwrap_or(false);
                        let ticket = response_json["ticket"].as_u64();
                        let message = response_json["message"].as_str().unwrap_or("Unknown").to_string();
                        let executed_price = response_json["executed_price"].as_f64();

                        return Ok(TradeResult {
                            success,
                            ticket,
                            message,
                            executed_price,
                            timestamp: Utc::now().to_rfc3339(),
                        });
                    }
                }
            }

            attempts += 1;
        }

        Err(anyhow::anyhow!("MT5 response timeout"))
    }

    fn check_risk_management(&self, trade_request: &TradeRequest) -> Result<()> {
        // Check emergency stop
        if self.config.emergency_stop || self.risk_management.emergency_stop_triggered {
            return Err(anyhow::anyhow!("Emergency stop activated"));
        }

        // Check daily loss limit
        if self.risk_management.daily_loss >= self.config.max_daily_loss {
            return Err(anyhow::anyhow!("Daily loss limit reached: ${:.2}", self.risk_management.daily_loss));
        }

        // Check position size
        if trade_request.volume > self.config.max_position_size {
            return Err(anyhow::anyhow!("Position size too large: {} > {}", trade_request.volume, self.config.max_position_size));
        }

        // Check signal strength
        if trade_request.signal_strength < self.config.min_signal_strength {
            return Err(anyhow::anyhow!("Signal strength too weak: {:.1}% < {:.1}%",
                trade_request.signal_strength, self.config.min_signal_strength));
        }

        // Check allowed symbols
        if !self.config.allowed_symbols.contains(&trade_request.symbol) {
            return Err(anyhow::anyhow!("Symbol not allowed: {}", trade_request.symbol));
        }

        // Check consecutive losses
        if self.risk_management.consecutive_losses >= 5 {
            return Err(anyhow::anyhow!("Too many consecutive losses: {}", self.risk_management.consecutive_losses));
        }

        Ok(())
    }

    fn is_trading_time_allowed(&self) -> bool {
        let now = Utc::now();
        let hour = now.hour();
        let weekday = now.weekday().number_from_monday();

        // Check if day is allowed
        if !self.config.trading_hours.enabled_days.contains(&weekday) {
            return false;
        }

        // Check if hour is allowed
        hour >= self.config.trading_hours.start_hour && hour <= self.config.trading_hours.end_hour
    }

    pub fn update_config(&mut self, new_config: AutoTradingConfig) {
        println!("⚙️ Updating auto trading configuration");
        self.config = new_config;
    }

    pub fn emergency_stop(&mut self) {
        println!("🚨 EMERGENCY STOP ACTIVATED");
        self.config.emergency_stop = true;
        self.risk_management.emergency_stop_triggered = true;
    }

    pub fn reset_daily_stats(&mut self) {
        self.risk_management.daily_loss = 0.0;
        self.risk_management.daily_profit = 0.0;
        self.risk_management.consecutive_losses = 0;
    }

    pub fn get_status(&self) -> serde_json::Value {
        serde_json::json!({
            "enabled": self.config.enabled,
            "connected": self.mt5_connection.as_ref().map(|c| c.connected).unwrap_or(false),
            "risk_management": self.risk_management,
            "active_trades": self.active_trades.len(),
            "total_trades_today": self.trade_history.len(),
            "emergency_stop": self.config.emergency_stop
        })
    }
}