// AI 거래 서버 ChatGPT 패치 적용
require('dotenv').config();
const OpenAI = require('openai');

const openai = new OpenAI({
  apiKey: process.env.OPENAI_API_KEY
});

// ChatGPT를 사용한 트레이딩 분석
async function analyzeWithChatGPT(userMessage) {
  try {
    console.log('🤖 ChatGPT 분석 시작...');
    
    const systemPrompt = '당신은 전문적인 외환 거래 분석가입니다. 사용자의 요청을 분석하여 구체적인 거래 신호를 제공해주세요.\n\n응답은 반드시 다음 JSON 형식으로 해주세요:\n{\n  "action": "buy" 또는 "sell" 또는 "hold",\n  "symbol": "EURUSD", "GBPUSD", "XAUUSD" 등,\n  "volume": 0.01~0.1 사이의 숫자,\n  "confidence": 1~100 사이의 숫자,\n  "reasoning": "분석 근거를 한국어로 상세히 설명",\n  "response": "사용자에게 보여줄 친근한 한국어 답변"\n}\n\n주의사항:\n- volume은 0.01~0.1 사이로 제한\n- 위험 관리를 우선시\n- 불확실한 경우 "hold" 권장\n- 한국어로 친근하게 응답';

    const completion = await openai.chat.completions.create({
      model: 'gpt-3.5-turbo',
      messages: [
        { role: 'system', content: systemPrompt },
        { role: 'user', content: userMessage }
      ],
      max_tokens: 800,
      temperature: 0.7
    });

    const chatGPTResponse = completion.choices[0].message.content;
    console.log('🎯 ChatGPT 원본 응답:', chatGPTResponse);

    // JSON 파싱 시도
    try {
      const analysisResult = JSON.parse(chatGPTResponse);
      
      // 데이터 검증 및 기본값 설정
      return {
        action: analysisResult.action || 'hold',
        symbol: analysisResult.symbol || 'EURUSD',
        volume: Math.max(0.01, Math.min(0.1, analysisResult.volume || 0.01)),
        confidence: Math.max(1, Math.min(100, analysisResult.confidence || 50)),
        reasoning: analysisResult.reasoning || '분석 근거 없음',
        response: analysisResult.response || 'ChatGPT 분석을 완료했습니다.',
        source: 'chatgpt'
      };
    } catch (parseError) {
      console.log('⚠️ ChatGPT JSON 파싱 실패, 텍스트 분석으로 전환');
      
      // JSON 파싱 실패 시 텍스트에서 추출
      return parseTextResponse(chatGPTResponse);
    }

  } catch (error) {
    console.error('❌ ChatGPT 분석 실패:', error.message);
    return null; // 실패시 null 반환
  }
}

// 텍스트 응답에서 트레이딩 정보 추출
function parseTextResponse(text) {
  const lowerText = text.toLowerCase();
  
  let action = 'hold';
  let symbol = 'EURUSD';
  let volume = 0.01;
  
  // 액션 추출
  if (lowerText.includes('매수') || lowerText.includes('buy')) {
    action = 'buy';
  } else if (lowerText.includes('매도') || lowerText.includes('sell')) {
    action = 'sell';
  }
  
  // 심볼 추출
  const symbolMap = {
    '유로달러': 'EURUSD', '유로': 'EURUSD', 'eurusd': 'EURUSD',
    '파운드달러': 'GBPUSD', '파운드': 'GBPUSD', 'gbpusd': 'GBPUSD',
    '금': 'XAUUSD', 'gold': 'XAUUSD', 'xauusd': 'XAUUSD',
    '달러엔': 'USDJPY', '엔': 'USDJPY', 'usdjpy': 'USDJPY'
  };
  
  for (const [key, value] of Object.entries(symbolMap)) {
    if (lowerText.includes(key)) {
      symbol = value;
      break;
    }
  }
  
  return {
    action,
    symbol,
    volume,
    confidence: 70,
    reasoning: 'ChatGPT 텍스트 분석',
    response: text,
    source: 'chatgpt-text'
  };
}

// 기존 한글 명령 분석 (폴백용)
function parseKoreanCommand(message) {
  const msg = message.toLowerCase();
  
  let result = {
    action: 'none',
    symbol: 'EURUSD',
    volume: 0.01,
    response: '',
    source: 'korean-parser'
  };

  // 심볼 매칭
  const symbolMap = {
    '유로달러': 'EURUSD', '유로': 'EURUSD', 'eurusd': 'EURUSD',
    '파운드달러': 'GBPUSD', '파운드': 'GBPUSD', 'gbpusd': 'GBPUSD',
    '달러엔': 'USDJPY', '엔': 'USDJPY', 'usdjpy': 'USDJPY',
    '달러프랑': 'USDCHF', '프랑': 'USDCHF', 'usdchf': 'USDCHF',
    '호주달러': 'AUDUSD', '호주': 'AUDUSD', 'audusd': 'AUDUSD',
    '달러캐드': 'USDCAD', '캐드': 'USDCAD', 'usdcad': 'USDCAD',
    '뉴질랜드': 'NZDUSD', '뉴달러': 'NZDUSD', 'nzdusd': 'NZDUSD',
    '금': 'XAUUSD', 'gold': 'XAUUSD', 'xauusd': 'XAUUSD',
    '은': 'XAGUSD', 'silver': 'XAGUSD', 'xagusd': 'XAGUSD'
  };

  // 심볼 찾기
  for (const [korean, symbol] of Object.entries(symbolMap)) {
    if (msg.includes(korean)) {
      result.symbol = symbol;
      break;
    }
  }

  // 액션 분석
  if (msg.includes('매수') || msg.includes('사') || msg.includes('buy')) {
    result.action = 'buy';
    result.response = result.symbol + ' 매수 신호 감지';
  } else if (msg.includes('매도') || msg.includes('팔') || msg.includes('sell')) {
    result.action = 'sell';
    result.response = result.symbol + ' 매도 신호 감지';
  } else if (msg.includes('현재') || msg.includes('지금') || msg.includes('상황')) {
    result.action = 'status';
    result.response = '현재 시장 상황을 분석중입니다.';
  } else {
    result.action = 'none';
    result.response = '명령을 이해하지 못했습니다. 다시 말씀해 주세요.';
  }

  return result;
}

// 통합 분석 함수 (ChatGPT + 폴백)
async function enhancedAnalyzeCommand(message) {
  console.log('🔄 향상된 명령 분석 시작:', message);
  
  // 먼저 ChatGPT 시도
  const chatGPTResult = await analyzeWithChatGPT(message);
  
  if (chatGPTResult && chatGPTResult.action !== 'none') {
    console.log('✅ ChatGPT 분석 사용');
    return chatGPTResult;
  } else {
    console.log('⚠️ ChatGPT 실패, 기존 파서 사용');
    return parseKoreanCommand(message);
  }
}

// 테스트 실행
async function testEnhancedAnalysis() {
  const testMessages = [
    '유로달러 매수해줘',
    '금 시장 분석해주세요',
    '파운드 어떤가요?'
  ];
  
  for (const message of testMessages) {
    console.log('\n=== 테스트:', message, '===');
    const result = await enhancedAnalyzeCommand(message);
    console.log('결과:', result);
  }
}

// 테스트 실행
testEnhancedAnalysis();

module.exports = { enhancedAnalyzeCommand, analyzeWithChatGPT, parseKoreanCommand };
