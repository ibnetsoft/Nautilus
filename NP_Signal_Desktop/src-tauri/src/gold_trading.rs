use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{Utc, Timelike};
use anyhow::Result;

// 금 전용 지표 구조체
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoldIndicators {
    pub gold_strength_index: f64,      // 금 특화 강도 지수
    pub dollar_correlation: f64,        // 달러 상관관계
    pub safe_haven_score: f64,          // 안전자산 점수
    pub volatility_ratio: f64,          // 변동성 비율
    pub asian_session_bias: String,     // 아시아 세션 편향
    pub london_session_bias: String,    // 런던 세션 편향
    pub ny_session_bias: String,        // 뉴욕 세션 편향
    pub momentum_score: f64,            // 모멘텀 점수
    pub mean_reversion_probability: f64, // 평균회귀 확률
}

// 다중 타임프레임 데이터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiTimeframe {
    pub m1: TimeframeData,
    pub m5: TimeframeData,
    pub h1: TimeframeData,
    pub d1: TimeframeData,
    pub alignment_score: f64,  // 타임프레임 정렬 점수 (0-100)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeframeData {
    pub trend: String,
    pub strength: f64,
    pub support: f64,
    pub resistance: f64,
    pub volume_profile: VolumeProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeProfile {
    pub poc: f64,  // Point of Control (최대 거래량 가격)
    pub vah: f64,  // Value Area High
    pub val: f64,  // Value Area Low
}

// 금 뉴스 분석
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoldNewsAnalysis {
    pub sentiment_score: f64,      // -100 to +100
    pub impact_level: String,      // High, Medium, Low
    pub key_topics: Vec<String>,
    pub fed_policy_impact: f64,    // 연준 정책 영향도
    pub geopolitical_risk: f64,    // 지정학적 리스크
    pub inflation_expectation: f64, // 인플레이션 기대치
}

// 변동성 기반 동적 전략
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolatilityStrategy {
    pub current_volatility: f64,
    pub volatility_regime: VolatilityRegime,
    pub position_size_multiplier: f64,
    pub stop_loss_distance: f64,
    pub take_profit_ratio: f64,
    pub entry_filter: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VolatilityRegime {
    LowVolatility,    // 저변동성 (레인지 전략)
    NormalVolatility, // 정상 변동성 (표준 전략)
    HighVolatility,   // 고변동성 (브레이크아웃 전략)
    ExtremeVolatility, // 극단적 변동성 (리스크 회피)
}

#[derive(Clone)]
pub struct GoldTradingSystem {
    price_history: HashMap<String, Vec<f64>>,  // 타임프레임별 가격 히스토리
    news_cache: Vec<GoldNewsAnalysis>,
    session_stats: SessionStatistics,
}

#[derive(Debug, Clone, Default)]
struct SessionStatistics {
    asian_avg_range: f64,
    london_avg_range: f64,
    ny_avg_range: f64,
    daily_avg_range: f64,
}

impl GoldTradingSystem {
    pub fn new() -> Self {
        Self {
            price_history: HashMap::new(),
            news_cache: Vec::new(),
            session_stats: SessionStatistics::default(),
        }
    }

    // 1. 금 전용 지표 계산
    pub fn calculate_gold_indicators(&self, prices: &[f64], dollar_index: f64) -> GoldIndicators {
        let gsi = self.calculate_gold_strength_index(prices);
        let dollar_corr = self.calculate_dollar_correlation(prices, dollar_index);
        let safe_haven = self.calculate_safe_haven_score(prices);
        let vol_ratio = self.calculate_volatility_ratio(prices);

        let current_hour = Utc::now().hour();
        let (asian_bias, london_bias, ny_bias) = self.get_session_biases(current_hour, prices);

        let momentum = self.calculate_momentum_score(prices);
        let mean_rev = self.calculate_mean_reversion_probability(prices);

        GoldIndicators {
            gold_strength_index: gsi,
            dollar_correlation: dollar_corr,
            safe_haven_score: safe_haven,
            volatility_ratio: vol_ratio,
            asian_session_bias: asian_bias,
            london_session_bias: london_bias,
            ny_session_bias: ny_bias,
            momentum_score: momentum,
            mean_reversion_probability: mean_rev,
        }
    }

    // Gold Strength Index (GSI) - 금 특화 강도 지수
    fn calculate_gold_strength_index(&self, prices: &[f64]) -> f64 {
        if prices.len() < 20 {
            return 50.0;
        }

        // 금 특유의 모멘텀과 변동성을 결합한 지수
        let momentum = (prices.last().unwrap() / prices[prices.len() - 20]) - 1.0;
        let volatility = self.calculate_atr(prices, 14);
        let relative_volatility = volatility / prices.last().unwrap();

        // GSI = 모멘텀 점수 + 변동성 조정
        let gsi = 50.0 + (momentum * 500.0) + (relative_volatility * 100.0);
        gsi.max(0.0).min(100.0)
    }

    // 달러 상관관계 계산
    fn calculate_dollar_correlation(&self, gold_prices: &[f64], dollar_index: f64) -> f64 {
        // 금과 달러는 일반적으로 역상관 관계
        // 단순화된 계산 (실제로는 더 복잡한 상관관계 분석 필요)
        let gold_change = if gold_prices.len() >= 2 {
            (gold_prices.last().unwrap() / gold_prices[gold_prices.len() - 2] - 1.0) * 100.0
        } else {
            0.0
        };

        // 달러 강세 = 금 약세 경향
        -0.7 + (gold_change * 0.1) - (dollar_index - 100.0) * 0.01
    }

    // 안전자산 점수 계산
    fn calculate_safe_haven_score(&self, prices: &[f64]) -> f64 {
        if prices.len() < 50 {
            return 50.0;
        }

        // 시장 스트레스 시 금 가격 상승 경향 분석
        let recent_volatility = self.calculate_std_dev(&prices[prices.len() - 10..]);
        let long_volatility = self.calculate_std_dev(&prices[prices.len() - 50..]);

        let vol_increase = recent_volatility / long_volatility;
        let price_increase = prices.last().unwrap() / prices[prices.len() - 10];

        // 변동성 증가 + 가격 상승 = 안전자산 수요 증가
        let score = 50.0 + (vol_increase - 1.0) * 20.0 + (price_increase - 1.0) * 30.0;
        score.max(0.0).min(100.0)
    }

    // 변동성 비율 계산
    fn calculate_volatility_ratio(&self, prices: &[f64]) -> f64 {
        if prices.len() < 20 {
            return 1.0;
        }

        let short_vol = self.calculate_std_dev(&prices[prices.len() - 5..]);
        let long_vol = self.calculate_std_dev(&prices[prices.len() - 20..]);

        if long_vol > 0.0 {
            short_vol / long_vol
        } else {
            1.0
        }
    }

    // 세션별 편향 분석
    fn get_session_biases(&self, current_hour: u32, prices: &[f64]) -> (String, String, String) {
        // 아시아 세션: 00:00 - 08:00 UTC
        let asian_bias = if current_hour < 8 {
            if prices.len() >= 2 && prices.last().unwrap() > &prices[prices.len() - 2] {
                "Bullish".to_string()
            } else {
                "Bearish".to_string()
            }
        } else {
            "Neutral".to_string()
        };

        // 런던 세션: 08:00 - 16:00 UTC
        let london_bias = if (8..16).contains(&current_hour) {
            // 런던 세션은 일반적으로 변동성이 높음
            "Volatile".to_string()
        } else {
            "Neutral".to_string()
        };

        // 뉴욕 세션: 13:00 - 21:00 UTC
        let ny_bias = if (13..21).contains(&current_hour) {
            // 뉴욕 세션은 트렌드가 강함
            "Trending".to_string()
        } else {
            "Neutral".to_string()
        };

        (asian_bias, london_bias, ny_bias)
    }

    // 모멘텀 점수 계산
    fn calculate_momentum_score(&self, prices: &[f64]) -> f64 {
        if prices.len() < 20 {
            return 50.0;
        }

        let mut score = 0.0;
        let periods = vec![5, 10, 20];

        for period in periods {
            if prices.len() >= period {
                let momentum = (prices.last().unwrap() / prices[prices.len() - period]) - 1.0;
                score += momentum * 100.0;
            }
        }

        (50.0 + score).max(0.0).min(100.0)
    }

    // 평균 회귀 확률
    fn calculate_mean_reversion_probability(&self, prices: &[f64]) -> f64 {
        if prices.len() < 20 {
            return 50.0;
        }

        let mean = prices.iter().sum::<f64>() / prices.len() as f64;
        let current = *prices.last().unwrap();
        let std_dev = self.calculate_std_dev(prices);

        if std_dev == 0.0 {
            return 50.0;
        }

        let z_score = (current - mean) / std_dev;

        // Z-score가 ±2를 넘으면 평균회귀 확률 증가
        if z_score.abs() > 2.0 {
            80.0 + (z_score.abs() - 2.0) * 10.0
        } else if z_score.abs() > 1.0 {
            50.0 + (z_score.abs() - 1.0) * 30.0
        } else {
            z_score.abs() * 50.0
        }.min(100.0)
    }

    // 2. 다중 타임프레임 분석
    pub fn analyze_multi_timeframe(&mut self,
        m1_prices: Vec<f64>,
        m5_prices: Vec<f64>,
        h1_prices: Vec<f64>,
        d1_prices: Vec<f64>) -> MultiTimeframe {

        self.price_history.insert("M1".to_string(), m1_prices.clone());
        self.price_history.insert("M5".to_string(), m5_prices.clone());
        self.price_history.insert("H1".to_string(), h1_prices.clone());
        self.price_history.insert("D1".to_string(), d1_prices.clone());

        let m1_data = self.analyze_timeframe(&m1_prices, "M1");
        let m5_data = self.analyze_timeframe(&m5_prices, "M5");
        let h1_data = self.analyze_timeframe(&h1_prices, "H1");
        let d1_data = self.analyze_timeframe(&d1_prices, "D1");

        let alignment = self.calculate_alignment_score(&m1_data, &m5_data, &h1_data, &d1_data);

        MultiTimeframe {
            m1: m1_data,
            m5: m5_data,
            h1: h1_data,
            d1: d1_data,
            alignment_score: alignment,
        }
    }

    fn analyze_timeframe(&self, prices: &[f64], _timeframe: &str) -> TimeframeData {
        let trend = self.determine_trend(prices);
        let strength = self.calculate_trend_strength(prices);
        let (support, resistance) = self.find_support_resistance(prices);
        let volume_profile = self.calculate_volume_profile(prices);

        TimeframeData {
            trend,
            strength,
            support,
            resistance,
            volume_profile,
        }
    }

    fn determine_trend(&self, prices: &[f64]) -> String {
        if prices.len() < 20 {
            return "Neutral".to_string();
        }

        let sma_short = self.calculate_sma(&prices[prices.len() - 10..], 10);
        let sma_long = self.calculate_sma(&prices[prices.len() - 20..], 20);

        if sma_short > sma_long * 1.001 {
            "Bullish".to_string()
        } else if sma_short < sma_long * 0.999 {
            "Bearish".to_string()
        } else {
            "Neutral".to_string()
        }
    }

    fn calculate_trend_strength(&self, prices: &[f64]) -> f64 {
        if prices.len() < 14 {
            return 50.0;
        }

        let adx = self.calculate_adx(prices, 14);
        adx.min(100.0).max(0.0)
    }

    fn find_support_resistance(&self, prices: &[f64]) -> (f64, f64) {
        if prices.is_empty() {
            return (0.0, 0.0);
        }

        let current = *prices.last().unwrap();
        let min = prices.iter().fold(f64::MAX, |a, &b| a.min(b));
        let max = prices.iter().fold(f64::MIN, |a, &b| a.max(b));

        // 피보나치 레벨 계산
        let fib_382 = min + (max - min) * 0.382;
        let fib_618 = min + (max - min) * 0.618;

        let support = if current > fib_618 { fib_618 } else if current > fib_382 { fib_382 } else { min };
        let resistance = if current < fib_382 { fib_382 } else if current < fib_618 { fib_618 } else { max };

        (support, resistance)
    }

    fn calculate_volume_profile(&self, prices: &[f64]) -> VolumeProfile {
        if prices.is_empty() {
            return VolumeProfile { poc: 0.0, vah: 0.0, val: 0.0 };
        }

        // 간단한 Volume Profile 계산 (실제로는 거래량 데이터 필요)
        let sorted_prices = {
            let mut p = prices.to_vec();
            p.sort_by(|a, b| a.partial_cmp(b).unwrap());
            p
        };

        let poc = sorted_prices[sorted_prices.len() / 2]; // 중앙값
        let vah = sorted_prices[sorted_prices.len() * 70 / 100]; // 상위 30%
        let val = sorted_prices[sorted_prices.len() * 30 / 100]; // 하위 30%

        VolumeProfile { poc, vah, val }
    }

    fn calculate_alignment_score(&self, m1: &TimeframeData, m5: &TimeframeData,
                                 h1: &TimeframeData, d1: &TimeframeData) -> f64 {
        let mut score = 0.0;
        let mut weight_sum = 0.0;

        // 트렌드 일치도 체크 (가중치 적용)
        let weights = [(m1, 0.1), (m5, 0.2), (h1, 0.3), (d1, 0.4)];

        for (tf, weight) in &weights {
            if tf.trend == d1.trend {
                score += 25.0 * weight;
            }
            weight_sum += weight;
        }

        // 강도 기반 추가 점수
        score += m1.strength * 0.1;
        score += m5.strength * 0.2;
        score += h1.strength * 0.3;
        score += d1.strength * 0.4;

        score.min(100.0).max(0.0)
    }

    // 3. 금 뉴스 분석
    pub async fn analyze_gold_news(&mut self, news_text: &str, chatgpt_client: &crate::chatgpt_api::ChatGPTClient) -> Result<GoldNewsAnalysis> {
        let prompt = format!(
            "Analyze this gold market news and provide JSON response with:
            1. sentiment_score (-100 to +100)
            2. impact_level (High/Medium/Low)
            3. key_topics (array of main topics)
            4. fed_policy_impact (-100 to +100)
            5. geopolitical_risk (0 to 100)
            6. inflation_expectation (-100 to +100)

            News: {}",
            news_text
        );

        let response = chatgpt_client.chat(&prompt).await.map_err(|e| anyhow::anyhow!(e))?;

        // Parse ChatGPT response
        if let Ok(analysis) = serde_json::from_str::<GoldNewsAnalysis>(&response) {
            self.news_cache.push(analysis.clone());
            Ok(analysis)
        } else {
            // Default analysis if parsing fails
            Ok(GoldNewsAnalysis {
                sentiment_score: 0.0,
                impact_level: "Medium".to_string(),
                key_topics: vec!["General".to_string()],
                fed_policy_impact: 0.0,
                geopolitical_risk: 50.0,
                inflation_expectation: 0.0,
            })
        }
    }

    // News analysis using Python scraper
    pub async fn analyze_market_news(&self) -> Result<GoldNewsAnalysis> {
        println!("🐍 Calling Python news scraper for market analysis...");

        let output = std::process::Command::new("python")
            .arg("D:\\NP_Signal\\NP_signal\\news_scraper.py")
            .arg("--sentiment")
            .output()
            .map_err(|e| anyhow::anyhow!("Failed to execute news scraper: {}", e))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("News scraper failed: {}", error));
        }

        let json_output = String::from_utf8_lossy(&output.stdout);
        let parsed_result: serde_json::Value = serde_json::from_str(&json_output)
            .map_err(|e| anyhow::anyhow!("Failed to parse news scraper output: {}", e))?;

        if !parsed_result["success"].as_bool().unwrap_or(false) {
            return Err(anyhow::anyhow!("News scraper returned error"));
        }

        let data = &parsed_result["data"];
        let sentiment_score = data["score"].as_f64().unwrap_or(0.0);
        let sentiment_label = data["label"].as_str().unwrap_or("neutral").to_string();
        let news_count = data["news_count"].as_u64().unwrap_or(0);

        // Map market sentiment to gold-specific analysis
        let gold_sentiment = match sentiment_label.as_str() {
            "bullish" => sentiment_score.max(0.0),
            "bearish" => sentiment_score.min(0.0),
            _ => 0.0,
        };

        // Estimate impact factors based on market sentiment
        let fed_policy_impact = if sentiment_score.abs() > 30.0 { sentiment_score * 0.8 } else { 0.0 };
        let geopolitical_risk = if sentiment_score < -20.0 { 70.0 + sentiment_score.abs() * 0.3 } else { 50.0 };
        let inflation_expectation = sentiment_score * 0.6;

        let analysis = GoldNewsAnalysis {
            sentiment_score: gold_sentiment,
            impact_level: if sentiment_score.abs() > 50.0 {
                "High".to_string()
            } else if sentiment_score.abs() > 20.0 {
                "Medium".to_string()
            } else {
                "Low".to_string()
            },
            key_topics: vec![
                format!("Market sentiment: {}", sentiment_label),
                format!("News articles: {}", news_count),
                "Auto-analyzed market news".to_string(),
            ],
            fed_policy_impact,
            geopolitical_risk,
            inflation_expectation,
        };

        println!("✅ Market news analysis completed: {} sentiment", sentiment_label);
        Ok(analysis)
    }

    // 4. 변동성 기반 동적 전략
    pub fn calculate_volatility_strategy(&self, prices: &[f64]) -> VolatilityStrategy {
        let current_vol = self.calculate_atr(prices, 14);
        let avg_vol = self.calculate_average_volatility(prices);
        let vol_ratio = if avg_vol > 0.0 { current_vol / avg_vol } else { 1.0 };

        let regime = if vol_ratio < 0.7 {
            VolatilityRegime::LowVolatility
        } else if vol_ratio < 1.3 {
            VolatilityRegime::NormalVolatility
        } else if vol_ratio < 2.0 {
            VolatilityRegime::HighVolatility
        } else {
            VolatilityRegime::ExtremeVolatility
        };

        let (size_mult, sl_dist, tp_ratio, entry_filter) = match regime {
            VolatilityRegime::LowVolatility => {
                // 저변동성: 큰 포지션, 타이트한 스톱
                (1.5, current_vol * 1.0, 1.5, true)
            }
            VolatilityRegime::NormalVolatility => {
                // 정상: 표준 설정
                (1.0, current_vol * 1.5, 2.0, true)
            }
            VolatilityRegime::HighVolatility => {
                // 고변동성: 작은 포지션, 넓은 스톱
                (0.7, current_vol * 2.0, 3.0, true)
            }
            VolatilityRegime::ExtremeVolatility => {
                // 극단적: 최소 포지션 또는 거래 금지
                (0.3, current_vol * 3.0, 4.0, false)
            }
        };

        VolatilityStrategy {
            current_volatility: current_vol,
            volatility_regime: regime,
            position_size_multiplier: size_mult,
            stop_loss_distance: sl_dist,
            take_profit_ratio: tp_ratio,
            entry_filter,
        }
    }

    // 헬퍼 함수들
    fn calculate_atr(&self, prices: &[f64], period: usize) -> f64 {
        if prices.len() < period + 1 {
            return 0.0;
        }

        let mut tr_values = Vec::new();
        for i in 1..prices.len() {
            let high_low = (prices[i] - prices[i]).abs();
            let high_close = (prices[i] - prices[i - 1]).abs();
            let low_close = (prices[i] - prices[i - 1]).abs();

            let tr = high_low.max(high_close).max(low_close);
            tr_values.push(tr);
        }

        if tr_values.len() >= period {
            let recent = &tr_values[tr_values.len() - period..];
            recent.iter().sum::<f64>() / period as f64
        } else {
            0.0
        }
    }

    fn calculate_std_dev(&self, prices: &[f64]) -> f64 {
        if prices.is_empty() {
            return 0.0;
        }

        let mean = prices.iter().sum::<f64>() / prices.len() as f64;
        let variance = prices.iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>() / prices.len() as f64;

        variance.sqrt()
    }

    fn calculate_sma(&self, prices: &[f64], period: usize) -> f64 {
        if prices.is_empty() || period == 0 {
            return 0.0;
        }

        let actual_period = period.min(prices.len());
        let sum: f64 = prices[prices.len() - actual_period..].iter().sum();
        sum / actual_period as f64
    }

    fn calculate_adx(&self, prices: &[f64], period: usize) -> f64 {
        // Simplified ADX calculation
        if prices.len() < period * 2 {
            return 50.0;
        }

        let mut dm_plus = 0.0;
        let mut dm_minus = 0.0;

        for i in 1..period {
            if i < prices.len() {
                let up_move = prices[i] - prices[i - 1];
                if up_move > 0.0 {
                    dm_plus += up_move;
                } else {
                    dm_minus += up_move.abs();
                }
            }
        }

        let atr = self.calculate_atr(prices, period);
        if atr == 0.0 {
            return 50.0;
        }

        let di_plus = (dm_plus / atr) * 100.0;
        let di_minus = (dm_minus / atr) * 100.0;
        let di_sum = di_plus + di_minus;

        if di_sum == 0.0 {
            return 50.0;
        }

        ((di_plus - di_minus).abs() / di_sum) * 100.0
    }

    fn calculate_average_volatility(&self, prices: &[f64]) -> f64 {
        if prices.len() < 50 {
            return 1.0;
        }

        let window = 20;
        let mut volatilities = Vec::new();

        for i in window..prices.len() {
            let window_prices = &prices[i - window..i];
            let vol = self.calculate_std_dev(window_prices);
            volatilities.push(vol);
        }

        if volatilities.is_empty() {
            return 1.0;
        }

        volatilities.iter().sum::<f64>() / volatilities.len() as f64
    }

    // 금 거래 신호 생성
    pub fn generate_gold_signal(&self,
        indicators: &GoldIndicators,
        mtf: &MultiTimeframe,
        news: Option<&GoldNewsAnalysis>,
        volatility: &VolatilityStrategy) -> GoldTradeSignal {

        let mut signal_strength: f64 = 0.0;
        let mut signal_type = SignalType::Hold;

        // 1. 기술적 분석 신호
        if indicators.gold_strength_index > 70.0 && mtf.alignment_score > 70.0 {
            signal_strength += 30.0;
            signal_type = SignalType::Buy;
        } else if indicators.gold_strength_index < 30.0 && mtf.alignment_score > 70.0 {
            signal_strength += 30.0;
            signal_type = SignalType::Sell;
        }

        // 2. 세션 편향 고려
        let session_boost = match indicators.london_session_bias.as_str() {
            "Volatile" => 10.0,
            _ => 0.0,
        };
        signal_strength += session_boost;

        // 3. 뉴스 센티먼트 반영
        if let Some(news_data) = news {
            if news_data.sentiment_score > 50.0 && signal_type == SignalType::Buy {
                signal_strength += 20.0;
            } else if news_data.sentiment_score < -50.0 && signal_type == SignalType::Sell {
                signal_strength += 20.0;
            }
        }

        // 4. 변동성 필터
        if !volatility.entry_filter {
            signal_type = SignalType::Hold;
            signal_strength = 0.0;
        }

        // 5. 평균회귀 확률 고려
        if indicators.mean_reversion_probability > 80.0 {
            // 과매수/과매도 상태에서 반대 신호
            signal_type = match signal_type {
                SignalType::Buy => SignalType::Sell,
                SignalType::Sell => SignalType::Buy,
                _ => SignalType::Hold,
            };
        }

        GoldTradeSignal {
            signal_type,
            strength: signal_strength.min(100.0),
            entry_price: 0.0, // 실제 가격으로 업데이트 필요
            stop_loss: volatility.stop_loss_distance,
            take_profit: volatility.stop_loss_distance * volatility.take_profit_ratio,
            position_size: 0.01 * volatility.position_size_multiplier,
            confidence: (signal_strength / 100.0 * indicators.gold_strength_index / 100.0 * mtf.alignment_score / 100.0).min(1.0),
            reason: self.generate_signal_reason(&indicators, &mtf, news, &volatility),
        }
    }

    fn generate_signal_reason(&self,
        indicators: &GoldIndicators,
        mtf: &MultiTimeframe,
        news: Option<&GoldNewsAnalysis>,
        volatility: &VolatilityStrategy) -> String {

        let mut reasons = Vec::new();

        if indicators.gold_strength_index > 70.0 {
            reasons.push("Strong gold momentum");
        }
        if mtf.alignment_score > 70.0 {
            reasons.push("Multi-timeframe alignment");
        }
        if let Some(news_data) = news {
            if news_data.geopolitical_risk > 70.0 {
                reasons.push("High geopolitical risk (safe haven demand)");
            }
        }

        match volatility.volatility_regime {
            VolatilityRegime::HighVolatility => reasons.push("High volatility breakout"),
            VolatilityRegime::LowVolatility => reasons.push("Low volatility range"),
            _ => {}
        }

        if reasons.is_empty() {
            "No clear signal".to_string()
        } else {
            reasons.join(", ")
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoldTradeSignal {
    pub signal_type: SignalType,
    pub strength: f64,
    pub entry_price: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub position_size: f64,
    pub confidence: f64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[derive(PartialEq)]
pub enum SignalType {
    Buy,
    Sell,
    Hold,
}