use serde::{Deserialize, Serialize};
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalIndicators {
    pub symbol: String,
    pub timestamp: String,

    // 가격 데이터
    pub current_price: f64,
    pub high_24h: f64,
    pub low_24h: f64,
    pub volume_24h: f64,

    // 트렌드 지표
    pub rsi: Option<f64>,
    pub macd: Option<MacdData>,
    pub bollinger_bands: Option<BollingerBands>,
    pub moving_averages: Option<MovingAverages>,

    // 지지/저항선
    pub support_levels: Vec<f64>,
    pub resistance_levels: Vec<f64>,

    // 추가 지표들
    pub stochastic: Option<StochasticData>,
    pub williams_r: Option<f64>,
    pub atr: Option<f64>,
    pub adx: Option<f64>,
    pub cci: Option<f64>,

    // 피보나치 리트레이스먼트
    pub fibonacci: Option<FibonacciLevels>,

    // 신호 분석
    pub trend_direction: String,
    pub strength: String,
    pub volatility: f64,
    pub momentum: String,

    // 중요 신호 플래그
    pub critical_signals: Vec<CriticalSignal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacdData {
    pub macd_line: f64,
    pub signal_line: f64,
    pub histogram: f64,
    pub divergence: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BollingerBands {
    pub upper: f64,
    pub middle: f64,
    pub lower: f64,
    pub squeeze: bool,
    pub price_position: String, // "upper", "middle", "lower"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovingAverages {
    pub sma_5: f64,
    pub sma_10: f64,
    pub sma_20: f64,
    pub sma_50: f64,
    pub sma_100: f64,
    pub sma_200: f64,
    pub ema_12: f64,
    pub ema_26: f64,
    pub ema_50: f64,
    pub ema_200: f64,
    pub golden_cross: bool,
    pub death_cross: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StochasticData {
    pub k_percent: f64,
    pub d_percent: f64,
    pub overbought: bool,
    pub oversold: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FibonacciLevels {
    pub level_0: f64,      // 0%
    pub level_236: f64,    // 23.6%
    pub level_382: f64,    // 38.2%
    pub level_500: f64,    // 50%
    pub level_618: f64,    // 61.8%
    pub level_786: f64,    // 78.6%
    pub level_100: f64,    // 100%
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CriticalSignal {
    pub signal_type: String,
    pub message: String,
    pub importance: String, // "high", "medium", "low"
    pub timestamp: String,
    pub value: Option<f64>,
}

pub struct TechnicalAnalyzer;

impl TechnicalAnalyzer {
    pub fn new() -> Self {
        Self
    }

    pub async fn calculate_indicators(&self, symbol: &str, price_data: &[f64]) -> Result<TechnicalIndicators, String> {
        if price_data.len() < 200 {
            return Err("최소 200개의 가격 데이터가 필요합니다".to_string());
        }

        let current_price = price_data[price_data.len() - 1];
        let high_24h = price_data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let low_24h = price_data.iter().fold(f64::INFINITY, |a, &b| a.min(b));

        // RSI 계산
        let rsi = self.calculate_rsi(price_data, 14)?;

        // MACD 계산
        let macd = self.calculate_macd(price_data)?;

        // 볼린저 밴드 계산
        let bollinger_bands = self.calculate_bollinger_bands(price_data, 20, 2.0)?;

        // 이동평균 계산
        let moving_averages = self.calculate_moving_averages(price_data)?;

        // 지지/저항선 계산
        let (support_levels, resistance_levels) = self.calculate_support_resistance(price_data)?;

        // 스토캐스틱 계산
        let stochastic = self.calculate_stochastic(price_data, 14, 3)?;

        // Williams %R 계산
        let williams_r = self.calculate_williams_r(price_data, 14)?;

        // ATR 계산
        let atr = self.calculate_atr(price_data, 14)?;

        // ADX 계산
        let adx = self.calculate_adx(price_data, 14)?;

        // CCI 계산
        let cci = self.calculate_cci(price_data, 20)?;

        // 피보나치 레벨 계산
        let fibonacci = self.calculate_fibonacci_levels(high_24h, low_24h)?;

        // 트렌드 분석
        let trend_direction = self.analyze_trend(&moving_averages, &macd);
        let strength = self.analyze_strength(rsi, &Some(adx));
        let volatility = self.calculate_volatility(price_data);
        let momentum = self.analyze_momentum(&macd, &stochastic);

        // 중요 신호 감지
        let critical_signals = self.detect_critical_signals(
            current_price,
            &rsi,
            &macd,
            &bollinger_bands,
            &moving_averages,
            &support_levels,
            &resistance_levels,
        );

        Ok(TechnicalIndicators {
            symbol: symbol.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            current_price,
            high_24h,
            low_24h,
            volume_24h: 0.0, // 외부에서 제공받아야 함
            rsi: Some(rsi),
            macd: Some(macd),
            bollinger_bands: Some(bollinger_bands),
            moving_averages: Some(moving_averages),
            support_levels,
            resistance_levels,
            stochastic: Some(stochastic),
            williams_r: Some(williams_r),
            atr: Some(atr),
            adx: Some(adx),
            cci: Some(cci),
            fibonacci: Some(fibonacci),
            trend_direction,
            strength,
            volatility,
            momentum,
            critical_signals,
        })
    }

    fn calculate_rsi(&self, prices: &[f64], period: usize) -> Result<f64, String> {
        if prices.len() <= period {
            return Err("RSI 계산을 위한 데이터 부족".to_string());
        }

        let mut gains = Vec::new();
        let mut losses = Vec::new();

        for i in 1..prices.len() {
            let change = prices[i] - prices[i - 1];
            if change > 0.0 {
                gains.push(change);
                losses.push(0.0);
            } else {
                gains.push(0.0);
                losses.push(-change);
            }
        }

        let avg_gain: f64 = gains.iter().rev().take(period).sum::<f64>() / period as f64;
        let avg_loss: f64 = losses.iter().rev().take(period).sum::<f64>() / period as f64;

        if avg_loss == 0.0 {
            return Ok(100.0);
        }

        let rs = avg_gain / avg_loss;
        let rsi = 100.0 - (100.0 / (1.0 + rs));

        Ok(rsi)
    }

    fn calculate_macd(&self, prices: &[f64]) -> Result<MacdData, String> {
        let ema12 = self.calculate_ema(prices, 12)?;
        let ema26 = self.calculate_ema(prices, 26)?;
        let macd_line = ema12 - ema26;

        // 신호선은 MACD의 9일 EMA
        let _macd_values: Vec<f64> = vec![macd_line]; // 실제로는 여러 MACD 값이 필요
        let signal_line = macd_line * 0.9; // 간단한 근사치

        let histogram = macd_line - signal_line;
        let divergence = false; // 실제 구현 시 복잡한 계산 필요

        Ok(MacdData {
            macd_line,
            signal_line,
            histogram,
            divergence,
        })
    }

    fn calculate_ema(&self, prices: &[f64], period: usize) -> Result<f64, String> {
        if prices.len() < period {
            return Err("EMA 계산을 위한 데이터 부족".to_string());
        }

        let multiplier = 2.0 / (period as f64 + 1.0);
        let mut ema = prices[0];

        for price in prices.iter().skip(1) {
            ema = (price - ema) * multiplier + ema;
        }

        Ok(ema)
    }

    fn calculate_sma(&self, prices: &[f64], period: usize) -> Result<f64, String> {
        if prices.len() < period {
            return Err("SMA 계산을 위한 데이터 부족".to_string());
        }

        let sum: f64 = prices.iter().rev().take(period).sum();
        Ok(sum / period as f64)
    }

    fn calculate_bollinger_bands(&self, prices: &[f64], period: usize, std_dev: f64) -> Result<BollingerBands, String> {
        let sma = self.calculate_sma(prices, period)?;

        let recent_prices: Vec<f64> = prices.iter().rev().take(period).cloned().collect();
        let variance: f64 = recent_prices.iter()
            .map(|price| (price - sma).powi(2))
            .sum::<f64>() / period as f64;
        let standard_deviation = variance.sqrt();

        let upper = sma + (standard_deviation * std_dev);
        let lower = sma - (standard_deviation * std_dev);

        let current_price = prices[prices.len() - 1];
        let price_position = if current_price > upper {
            "upper".to_string()
        } else if current_price < lower {
            "lower".to_string()
        } else {
            "middle".to_string()
        };

        let squeeze = (upper - lower) / sma < 0.1; // 10% 미만이면 squeeze

        Ok(BollingerBands {
            upper,
            middle: sma,
            lower,
            squeeze,
            price_position,
        })
    }

    fn calculate_moving_averages(&self, prices: &[f64]) -> Result<MovingAverages, String> {
        let sma_5 = self.calculate_sma(prices, 5)?;
        let sma_10 = self.calculate_sma(prices, 10)?;
        let sma_20 = self.calculate_sma(prices, 20)?;
        let sma_50 = self.calculate_sma(prices, 50)?;
        let sma_100 = self.calculate_sma(prices, 100)?;
        let sma_200 = self.calculate_sma(prices, 200)?;

        let ema_12 = self.calculate_ema(prices, 12)?;
        let ema_26 = self.calculate_ema(prices, 26)?;
        let ema_50 = self.calculate_ema(prices, 50)?;
        let ema_200 = self.calculate_ema(prices, 200)?;

        let golden_cross = sma_50 > sma_200 && prices.len() > 1;
        let death_cross = sma_50 < sma_200 && prices.len() > 1;

        Ok(MovingAverages {
            sma_5, sma_10, sma_20, sma_50, sma_100, sma_200,
            ema_12, ema_26, ema_50, ema_200,
            golden_cross, death_cross,
        })
    }

    fn calculate_support_resistance(&self, prices: &[f64]) -> Result<(Vec<f64>, Vec<f64>), String> {
        let mut support_levels = Vec::new();
        let mut resistance_levels = Vec::new();

        let window_size = 20;

        for i in window_size..(prices.len() - window_size) {
            let window = &prices[(i - window_size)..(i + window_size + 1)];
            let current = prices[i];

            // 지지선: 최저점 근처의 가격들
            if current <= window.iter().fold(f64::INFINITY, |a, &b| a.min(b)) {
                support_levels.push(current);
            }

            // 저항선: 최고점 근처의 가격들
            if current >= window.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)) {
                resistance_levels.push(current);
            }
        }

        // 중복 제거 및 정렬
        support_levels.sort_by(|a, b| a.partial_cmp(b).unwrap());
        resistance_levels.sort_by(|a, b| b.partial_cmp(a).unwrap());

        support_levels.dedup_by(|a, b| (*a - *b).abs() < prices[prices.len() - 1] * 0.005);
        resistance_levels.dedup_by(|a, b| (*a - *b).abs() < prices[prices.len() - 1] * 0.005);

        Ok((support_levels, resistance_levels))
    }

    fn calculate_stochastic(&self, prices: &[f64], k_period: usize, _d_period: usize) -> Result<StochasticData, String> {
        if prices.len() < k_period {
            return Err("스토캐스틱 계산을 위한 데이터 부족".to_string());
        }

        let recent_prices: Vec<f64> = prices.iter().rev().take(k_period).cloned().collect();
        let highest_high = recent_prices.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let lowest_low = recent_prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let current_close = prices[prices.len() - 1];

        let k_percent = if highest_high != lowest_low {
            ((current_close - lowest_low) / (highest_high - lowest_low)) * 100.0
        } else {
            50.0
        };

        let d_percent = k_percent; // 간단한 근사치, 실제로는 K%의 이동평균

        Ok(StochasticData {
            k_percent,
            d_percent,
            overbought: k_percent > 80.0,
            oversold: k_percent < 20.0,
        })
    }

    fn calculate_williams_r(&self, prices: &[f64], period: usize) -> Result<f64, String> {
        if prices.len() < period {
            return Err("Williams %R 계산을 위한 데이터 부족".to_string());
        }

        let recent_prices: Vec<f64> = prices.iter().rev().take(period).cloned().collect();
        let highest_high = recent_prices.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let lowest_low = recent_prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let current_close = prices[prices.len() - 1];

        let williams_r = if highest_high != lowest_low {
            ((highest_high - current_close) / (highest_high - lowest_low)) * -100.0
        } else {
            -50.0
        };

        Ok(williams_r)
    }

    fn calculate_atr(&self, prices: &[f64], period: usize) -> Result<f64, String> {
        if prices.len() < period + 1 {
            return Err("ATR 계산을 위한 데이터 부족".to_string());
        }

        let mut true_ranges = Vec::new();

        for i in 1..prices.len() {
            let high = prices[i];
            let low = prices[i];
            let close_prev = prices[i - 1];

            let tr1 = high - low;
            let tr2 = (high - close_prev).abs();
            let tr3 = (low - close_prev).abs();

            true_ranges.push(tr1.max(tr2).max(tr3));
        }

        let atr: f64 = true_ranges.iter().rev().take(period).sum::<f64>() / period as f64;
        Ok(atr)
    }

    fn calculate_adx(&self, prices: &[f64], period: usize) -> Result<f64, String> {
        // ADX 계산은 매우 복잡하므로 간단한 근사치 사용
        if prices.len() < period * 2 {
            return Err("ADX 계산을 위한 데이터 부족".to_string());
        }

        let mut directional_movements = Vec::new();

        for i in 1..prices.len() {
            let price_change = (prices[i] - prices[i - 1]).abs();
            directional_movements.push(price_change);
        }

        let avg_dm: f64 = directional_movements.iter().rev().take(period).sum::<f64>() / period as f64;
        let adx = (avg_dm / prices[prices.len() - 1] * 100.0).min(100.0);

        Ok(adx)
    }

    fn calculate_cci(&self, prices: &[f64], period: usize) -> Result<f64, String> {
        if prices.len() < period {
            return Err("CCI 계산을 위한 데이터 부족".to_string());
        }

        let sma = self.calculate_sma(prices, period)?;
        let recent_prices: Vec<f64> = prices.iter().rev().take(period).cloned().collect();

        let mean_deviation: f64 = recent_prices.iter()
            .map(|price| (price - sma).abs())
            .sum::<f64>() / period as f64;

        let current_price = prices[prices.len() - 1];
        let cci = if mean_deviation != 0.0 {
            (current_price - sma) / (0.015 * mean_deviation)
        } else {
            0.0
        };

        Ok(cci)
    }

    fn calculate_fibonacci_levels(&self, high: f64, low: f64) -> Result<FibonacciLevels, String> {
        let range = high - low;

        Ok(FibonacciLevels {
            level_0: high,
            level_236: high - (range * 0.236),
            level_382: high - (range * 0.382),
            level_500: high - (range * 0.500),
            level_618: high - (range * 0.618),
            level_786: high - (range * 0.786),
            level_100: low,
        })
    }

    fn analyze_trend(&self, ma: &MovingAverages, macd: &MacdData) -> String {
        if ma.sma_20 > ma.sma_50 && ma.sma_50 > ma.sma_200 && macd.macd_line > macd.signal_line {
            "강한 상승".to_string()
        } else if ma.sma_20 > ma.sma_50 && macd.macd_line > 0.0 {
            "상승".to_string()
        } else if ma.sma_20 < ma.sma_50 && ma.sma_50 < ma.sma_200 && macd.macd_line < macd.signal_line {
            "강한 하락".to_string()
        } else if ma.sma_20 < ma.sma_50 && macd.macd_line < 0.0 {
            "하락".to_string()
        } else {
            "횡보".to_string()
        }
    }

    fn analyze_strength(&self, rsi: f64, adx: &Option<f64>) -> String {
        match adx {
            Some(adx_val) if *adx_val > 25.0 => {
                if rsi > 70.0 || rsi < 30.0 {
                    "매우 강함".to_string()
                } else {
                    "강함".to_string()
                }
            },
            Some(adx_val) if *adx_val > 20.0 => "보통".to_string(),
            _ => "약함".to_string(),
        }
    }

    fn calculate_volatility(&self, prices: &[f64]) -> f64 {
        if prices.len() < 2 {
            return 0.0;
        }

        let returns: Vec<f64> = prices.windows(2)
            .map(|w| (w[1] / w[0] - 1.0))
            .collect();

        let mean_return = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance = returns.iter()
            .map(|r| (r - mean_return).powi(2))
            .sum::<f64>() / returns.len() as f64;

        variance.sqrt() * 100.0
    }

    fn analyze_momentum(&self, macd: &MacdData, stoch: &StochasticData) -> String {
        if macd.histogram > 0.0 && stoch.k_percent > 50.0 {
            "강한 상승 모멘텀".to_string()
        } else if macd.histogram > 0.0 {
            "상승 모멘텀".to_string()
        } else if macd.histogram < 0.0 && stoch.k_percent < 50.0 {
            "강한 하락 모멘텀".to_string()
        } else if macd.histogram < 0.0 {
            "하락 모멘텀".to_string()
        } else {
            "모멘텀 없음".to_string()
        }
    }

    fn detect_critical_signals(
        &self,
        current_price: f64,
        rsi: &f64,
        macd: &MacdData,
        bb: &BollingerBands,
        ma: &MovingAverages,
        support: &[f64],
        resistance: &[f64],
    ) -> Vec<CriticalSignal> {
        let mut signals = Vec::new();
        let timestamp = Utc::now().to_rfc3339();

        // RSI 과매수/과매도 신호
        if *rsi >= 80.0 {
            signals.push(CriticalSignal {
                signal_type: "RSI_OVERBOUGHT".to_string(),
                message: format!("RSI 과매수 구간 ({:.2})", rsi),
                importance: "high".to_string(),
                timestamp: timestamp.clone(),
                value: Some(*rsi),
            });
        } else if *rsi <= 20.0 {
            signals.push(CriticalSignal {
                signal_type: "RSI_OVERSOLD".to_string(),
                message: format!("RSI 과매도 구간 ({:.2})", rsi),
                importance: "high".to_string(),
                timestamp: timestamp.clone(),
                value: Some(*rsi),
            });
        }

        // MACD 크로스오버
        if macd.macd_line > macd.signal_line && macd.histogram > 0.0 {
            signals.push(CriticalSignal {
                signal_type: "MACD_BULLISH_CROSSOVER".to_string(),
                message: "MACD 상승 크로스오버 발생".to_string(),
                importance: "high".to_string(),
                timestamp: timestamp.clone(),
                value: Some(macd.macd_line),
            });
        } else if macd.macd_line < macd.signal_line && macd.histogram < 0.0 {
            signals.push(CriticalSignal {
                signal_type: "MACD_BEARISH_CROSSOVER".to_string(),
                message: "MACD 하락 크로스오버 발생".to_string(),
                importance: "high".to_string(),
                timestamp: timestamp.clone(),
                value: Some(macd.macd_line),
            });
        }

        // 볼린저밴드 돌파
        if current_price > bb.upper {
            signals.push(CriticalSignal {
                signal_type: "BB_UPPER_BREAKOUT".to_string(),
                message: "볼린저밴드 상단 돌파".to_string(),
                importance: "medium".to_string(),
                timestamp: timestamp.clone(),
                value: Some(current_price),
            });
        } else if current_price < bb.lower {
            signals.push(CriticalSignal {
                signal_type: "BB_LOWER_BREAKOUT".to_string(),
                message: "볼린저밴드 하단 돌파".to_string(),
                importance: "medium".to_string(),
                timestamp: timestamp.clone(),
                value: Some(current_price),
            });
        }

        // 골든/데드 크로스
        if ma.golden_cross {
            signals.push(CriticalSignal {
                signal_type: "GOLDEN_CROSS".to_string(),
                message: "골든 크로스 발생 (50일선이 200일선 상향 돌파)".to_string(),
                importance: "high".to_string(),
                timestamp: timestamp.clone(),
                value: Some(ma.sma_50),
            });
        } else if ma.death_cross {
            signals.push(CriticalSignal {
                signal_type: "DEATH_CROSS".to_string(),
                message: "데드 크로스 발생 (50일선이 200일선 하향 돌파)".to_string(),
                importance: "high".to_string(),
                timestamp: timestamp.clone(),
                value: Some(ma.sma_50),
            });
        }

        // 지지/저항선 근접
        for &support_level in support.iter().take(3) {
            let distance_pct = ((current_price - support_level) / support_level * 100.0).abs();
            if distance_pct < 1.0 { // 1% 이내 근접
                signals.push(CriticalSignal {
                    signal_type: "SUPPORT_LEVEL_APPROACH".to_string(),
                    message: format!("지지선 근접 ({:.2})", support_level),
                    importance: "medium".to_string(),
                    timestamp: timestamp.clone(),
                    value: Some(support_level),
                });
            }
        }

        for &resistance_level in resistance.iter().take(3) {
            let distance_pct = ((current_price - resistance_level) / resistance_level * 100.0).abs();
            if distance_pct < 1.0 { // 1% 이내 근접
                signals.push(CriticalSignal {
                    signal_type: "RESISTANCE_LEVEL_APPROACH".to_string(),
                    message: format!("저항선 근접 ({:.2})", resistance_level),
                    importance: "medium".to_string(),
                    timestamp: timestamp.clone(),
                    value: Some(resistance_level),
                });
            }
        }

        signals
    }
}