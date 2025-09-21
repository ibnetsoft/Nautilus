use serde::{Deserialize, Serialize};
use reqwest;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoice {
    pub message: ChatMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<ChatChoice>,
    pub usage: Option<serde_json::Value>,
}

#[derive(Clone)]
pub struct ChatGPTClient {
    api_key: String,
    client: reqwest::Client,
}

impl ChatGPTClient {
    pub fn new() -> Result<Self, String> {
        // API 키를 환경변수에서 로드
        let api_key = std::env::var("OPENAI_API_KEY")
            .unwrap_or_else(|_| "your_openai_api_key_here".to_string());

        if api_key.is_empty() {
            return Err("OpenAI API 키가 설정되지 않았습니다.".to_string());
        }

        let client = reqwest::Client::new();

        println!("🤖 ChatGPT API 클라이언트 초기화 완료");

        Ok(ChatGPTClient {
            api_key,
            client,
        })
    }

    pub async fn chat(&self, user_message: &str) -> Result<String, String> {
        println!("💬 ChatGPT API 호출: {}", user_message);

        let request = ChatRequest {
            model: "gpt-3.5-turbo".to_string(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: "당신은 전문적인 트레이딩 어시스턴트입니다. 사용자의 트레이딩 관련 질문에 대해 정확하고 유용한 정보를 제공하세요. 한국어로 답변해주세요.".to_string(),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: user_message.to_string(),
                },
            ],
            max_tokens: Some(1000),
            temperature: Some(0.7),
        };

        let response = self.client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("API 요청 실패: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(format!("API 오류 ({}): {}", status, error_text));
        }

        let chat_response: ChatResponse = response
            .json()
            .await
            .map_err(|e| format!("응답 파싱 실패: {}", e))?;

        if let Some(choice) = chat_response.choices.first() {
            println!("✅ ChatGPT 응답 성공");
            Ok(choice.message.content.clone())
        } else {
            Err("ChatGPT 응답에서 메시지를 찾을 수 없습니다.".to_string())
        }
    }

    pub async fn trading_analysis(&self, symbol: &str, timeframe: &str, price_data: &str) -> Result<String, String> {
        let prompt = format!(
            "다음 트레이딩 데이터를 분석해주세요:

심볼: {}
타임프레임: {}
가격 정보: {}

다음 관점에서 분석해주세요:
1. 현재 시장 상황 분석
2. 기술적 지표 해석
3. 잠재적 리스크 요소
4. 거래 추천사항

간결하고 실용적인 조언을 한국어로 제공해주세요.",
            symbol, timeframe, price_data
        );

        self.chat(&prompt).await
    }

    pub async fn economic_event_analysis(&self, events: &str) -> Result<String, String> {
        let prompt = format!(
            "다음 경제 이벤트들이 시장에 미칠 영향을 분석해주세요:

{}

다음 관점에서 분석해주세요:
1. 각 이벤트의 시장 영향도 평가
2. 통화별 영향 분석
3. 거래 전략 제안
4. 주의해야 할 리스크

간결하고 실용적인 분석을 한국어로 제공해주세요.",
            events
        );

        self.chat(&prompt).await
    }

    pub async fn signal_interpretation(&self, signals: &str) -> Result<String, String> {
        let prompt = format!(
            "다음 거래 신호들을 해석하고 분석해주세요:

{}

다음 관점에서 분석해주세요:
1. 신호의 신뢰도 평가
2. 시장 트렌드와의 일치성 분석
3. 진입/청산 타이밍 제안
4. 리스크 관리 방안

실용적이고 구체적인 조언을 한국어로 제공해주세요.",
            signals
        );

        self.chat(&prompt).await
    }

    pub async fn portfolio_review(&self, positions: &str, performance: &str) -> Result<String, String> {
        let prompt = format!(
            "다음 포트폴리오 정보를 검토하고 조언해주세요:

현재 포지션:
{}

성과 정보:
{}

다음 관점에서 분석해주세요:
1. 포트폴리오 분산도 평가
2. 리스크 노출 분석
3. 성과 개선 방안
4. 포지션 조정 제안

건설적이고 실행 가능한 조언을 한국어로 제공해주세요.",
            positions, performance
        );

        self.chat(&prompt).await
    }
}