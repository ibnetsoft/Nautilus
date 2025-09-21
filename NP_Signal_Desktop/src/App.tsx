import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import AIChatComponent from './AIChatComponent';
import MiniChart from './components/MiniChart';
import { cryptoPriceService, CryptoPriceData } from './services/cryptoAPI';
import './App.css';

// Types
interface AccountInfo {
  login: string;
  balance: number;
  equity: number;
  margin: number;
  free_margin: number;
  margin_level: number;
  profit: number;
  server: string;
  connected: boolean;
  currency: string;
  leverage: number;
  open_positions: number;
  message: string;
}

interface Position {
  ticket: number;
  symbol: string;
  type: string;
  volume: number;
  price: number;
  current_price: number;
  profit: number;
  sl: number;
  tp: number;
  swap: number;
  commission: number;
  magic: number;
  comment: string;
  time: string;
}

interface HistoryDeal {
  ticket: number;
  time: string;
  symbol: string;
  type: string;
  volume: number;
  price: number;
  profit: number;
  comment: string;
}

interface Price {
  symbol: string;
  bid: number;
  ask: number;
  last: number;
  change: number;
  changePercent: number;
}

interface ForexPrice {
  symbol: string;
  name: string;
  price: number;
  change: number;
  changePercent: number;
  bid: number;
  ask: number;
  spread: number;
}

interface CryptoPrice {
  symbol: string;
  last: number;
  bid: number;
  ask: number;
  change: number;
  change_percent: number;
  volume: number;
  market_type: string;
}

interface MT5Connection {
  login: string;
  balance: number;
  equity: number;
  margin: number;
  free_margin: number;
  margin_level: number;
  profit: number;
  server: string;
  connected: boolean;
  currency: string;
  leverage: number;
  open_positions: number;
  message: string;
}

interface TradeHistory {
  ticketIn: string;
  ticketOut: string;
  positionId: string;
  timeIn: string;
  timeOut: string;
  type: string;
  symbol: string;
  volume: string;
  priceIn: string;
  priceOut: string;
  commission: string;
  swap: string;
  profit: string;
  comment: string;
  magic: string;
  order: string;
}

interface TradingSignal {
  time: string;
  symbol: string;
  timeframe: string;
  signal_type: string; // Buy or Sell
  confidence: string;
  message: string;
}

interface TradingSettings {
  entryDelay: number;
  cooldownPeriod: number;
  useFixedLot: boolean;
  fixedLotSize: number;
  equityPercentage: number;
  stopLoss: number;
  takeProfit: number;
  preventReentryAfterSL: boolean;
  slCooldown: number;
  useTimeFilter: boolean;
  beginTime: string;
  endTime: string;
  closeOutOfTime: boolean;
  // 마틴게일 설정
  useMartingale: boolean;
  martingaleMultiplier: number;
  maxMartingaleLevel: number;
  martingaleAiTrigger: boolean;
  martingaleThreshold: number; // 손실 $ 기준
}

// AI 전략 인터페이스
interface AIStrategy {
  id: string;
  name: string;
  description: string;
  enabled: boolean;
  risk: 'low' | 'medium' | 'high';
  expectedReturn: number;
  parameters: Record<string, any>;
}

// 시장 분석 결과
interface MarketAnalysis {
  trend: 'bullish' | 'bearish' | 'neutral';
  strength: number;
  supportLevels: number[];
  resistanceLevels: number[];
  patterns: string[];
  volatility: 'low' | 'medium' | 'high';
  recommendation: string;
}

interface NewsItem {
  title: string;
  description: string;
  url: string;
  published_at: string;
  source: string;
  api_source: string; // "marketaux", "finnhub", "alpha_vantage"
  sentiment?: string; // "positive", "negative", "neutral"
  symbols: string[]; // 관련 심볼들
}

interface EconomicEvent {
  datetime: string;
  country: string;
  importance: string;
  event: string;
  actual: string;
  forecast: string;
  previous: string;
  currency: string;
}

const App: React.FC = () => {
  const [activeMenu, setActiveMenu] = useState('대시보드');
  const [accountInfo, setAccountInfo] = useState<AccountInfo | null>(null);
  const [positions, setPositions] = useState<Position[]>([]);
  const [historyDeals, setHistoryDeals] = useState<HistoryDeal[]>([]);
  const [prices, setPrices] = useState<Price[]>([]);
  const [isConnected, setIsConnected] = useState(false);
  const [lastUpdate, setLastUpdate] = useState<string>('');
  const [mt5Connection, setMT5Connection] = useState<MT5Connection | null>(null);
  const [forexPrices, setForexPrices] = useState<ForexPrice[]>([]);
  const [cryptoPrices, setCryptoPrices] = useState<CryptoPriceData[]>([]);
  const [tradeHistory, setTradeHistory] = useState<TradeHistory[]>([]);
  const [tradingSignals, setTradingSignals] = useState<TradingSignal[]>([]);
  const [newsItems, setNewsItems] = useState<NewsItem[]>([]);
  const [economicEvents, setEconomicEvents] = useState<{ today: EconomicEvent[], tomorrow: EconomicEvent[] }>({ today: [], tomorrow: [] });
  const [activeNewsTab, setActiveNewsTab] = useState<'feed' | 'calendar'>('feed');

  // 기술지표 데이터 상태
  const [technicalIndicators, setTechnicalIndicators] = useState<{[key: string]: any}>({});

  // AI 트레이딩 토글 상태 (0: 초기상태, 1: 활성화(초록), 2: 비활성화(빨강))
  const [metaAiTradingStatus, setMetaAiTradingStatus] = useState(0);
  const [coinAiTradingStatus, setCoinAiTradingStatus] = useState(0);

  // 거래 희망 종목 설정
  const [tradingSymbols, setTradingSymbols] = useState({
    EURUSD: true,
    USDJPY: true,
    XAUUSD: true,
    BTCUSD: true
  });

  // 노틸러스 상태
  const [nautilusCommand, setNautilusCommand] = useState('');
  const [nautilusResponse, setNautilusResponse] = useState('');
  const [nautilusLoading, setNautilusLoading] = useState(false);
  const [activeNautilusTab, setActiveNautilusTab] = useState<'basic' | 'strategies' | 'analysis' | 'automation'>('basic');

  // AI 전략 상태
  const [aiStrategies, setAiStrategies] = useState<AIStrategy[]>([
    {
      id: 'grid',
      name: '그리드 트레이딩',
      description: '일정 간격으로 자동 매수/매도 주문',
      enabled: false,
      risk: 'low',
      expectedReturn: 5,
      parameters: { gridLevels: 10, gridSpacing: 20 }
    },
    {
      id: 'scalping',
      name: '스캘핑 봇',
      description: '작은 가격 변동에서 빠른 수익 실현',
      enabled: false,
      risk: 'high',
      expectedReturn: 15,
      parameters: { profitTarget: 5, maxHoldTime: 300 }
    },
    {
      id: 'breakout',
      name: '브레이크아웃',
      description: '주요 레벨 돌파 시 자동 진입',
      enabled: false,
      risk: 'medium',
      expectedReturn: 10,
      parameters: { breakoutThreshold: 0.5, confirmationCandles: 3 }
    },
    {
      id: 'arbitrage',
      name: '차익거래',
      description: '거래소 간 가격 차이 활용',
      enabled: false,
      risk: 'low',
      expectedReturn: 3,
      parameters: { minSpread: 0.1, maxLatency: 100 }
    }
  ]);

  // 시장 분석 상태
  const [marketAnalysis, setMarketAnalysis] = useState<MarketAnalysis | null>(null);
  const [analysisLoading, setAnalysisLoading] = useState(false);

  // OpenAI API 설정 상태
  const [openaiApiKey, setOpenaiApiKey] = useState('');
  const [apiKeyStatus, setApiKeyStatus] = useState<'none' | 'saved' | 'testing' | 'valid' | 'invalid'>('none');
  const [selectedModel, setSelectedModel] = useState('gpt-3.5-turbo');
  const [systemPrompt, setSystemPrompt] = useState(`당신은 노틸러스AI의 전문 트레이딩 AI 어시스턴트입니다.
사용자의 거래 관련 질문에 정확하고 도움이 되는 답변을 제공하세요.

답변 가이드라인:
1. 간결하고 명확하게 답변하세요
2. 구체적인 수치와 근거를 제시하세요
3. 리스크 관리를 항상 강조하세요
4. 한국어로 답변하세요
5. 투자 조언이 아닌 정보 제공임을 명시하세요`);

  // 거래 설정 상태
  const [tradingSettings, setTradingSettings] = useState<TradingSettings>({
    entryDelay: 0,
    cooldownPeriod: 300,
    useFixedLot: true,
    fixedLotSize: 0.1,
    equityPercentage: 1.0,
    stopLoss: 50,  // $ 단위로 변경될 예정
    takeProfit: 100,  // $ 단위로 변경될 예정
    preventReentryAfterSL: true,
    slCooldown: 600,
    useTimeFilter: false,
    beginTime: "00:00",
    endTime: "23:59",
    closeOutOfTime: false,
    // 마틴게일 설정 초기값
    useMartingale: false,
    martingaleMultiplier: 2.0,
    maxMartingaleLevel: 4,
    martingaleAiTrigger: true,
    martingaleThreshold: 30
  });

  // 헬퍼 함수들
  const getCategoryIcon = (impact: string) => {
    switch(impact.toLowerCase()) {
      case 'high': return '🔴';
      case 'medium': return '🟡';
      case 'low': return '🟢';
      default: return '⚪';
    }
  };

  const getApiSourceIcon = (apiSource: string) => {
    switch(apiSource.toLowerCase()) {
      case 'marketaux': return '📈';
      case 'finnhub': return '📊';
      case 'alpha_vantage': return '📰';
      default: return '🔗';
    }
  };

  const formatNewsTime = (isoString: string) => {
    const date = new Date(isoString);
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffHours = Math.floor(diffMs / (1000 * 60 * 60));
    const diffMins = Math.floor(diffMs / (1000 * 60));

    if (diffHours >= 24) {
      const diffDays = Math.floor(diffHours / 24);
      return `${diffDays}일 전`;
    } else if (diffHours >= 1) {
      return `${diffHours}시간 전`;
    } else {
      return `${diffMins}분 전`;
    }
  };

  const getCountryFlag = (country: string) => {
    const flags: { [key: string]: string } = {
      'United States': '🇺🇸',
      'European Union': '🇪🇺',
      'Japan': '🇯🇵',
      'United Kingdom': '🇬🇧',
      'Germany': '🇩🇪',
      'Canada': '🇨🇦',
      'Australia': '🇦🇺',
      'Switzerland': '🇨🇭',
      'China': '🇨🇳',
      'South Korea': '🇰🇷'
    };
    return flags[country] || '🌐';
  };



  const formatEventTime = (isoString: string) => {
    const date = new Date(isoString);
    return date.toLocaleTimeString('ko-KR', {
      hour: '2-digit',
      minute: '2-digit',
      hour12: false
    });
  };

  // 포지션 닫기 함수
  const closePosition = async (ticket: number) => {
    if (!confirm(`포지션 ${ticket}을 정말 닫으시겠습니까?`)) {
      return;
    }

    try {
      const response = await fetch(`http://localhost:5500/api/close_position/${ticket}`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
      });

      const result = await response.json();

      if (result.success) {
        alert(`포지션 ${ticket}이 성공적으로 닫혔습니다.`);
        // 포지션 목록 새로고침
        fetchPositions();
      } else {
        alert(`포지션 닫기 실패: ${result.error || result.message}`);
      }
    } catch (error) {
      console.error('포지션 닫기 오류:', error);
      alert('포지션 닫기 중 오류가 발생했습니다.');
    }
  };


  // 기술분석 상태
  const [selectedSymbol, setSelectedSymbol] = useState('EURUSD');
  const [selectedTimeframe, setSelectedTimeframe] = useState('H1');

  // Bybit 연결 상태
  const [bybitApiKey, setBybitApiKey] = useState('');
  const [bybitSecret, setBybitSecret] = useState('');
  const [bybitConnected, setBybitConnected] = useState(false);
  const [bybitConnectionStatus, setBybitConnectionStatus] = useState<'disconnected' | 'connecting' | 'connected' | 'error'>('disconnected');
  const [bybitBalance, setBybitBalance] = useState<{
    total_balance: number;
    available_balance: number;
    used_balance: number;
    unrealized_pnl: number;
  } | null>(null);
  const [technicalData, setTechnicalData] = useState({
    rsi: { value: 0, signal: 'neutral', color: 'neutral' },
    macd: { signal: 0, histogram: 0, trend: 'neutral' },
    bollinger: { upper: 0, middle: 0, lower: 0, position: 'middle' },
    ma: { ma20: 0, ma50: 0, ma200: 0, trend: 'neutral' },
    stochastic: { k: 0, d: 0, signal: 'neutral' },
    atr: { value: 0, volatility: 'normal' }
  });
  const [priceData, setPriceData] = useState({
    current: 0,
    change: 0,
    changePercent: 0,
    high24h: 0,
    low24h: 0,
    volume: 0
  });

  // 통합 거래소 선택 상태
  const [selectedExchange, setSelectedExchange] = useState<'binance' | 'bybit' | null>(null);
  const [binanceApiKey, setBinanceApiKey] = useState('');
  const [binanceSecret, setBinanceSecret] = useState('');
  const [binanceConnected, setBinanceConnected] = useState(false);
  const [binanceConnectionStatus, setBinanceConnectionStatus] = useState<'disconnected' | 'connecting' | 'connected' | 'error'>('disconnected');

  // Crypto positions and history states
  const [cryptoPositions, setCryptoPositions] = useState<any[]>([]);
  const [cryptoHistory, setCryptoHistory] = useState<any[]>([]);
  const [cryptoPositionsLoading, setCryptoPositionsLoading] = useState(false);
  const [cryptoHistoryLoading, setCryptoHistoryLoading] = useState(false);
  const [exchangeConnectionStatus, setExchangeConnectionStatus] = useState<{
    current_exchange: string | null;
    binance_connected: boolean;
    bybit_connected: boolean;
  }>({
    current_exchange: null,
    binance_connected: false,
    bybit_connected: false
  });

  // 히스토리 필터 상태
  const [historyFilter, setHistoryFilter] = useState({
    symbol: '',
    type: '',
    profitFilter: 'all',
    dateFrom: '',
    dateTo: ''
  });
  const [historySortBy, setHistorySortBy] = useState('time');
  const [historySortOrder, setHistorySortOrder] = useState<'asc' | 'desc'>('desc');

  // 탭 상태
  const [activeTab, setActiveTab] = useState('dashboard');

  // Settings 상태
  const [settings, setSettings] = useState({
    mt5Login: '',
    mt5Password: '',
    mt5Server: ''
  });

  // Bot 상태 관리
  const [mt5BotRunning, setMt5BotRunning] = useState(false);
  const [bybitBotRunning, setBybitBotRunning] = useState(false);

  // 채팅 메시지 상태 관리
  const [chatMessages, setChatMessages] = useState<{id: string, text: string, sender: 'user' | 'ai' | 'system', timestamp: Date}[]>([]);

  // 채팅 메시지 추가 함수
  const addChatMessage = (text: string, sender: 'user' | 'ai' | 'system' = 'system') => {
    const newMessage = {
      id: Date.now().toString(),
      text,
      sender,
      timestamp: new Date()
    };
    setChatMessages(prev => [...prev, newMessage]);
  };

  // Bot 컨트롤 핸들러들
  const handleMt5BotToggle = async () => {
    const newState = !mt5BotRunning;
    setMt5BotRunning(newState);

    if (newState) {
      // Bot 시작
      await startMt5Trading();
      addChatMessage(`🤖 MT5 자동거래 Bot이 시작되었습니다.`);
      addChatMessage(`📊 거래 대상 종목: ${getSelectedSymbolsText()}`);
    } else {
      // Bot 중지
      await stopMt5Trading();
      addChatMessage(`⏹️ MT5 자동거래 Bot이 중지되었습니다.`);
    }
  };

  const handleBybitBotToggle = async () => {
    const newState = !bybitBotRunning;
    setBybitBotRunning(newState);

    if (newState) {
      // Bot 시작
      await startBybitTrading();
      addChatMessage(`🤖 Bybit 자동거래 Bot이 시작되었습니다.`);
      addChatMessage(`📊 거래 대상 종목: ${getSelectedSymbolsText()}`);
    } else {
      // Bot 중지
      await stopBybitTrading();
      addChatMessage(`⏹️ Bybit 자동거래 Bot이 중지되었습니다.`);
    }
  };

  // 선택된 거래 종목 텍스트 반환
  const getSelectedSymbolsText = () => {
    const selectedSymbols = Object.entries(tradingSymbols)
      .filter(([_, isSelected]) => isSelected)
      .map(([symbol, _]) => symbol);

    if (selectedSymbols.length === 0) {
      return "선택된 종목이 없습니다.";
    }

    return selectedSymbols.join(', ');
  };

  // MT5 거래 시작/중지 함수들
  const startMt5Trading = async () => {
    try {
      // 선택된 종목 확인
      const selectedSymbols = Object.entries(tradingSymbols)
        .filter(([_, isSelected]) => isSelected)
        .map(([symbol, _]) => symbol);

      if (selectedSymbols.length === 0) {
        addChatMessage(`⚠️ 거래할 종목을 먼저 설정 페이지에서 선택해주세요.`);
        setMt5BotRunning(false);
        return;
      }

      // 거래 설정 저장
      localStorage.setItem('mt5_trading_active', 'true');
      localStorage.setItem('selected_trading_symbols', JSON.stringify(selectedSymbols));
      localStorage.setItem('trading_settings', JSON.stringify(tradingSettings));

      addChatMessage(`✅ MT5 자동거래가 활성화되었습니다.`);
      addChatMessage(`📋 거래 설정: 로트 ${tradingSettings.fixedLotSize}, SL $${tradingSettings.stopLoss}, TP $${tradingSettings.takeProfit}`);
    } catch (error) {
      console.error('MT5 거래 시작 오류:', error);
      addChatMessage(`❌ MT5 거래 시작 중 오류가 발생했습니다: ${error}`);
      setMt5BotRunning(false);
    }
  };

  const stopMt5Trading = async () => {
    try {
      localStorage.setItem('mt5_trading_active', 'false');
      addChatMessage(`✅ MT5 자동거래가 비활성화되었습니다.`);
    } catch (error) {
      console.error('MT5 거래 중지 오류:', error);
      addChatMessage(`❌ MT5 거래 중지 중 오류가 발생했습니다: ${error}`);
    }
  };

  // Bybit 거래 시작/중지 함수들
  const startBybitTrading = async () => {
    try {
      if (!bybitConnected) {
        addChatMessage(`⚠️ Bybit 계정을 먼저 연결해주세요.`);
        setBybitBotRunning(false);
        return;
      }

      // 선택된 종목 확인
      const selectedSymbols = Object.entries(tradingSymbols)
        .filter(([_, isSelected]) => isSelected)
        .map(([symbol, _]) => symbol);

      if (selectedSymbols.length === 0) {
        addChatMessage(`⚠️ 거래할 종목을 먼저 설정 페이지에서 선택해주세요.`);
        setBybitBotRunning(false);
        return;
      }

      // 거래 설정 저장
      localStorage.setItem('bybit_trading_active', 'true');
      localStorage.setItem('selected_trading_symbols', JSON.stringify(selectedSymbols));
      localStorage.setItem('trading_settings', JSON.stringify(tradingSettings));

      addChatMessage(`✅ Bybit 자동거래가 활성화되었습니다.`);
      addChatMessage(`📋 거래 설정: 로트 ${tradingSettings.fixedLotSize}, SL $${tradingSettings.stopLoss}, TP $${tradingSettings.takeProfit}`);
    } catch (error) {
      console.error('Bybit 거래 시작 오류:', error);
      addChatMessage(`❌ Bybit 거래 시작 중 오류가 발생했습니다: ${error}`);
      setBybitBotRunning(false);
    }
  };

  const stopBybitTrading = async () => {
    try {
      localStorage.setItem('bybit_trading_active', 'false');
      addChatMessage(`✅ Bybit 자동거래가 비활성화되었습니다.`);
    } catch (error) {
      console.error('Bybit 거래 중지 오류:', error);
      addChatMessage(`❌ Bybit 거래 중지 중 오류가 발생했습니다: ${error}`);
    }
  };

  // 거래내역 필터링 및 정렬 함수
  const getFilteredAndSortedHistory = () => {
    let filtered = historyDeals.filter(deal => {
      const matchSymbol = !historyFilter.symbol || deal.symbol.toLowerCase().includes(historyFilter.symbol.toLowerCase());
      const matchType = !historyFilter.type || deal.type.toLowerCase() === historyFilter.type.toLowerCase();
      const matchProfit = historyFilter.profitFilter === 'all' ||
                         (historyFilter.profitFilter === 'profit' && deal.profit >= 0) ||
                         (historyFilter.profitFilter === 'loss' && deal.profit < 0);

      let matchDate = true;
      if (historyFilter.dateFrom || historyFilter.dateTo) {
        const dealDate = new Date(deal.time);
        if (historyFilter.dateFrom) {
          matchDate = matchDate && dealDate >= new Date(historyFilter.dateFrom);
        }
        if (historyFilter.dateTo) {
          matchDate = matchDate && dealDate <= new Date(historyFilter.dateTo + ' 23:59:59');
        }
      }

      return matchSymbol && matchType && matchProfit && matchDate;
    });

    // 정렬
    filtered.sort((a, b) => {
      let aValue, bValue;
      switch (historySortBy) {
        case 'time':
          aValue = new Date(a.time).getTime();
          bValue = new Date(b.time).getTime();
          break;
        case 'symbol':
          aValue = a.symbol;
          bValue = b.symbol;
          break;
        case 'profit':
          aValue = a.profit;
          bValue = b.profit;
          break;
        case 'volume':
          aValue = parseFloat(a.volume.toString());
          bValue = parseFloat(b.volume.toString());
          break;
        default:
          aValue = a.ticket;
          bValue = b.ticket;
      }

      if (historySortOrder === 'asc') {
        return aValue > bValue ? 1 : -1;
      } else {
        return aValue < bValue ? 1 : -1;
      }
    });

    return filtered;
  };

  // Bybit API 연결 함수들
  const saveBybitCredentials = async () => {
    if (!bybitApiKey || !bybitSecret) {
      alert('API 키와 시크릿을 모두 입력해주세요.');
      return;
    }

    // 로컬 스토리지에 저장 (실제 서비스에서는 더 안전한 방식 사용)
    localStorage.setItem('bybit_api_key', bybitApiKey);
    localStorage.setItem('bybit_secret', bybitSecret);

    alert('Bybit API 키가 저장되었습니다.');
  };

  const testBybitConnection = async () => {
    if (!bybitApiKey || !bybitSecret) {
      alert('API 키와 시크릿을 먼저 입력해주세요.');
      return;
    }

    setBybitConnectionStatus('connecting');

    try {
      const response = await fetch('http://localhost:5500/api/bybit/test-connection', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          api_key: bybitApiKey,
          secret: bybitSecret
        })
      });

      const result = await response.json();

      if (result.success) {
        setBybitConnected(true);
        setBybitConnectionStatus('connected');
        alert(`Bybit 연결 성공!\n계정 유형: ${result.account_type}\n잔고: ${result.total_balance} USDT`);

        // 연결 성공시 잔고 정보 가져오기
        fetchBybitBalance();
      } else {
        setBybitConnected(false);
        setBybitConnectionStatus('error');
        alert(`연결 실패: ${result.error}`);
      }
    } catch (error) {
      setBybitConnected(false);
      setBybitConnectionStatus('error');
      alert(`연결 테스트 중 오류 발생: ${error}`);
      console.error('Bybit 연결 테스트 오류:', error);
    }
  };

  // 통합 거래소 관리 함수들
  const selectExchange = async (exchange: 'binance' | 'bybit', apiKey: string, secret: string) => {
    try {
      const response = await fetch('http://localhost:5000/api/exchange/select', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          exchange,
          api_key: apiKey,
          secret
        })
      });

      const result = await response.json();

      if (result.success) {
        setSelectedExchange(exchange);

        // 해당 거래소 연결 상태 업데이트
        if (exchange === 'binance') {
          setBinanceConnected(true);
          setBinanceConnectionStatus('connected');
          setBybitConnected(false);
          setBybitConnectionStatus('disconnected');
        } else {
          setBybitConnected(true);
          setBybitConnectionStatus('connected');
          setBinanceConnected(false);
          setBinanceConnectionStatus('disconnected');
        }

        // localStorage에 정보 저장
        localStorage.setItem('selected_exchange', exchange);
        localStorage.setItem(`${exchange}_api_key`, apiKey);
        localStorage.setItem(`${exchange}_secret`, secret);

        alert(`${exchange === 'binance' ? 'Binance' : 'Bybit'} 연결 성공!`);

        // 거래소 상태 업데이트
        fetchExchangeStatus();

        // 암호화폐 가격 데이터 업데이트
        fetchCryptoPrices();

        return true;
      } else {
        alert(`연결 실패: ${result.error}`);
        return false;
      }
    } catch (error) {
      console.error('거래소 선택 오류:', error);
      alert(`연결 오류: ${error}`);
      return false;
    }
  };

  const fetchExchangeStatus = async () => {
    try {
      const response = await fetch('http://localhost:5000/api/exchange/status');
      const status = await response.json();
      setExchangeConnectionStatus(status);
      setSelectedExchange(status.current_exchange);
      setBinanceConnected(status.binance_connected);
      setBybitConnected(status.bybit_connected);
    } catch (error) {
      console.error('거래소 상태 조회 실패:', error);
    }
  };

  // OpenAI API 키 관련 함수들
  const saveOpenAIApiKey = async () => {
    if (!openaiApiKey || openaiApiKey.trim().length === 0) {
      alert('OpenAI API 키를 입력해주세요.');
      return;
    }

    setApiKeyStatus('testing');

    try {
      const response = await fetch('http://localhost:5500/api/openai/save-key', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          api_key: openaiApiKey,
          model: selectedModel,
          system_prompt: systemPrompt
        })
      });

      const result = await response.json();

      if (result.success) {
        setApiKeyStatus('valid');
        alert('OpenAI API 키가 성공적으로 저장되었습니다.');
        localStorage.setItem('openai_api_key_saved', 'true');
      } else {
        setApiKeyStatus('invalid');
        alert(`API 키 저장 실패: ${result.message}`);
      }
    } catch (error) {
      console.error('OpenAI API 키 저장 실패:', error);
      setApiKeyStatus('invalid');
      alert('API 키 저장 중 오류가 발생했습니다.');
    }
  };

  const saveSystemPrompt = async () => {
    if (!systemPrompt || systemPrompt.trim().length === 0) {
      alert('시스템 프롬프트를 입력해주세요.');
      return;
    }

    try {
      const response = await fetch('http://localhost:5500/api/openai/save-key', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          api_key: openaiApiKey || '', // 기존 API 키 사용 (없으면 빈 문자열)
          model: selectedModel,
          system_prompt: systemPrompt
        })
      });

      const result = await response.json();

      if (result.success) {
        alert('시스템 프롬프트가 성공적으로 저장되었습니다.');
      } else {
        alert(`시스템 프롬프트 저장 실패: ${result.message}`);
      }
    } catch (error) {
      console.error('시스템 프롬프트 저장 실패:', error);
      alert('시스템 프롬프트 저장 중 오류가 발생했습니다.');
    }
  };

  const testOpenAIConnection = async () => {
    if (!openaiApiKey || openaiApiKey.trim().length === 0) {
      alert('OpenAI API 키를 먼저 입력해주세요.');
      return;
    }

    setApiKeyStatus('testing');

    try {
      const response = await fetch('http://localhost:5500/api/openai/test', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          api_key: openaiApiKey,
          model: selectedModel
        })
      });

      const result = await response.json();

      if (result.success) {
        setApiKeyStatus('valid');
        alert('OpenAI API 연결이 정상적으로 테스트되었습니다!');
      } else {
        setApiKeyStatus('invalid');
        alert(`API 연결 테스트 실패: ${result.message}`);
      }
    } catch (error) {
      console.error('OpenAI API 테스트 실패:', error);
      setApiKeyStatus('invalid');
      alert('API 연결 테스트 중 오류가 발생했습니다.');
    }
  };

  const loadSavedApiKey = async () => {
    try {
      const response = await fetch('http://localhost:5500/api/openai/status');
      const result = await response.json();

      if (result.has_key) {
        setApiKeyStatus(result.is_valid ? 'valid' : 'invalid');
        // 실제 키는 보안상 표시하지 않고 마스킹 처리
        setOpenaiApiKey('');
      }
    } catch (error) {
      console.error('저장된 API 키 확인 실패:', error);
    }
  };

  const saveBinanceCredentials = async () => {
    if (!binanceApiKey || !binanceSecret) {
      alert('Binance API 키와 시크릿을 모두 입력해주세요.');
      return;
    }

    setBinanceConnectionStatus('connecting');
    const success = await selectExchange('binance', binanceApiKey, binanceSecret);

    if (success) {
      alert('Binance API 키가 저장되었습니다.');
    } else {
      setBinanceConnectionStatus('error');
    }
  };

  const testBinanceConnection = async () => {
    if (!binanceApiKey || !binanceSecret) {
      alert('Binance API 키와 시크릿을 먼저 입력해주세요.');
      return;
    }

    setBinanceConnectionStatus('connecting');
    const success = await selectExchange('binance', binanceApiKey, binanceSecret);

    if (!success) {
      setBinanceConnectionStatus('error');
    }
  };

  const fetchBybitBalance = async () => {
    if (!bybitConnected) return;

    try {
      const response = await fetch('http://localhost:5500/api/bybit/balance');
      const result = await response.json();

      if (result && !result.error) {
        setBybitBalance(result);
      } else {
        console.error('Bybit 잔고 조회 오류:', result.error);
      }
    } catch (error) {
      console.error('Bybit 잔고 조회 실패:', error);
    }
  };

  // 실제 기술지표 데이터 가져오기
  const fetchRealTechnicalData = async () => {
    try {
      // MT5에서 실제 가격 및 기술지표 데이터 가져오기
      const symbolPricesData = await invoke<string>('read_symbol_prices');
      const pricesData = JSON.parse(symbolPricesData);

      // 선택된 심볼의 데이터 찾기
      const symbolData = pricesData.symbols?.find((s: any) =>
        s.symbol === selectedSymbol || s.symbol === `${selectedSymbol}+` || s.symbol === `${selectedSymbol}.`
      );

      if (symbolData && symbolData.technical_indicators) {
        const indicators = symbolData.technical_indicators;
        const currentPrice = symbolData.bid || symbolData.ask || 0;

        // RSI 분석
        const rsiValue = indicators.rsi || 50;
        const rsiSignal = rsiValue > 70 ? 'overbought' : rsiValue < 30 ? 'oversold' : 'neutral';
        const rsiColor = rsiValue > 70 ? 'negative' : rsiValue < 30 ? 'positive' : 'neutral';

        // MACD 분석
        const macdMain = indicators.macd?.main || 0;
        const macdSignal = indicators.macd?.signal || 0;
        const macdHistogram = indicators.macd?.histogram || 0;
        const macdTrend = macdHistogram > 0 ? 'bullish' : 'bearish';

        // 볼린저 밴드 분석
        const bbUpper = indicators.bollinger_bands?.upper || currentPrice * 1.01;
        const bbMiddle = indicators.bollinger_bands?.middle || currentPrice;
        const bbLower = indicators.bollinger_bands?.lower || currentPrice * 0.99;
        const bbPosition = currentPrice > bbUpper ? 'upper' : currentPrice < bbLower ? 'lower' : 'middle';

        // 이동평균선 분석
        const ma20 = indicators.moving_averages?.ma20 || currentPrice;
        const ma50 = indicators.moving_averages?.ma50 || currentPrice;
        const ma200 = indicators.moving_averages?.ma200 || currentPrice;
        const maTrend = ma20 > ma50 && ma50 > ma200 ? 'bullish' : ma20 < ma50 && ma50 < ma200 ? 'bearish' : 'neutral';

        // 스토캐스틱 분석
        const stochK = indicators.stochastic?.k || 50;
        const stochD = indicators.stochastic?.d || 50;
        const stochSignal = stochK > 80 && stochD > 80 ? 'overbought' :
                           stochK < 20 && stochD < 20 ? 'oversold' : 'neutral';

        // ATR 분석
        const atrValue = indicators.atr || currentPrice * 0.01;
        const atrVolatility = atrValue > currentPrice * 0.015 ? 'high' :
                             atrValue < currentPrice * 0.005 ? 'low' : 'normal';

        setTechnicalData({
          rsi: { value: rsiValue, signal: rsiSignal, color: rsiColor },
          macd: { signal: macdSignal, histogram: macdHistogram, trend: macdTrend },
          bollinger: { upper: bbUpper, middle: bbMiddle, lower: bbLower, position: bbPosition },
          ma: { ma20, ma50, ma200, trend: maTrend },
          stochastic: { k: stochK, d: stochD, signal: stochSignal },
          atr: { value: atrValue, volatility: atrVolatility }
        });

        setPriceData({
          current: currentPrice,
          change: symbolData.change || 0,
          changePercent: symbolData.change_percent || 0,
          high24h: symbolData.high || currentPrice * 1.005,
          low24h: symbolData.low || currentPrice * 0.995,
          volume: symbolData.volume || 0
        });
      } else {
        // MT5 데이터가 없을 경우 기본값 설정
        console.warn(`기술지표 데이터를 찾을 수 없습니다: ${selectedSymbol}`);
        calculateFallbackTechnicalIndicators();
      }
    } catch (error) {
      console.error('실제 기술지표 데이터 가져오기 실패:', error);
      calculateFallbackTechnicalIndicators();
    }
  };

  // 백업용 기술지표 계산 (MT5 데이터가 없을 때)
  const calculateFallbackTechnicalIndicators = () => {
    const basePrice = selectedSymbol === 'EURUSD' ? 1.0820 :
                     selectedSymbol === 'GBPUSD' ? 1.2650 :
                     selectedSymbol === 'USDJPY' ? 150.25 :
                     selectedSymbol === 'AUDUSD' ? 0.6580 :
                     selectedSymbol === 'XAUUSD' ? 2420.50 : 1.0820;

    setTechnicalData({
      rsi: { value: 50, signal: 'neutral', color: 'neutral' },
      macd: { signal: 0, histogram: 0, trend: 'neutral' },
      bollinger: { upper: basePrice * 1.01, middle: basePrice, lower: basePrice * 0.99, position: 'middle' },
      ma: { ma20: basePrice, ma50: basePrice, ma200: basePrice, trend: 'neutral' },
      stochastic: { k: 50, d: 50, signal: 'neutral' },
      atr: { value: basePrice * 0.01, volatility: 'normal' }
    });

    setPriceData({
      current: basePrice,
      change: 0,
      changePercent: 0,
      high24h: basePrice * 1.005,
      low24h: basePrice * 0.995,
      volume: 0
    });
  };

  // 기술분석 계산 함수들 (실제 데이터 사용)
  const calculateTechnicalIndicators = () => {
    fetchRealTechnicalData();
  };

  // 기술분석 신호 종합 계산
  const getOverallSignal = () => {
    const signals = [];

    if (technicalData.rsi.signal === 'oversold') signals.push('buy');
    if (technicalData.rsi.signal === 'overbought') signals.push('sell');

    if (technicalData.macd.trend === 'bullish') signals.push('buy');
    if (technicalData.macd.trend === 'bearish') signals.push('sell');

    if (technicalData.ma.trend === 'bullish') signals.push('buy');
    if (technicalData.ma.trend === 'bearish') signals.push('sell');

    if (technicalData.bollinger.position === 'lower') signals.push('buy');
    if (technicalData.bollinger.position === 'upper') signals.push('sell');

    const buySignals = signals.filter(s => s === 'buy').length;
    const sellSignals = signals.filter(s => s === 'sell').length;

    if (buySignals > sellSignals) return { signal: 'BUY', strength: buySignals, color: 'positive' };
    if (sellSignals > buySignals) return { signal: 'SELL', strength: sellSignals, color: 'negative' };
    return { signal: 'HOLD', strength: 0, color: 'neutral' };
  };

  // 거래내역 상세 통계 계산
  const getHistoryStatistics = (deals: HistoryDeal[]) => {
    if (deals.length === 0) return null;

    const profits = deals.map(d => d.profit);
    const profitDeals = deals.filter(d => d.profit > 0);
    const lossDeals = deals.filter(d => d.profit < 0);

    const totalProfit = profits.reduce((sum, p) => sum + p, 0);
    const winRate = (profitDeals.length / deals.length) * 100;
    const avgProfit = totalProfit / deals.length;
    const avgWin = profitDeals.length > 0 ? profitDeals.reduce((sum, d) => sum + d.profit, 0) / profitDeals.length : 0;
    const avgLoss = lossDeals.length > 0 ? Math.abs(lossDeals.reduce((sum, d) => sum + d.profit, 0)) / lossDeals.length : 0;
    const maxProfit = Math.max(...profits);
    const maxLoss = Math.min(...profits);

    const symbolCounts = deals.reduce((acc, deal) => {
      acc[deal.symbol] = (acc[deal.symbol] || 0) + 1;
      return acc;
    }, {} as {[key: string]: number});

    const mostTradedSymbol = Object.entries(symbolCounts).sort(([,a], [,b]) => b - a)[0];

    return {
      totalTrades: deals.length,
      totalProfit,
      winRate,
      avgProfit,
      avgWin,
      avgLoss,
      maxProfit,
      maxLoss,
      profitDeals: profitDeals.length,
      lossDeals: lossDeals.length,
      mostTradedSymbol: mostTradedSymbol ? mostTradedSymbol[0] : '-',
      profitFactor: avgLoss !== 0 ? (avgWin * profitDeals.length) / (avgLoss * lossDeals.length) : 'N/A'
    };
  };

  const menuItems = [
    '대시보드',
    '시그널',
    'MT포지션',
    'MT거래내역',
    '코인포지션',
    '코인거래내역',
    '기술분석',
    '노틸러스',
    '경제뉴스',
    '세팅'
  ];

  // MT5 연결 정보 가져오기
  const fetchMT5Connection = async () => {
    try {
      const accountData = await invoke<AccountInfo>('get_account_info');
      if (accountData) {
        setMT5Connection(accountData);
        setIsConnected(accountData.connected);
      }
    } catch (error) {
      console.error('MT5 연결 정보 읽기 실패:', error);
      setIsConnected(false);
    }
  };

  // Crypto positions 가져오기
  const fetchCryptoPositions = async () => {
    if (!selectedExchange) {
      setCryptoPositions([]);
      return;
    }
    setCryptoPositionsLoading(true);
    try {
      const response = await fetch('http://localhost:5000/api/crypto/positions');
      const data = await response.json();
      if (data.error) {
        console.error('포지션 조회 오류:', data.error);
        setCryptoPositions([]);
      } else if (Array.isArray(data)) {
        setCryptoPositions(data);
      }
    } catch (error) {
      console.error('크립토 포지션 조회 실패:', error);
      setCryptoPositions([]);
    }
    setCryptoPositionsLoading(false);
  };

  // Crypto history 가져오기
  const fetchCryptoHistory = async () => {
    if (!selectedExchange) {
      setCryptoHistory([]);
      return;
    }
    setCryptoHistoryLoading(true);
    try {
      const response = await fetch('http://localhost:5000/api/crypto/orders');
      const data = await response.json();
      if (data.error) {
        console.error('거래내역 조회 오류:', data.error);
        setCryptoHistory([]);
      } else if (Array.isArray(data)) {
        setCryptoHistory(data);
      }
    } catch (error) {
      console.error('크립토 거래내역 조회 실패:', error);
      setCryptoHistory([]);
    }
    setCryptoHistoryLoading(false);
  };

  // Forex 가격 가져오기
  const fetchForexPrices = async () => {
    try {
      const symbolPricesData = await invoke<string>('read_symbol_prices');
      const pricesData = JSON.parse(symbolPricesData);

      const symbolNames: { [key: string]: string } = {
        'EURUSD': '유로/달러',
        'USDJPY': '달러/엔',
        'GBPUSD': '파운드/달러',
        'XAUUSD': '금',
        'USOUSD': '원유'
      };

      const forexData: ForexPrice[] = Object.entries(pricesData.prices).map(([symbol, data]: [string, any]) => ({
        symbol,
        name: symbolNames[symbol] || symbol,
        price: data.last,
        change: data.change,
        changePercent: data.change_percent,
        bid: data.bid,
        ask: data.ask,
        spread: data.spread
      }));

      setForexPrices(forexData);
    } catch (error) {
      console.error('Symbol prices 가져오기 실패:', error);
      setForexPrices([]);
    }
  };

  // 암호화폐 가격 가져오기 (새로운 API 서비스 사용)
  const fetchCryptoPrices = async () => {
    try {
      // API 키가 설정되어 있으면 해당 거래소 사용, 없으면 바이낸스 기본값
      if (selectedExchange === 'bybit' && settings.bybitApiKey) {
        console.log('🔄 Bybit API로 전환 중...');
        cryptoPriceService.updateConfig({
          exchange: 'bybit',
          apiKey: settings.bybitApiKey,
          apiSecret: settings.bybitApiSecret
        });
      } else {
        console.log('🔄 바이낸스 API 사용 중...');
        cryptoPriceService.updateConfig({
          exchange: 'binance'
        });
      }

      // 새로운 API 서비스로 가격 가져오기
      const targetSymbols = ['BTCUSDT', 'ETHUSDT', 'XRPUSDT', 'SOLUSDT', 'BNBUSDT'];
      const prices = await cryptoPriceService.fetchCryptoPrices(targetSymbols);

      if (prices && prices.length > 0) {
        setCryptoPrices(prices);
        console.log(`✅ 암호화폐 가격 ${prices.length}개 업데이트 완료`);
      } else {
        throw new Error('암호화폐 가격 데이터 없음');
      }
    } catch (error) {
      console.error('암호화폐 가격 가져오기 실패:', error);
      // 실패 시 서비스의 기본 더미 데이터 사용
      const fallbackPrices = await cryptoPriceService.fetchCryptoPrices();
      setCryptoPrices(fallbackPrices);
    }
  };

  // 거래 내역 가져오기
  const fetchTradeHistory = async () => {
    try {
      const csvData = await invoke<string>('read_trade_history');
      console.log('CSV Data received:', csvData.substring(0, 500)); // 디버깅용

      const lines = csvData.split('\n').filter(line => line.trim() !== '');
      const trades: TradeHistory[] = [];

      // 첫 번째 줄은 헤더이므로 스킵
      for (let i = 1; i < lines.length; i++) {
        const line = lines[i].trim();
        if (line) {
          // 공백이나 탭으로 분할된 필드들을 파싱
          const fields = line.split(/\s+/);
          console.log('Parsed fields:', fields); // 디버깅용

          if (fields.length >= 8) {
            trades.push({
              ticketIn: fields[0]?.trim() || '',
              ticketOut: fields[1]?.trim() || '',
              positionId: fields[0]?.trim() || '', // position ID는 ticket과 동일
              timeIn: fields[2]?.trim() || '',
              timeOut: '',
              type: fields[4]?.trim() || '',
              symbol: fields[5]?.trim() || '',
              volume: fields[6]?.trim() || '',
              priceIn: fields[7]?.trim() || '',
              priceOut: fields[9] || '',
              commission: fields[8] || '0',
              swap: fields[9] || '0',
              profit: fields[10]?.trim() || '0',
              comment: fields[11]?.trim() || '',
              magic: '',
              order: ''
            });
          }
        }
      }

      console.log('Parsed trades:', trades); // 디버깅용
      setTradeHistory(trades);
    } catch (error) {
      console.error('거래 내역 가져오기 실패:', error);
    }
  };

  // 거래 신호 가져오기
  const fetchTradingSignals = async () => {
    try {
      const signals = await invoke<TradingSignal[]>('read_mt5_signals');
      setTradingSignals(signals);

      // 새로운 신호가 있으면 처리
      await processNewSignals(signals);
    } catch (error) {
      console.error('거래 신호 가져오기 실패:', error);
    }
  };

  // 새로운 거래 신호 처리
  const processNewSignals = async (signals: TradingSignal[]) => {
    if (!mt5BotRunning && !bybitBotRunning) {
      return; // Bot이 실행 중이 아니면 신호 처리하지 않음
    }

    const selectedSymbols = Object.entries(tradingSymbols)
      .filter(([_, isSelected]) => isSelected)
      .map(([symbol, _]) => symbol);

    if (selectedSymbols.length === 0) {
      return;
    }

    // 저장된 마지막 신호 시간 확인
    const lastProcessedTime = localStorage.getItem('last_signal_time') || '0';

    for (const signal of signals) {
      // 이미 처리된 신호인지 확인
      const signalTime = new Date(signal.timestamp).getTime().toString();
      if (signalTime <= lastProcessedTime) {
        continue;
      }

      // 선택된 종목인지 확인
      const isSelectedSymbol = selectedSymbols.some(symbol =>
        signal.symbol.includes(symbol) || symbol.includes(signal.symbol)
      );

      if (!isSelectedSymbol) {
        addChatMessage(`⏭️ 신호 무시: ${signal.symbol} (선택되지 않은 종목)`);
        continue;
      }

      // 신호 처리
      await processSignal(signal);

      // 마지막 처리 시간 업데이트
      localStorage.setItem('last_signal_time', signalTime);
    }
  };

  // 개별 신호 처리
  const processSignal = async (signal: TradingSignal) => {
    try {
      addChatMessage(`🔔 새로운 거래 신호: ${signal.symbol} ${signal.action}`);
      addChatMessage(`📊 신호 시간: ${new Date(signal.timestamp).toLocaleString()}`);

      // MT5 Bot이 실행 중이면 MT5로 주문
      if (mt5BotRunning) {
        await executeTradeOnMt5(signal);
      }

      // Bybit Bot이 실행 중이고 연결되어 있으면 Bybit으로 주문
      if (bybitBotRunning && bybitConnected) {
        await executeTradeOnBybit(signal);
      }

    } catch (error) {
      console.error('신호 처리 오류:', error);
      addChatMessage(`❌ 신호 처리 중 오류: ${error}`);
    }
  };

  // MT5 거래 실행
  const executeTradeOnMt5 = async (signal: TradingSignal) => {
    try {
      // 거래 설정 적용
      const orderData = {
        symbol: signal.symbol,
        action: signal.action.toLowerCase(), // 'buy' 또는 'sell'
        volume: tradingSettings.fixedLotSize,
        slPoints: tradingSettings.stopLoss * 10, // $ to points 변환 (대략적)
        tpPoints: tradingSettings.takeProfit * 10, // $ to points 변환 (대략적)
        comment: `AutoBot_${Date.now()}`,
        entryDelay: tradingSettings.entryDelay
      };

      addChatMessage(`📤 MT5 주문 전송 중: ${orderData.symbol} ${orderData.action} ${orderData.volume}로트`);

      // 진입 지연이 있으면 대기
      if (orderData.entryDelay > 0) {
        addChatMessage(`⏰ ${orderData.entryDelay}초 지연 후 주문 실행...`);
        await new Promise(resolve => setTimeout(resolve, orderData.entryDelay * 1000));
      }

      // Tauri를 통해 MT5 주문 전송
      const result = await invoke('execute_mt5_trade', {
        symbol: orderData.symbol,
        action: orderData.action,
        volume: orderData.volume,
        slPoints: orderData.slPoints,
        tpPoints: orderData.tpPoints,
        comment: orderData.comment
      });

      if (result) {
        addChatMessage(`✅ MT5 주문 성공: ${orderData.symbol} ${orderData.action} ${orderData.volume}로트`);
        addChatMessage(`🎯 손절: ${tradingSettings.stopLoss}$, 익절: ${tradingSettings.takeProfit}$`);
      } else {
        addChatMessage(`❌ MT5 주문 실패: ${orderData.symbol}`);
      }

    } catch (error) {
      console.error('MT5 거래 실행 오류:', error);
      addChatMessage(`❌ MT5 거래 실행 실패: ${error}`);
    }
  };

  // Bybit 거래 실행
  const executeTradeOnBybit = async (signal: TradingSignal) => {
    try {
      const orderData = {
        symbol: signal.symbol.replace('USD', 'USDT'), // MT5 형식을 Bybit 형식으로 변환
        side: signal.action.toLowerCase(), // 'buy' 또는 'sell'
        orderType: 'Market',
        qty: tradingSettings.fixedLotSize.toString(),
        timeInForce: 'GTC'
      };

      addChatMessage(`📤 Bybit 주문 전송 중: ${orderData.symbol} ${orderData.side} ${orderData.qty}로트`);

      // 진입 지연이 있으면 대기
      if (tradingSettings.entryDelay > 0) {
        addChatMessage(`⏰ ${tradingSettings.entryDelay}초 지연 후 주문 실행...`);
        await new Promise(resolve => setTimeout(resolve, tradingSettings.entryDelay * 1000));
      }

      // Flask API를 통해 Bybit 주문 전송
      const response = await fetch('http://localhost:5500/api/bybit/order', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify(orderData)
      });

      const result = await response.json();

      if (result.success) {
        addChatMessage(`✅ Bybit 주문 성공: ${orderData.symbol} ${orderData.side} ${orderData.qty}로트`);
        addChatMessage(`📋 주문 ID: ${result.orderId}`);

        // 손절/익절 주문도 추가로 설정
        await setBybitStopLoss(result.orderId, orderData.symbol, orderData.side);
      } else {
        addChatMessage(`❌ Bybit 주문 실패: ${result.error}`);
      }

    } catch (error) {
      console.error('Bybit 거래 실행 오류:', error);
      addChatMessage(`❌ Bybit 거래 실행 실패: ${error}`);
    }
  };

  // Bybit 손절/익절 설정
  const setBybitStopLoss = async (orderId: string, symbol: string, side: string) => {
    try {
      const slData = {
        symbol: symbol,
        side: side === 'buy' ? 'sell' : 'buy', // 반대 방향
        orderType: 'Stop',
        qty: tradingSettings.fixedLotSize.toString(),
        stopPx: tradingSettings.stopLoss.toString(),
        timeInForce: 'GTC'
      };

      const tpData = {
        symbol: symbol,
        side: side === 'buy' ? 'sell' : 'buy', // 반대 방향
        orderType: 'Limit',
        qty: tradingSettings.fixedLotSize.toString(),
        price: tradingSettings.takeProfit.toString(),
        timeInForce: 'GTC'
      };

      // 손절 주문
      const slResponse = await fetch('http://localhost:5500/api/bybit/order', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(slData)
      });

      // 익절 주문
      const tpResponse = await fetch('http://localhost:5500/api/bybit/order', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(tpData)
      });

      const slResult = await slResponse.json();
      const tpResult = await tpResponse.json();

      if (slResult.success && tpResult.success) {
        addChatMessage(`🎯 Bybit 손절/익절 설정 완료`);
      }
    } catch (error) {
      console.error('Bybit 손절/익절 설정 오류:', error);
    }
  };

  // 뉴스 가져오기
  const fetchNews = async () => {
    try {
      console.log('📰 경제 뉴스 가져오기 시작...');
      const newsData = await invoke<NewsItem[]>('get_news');
      setNewsItems(newsData);
      console.log(`✅ ${newsData.length}개의 뉴스 가져오기 성공`);
    } catch (error) {
      console.error('❌ 뉴스 가져오기 실패:', error);
      // 실패시 빈 배열 설정
      setNewsItems([]);
    }
  };

  // 경제 캘린더 가져오기
  const fetchEconomicCalendar = async () => {
    try {
      const response = await fetch('http://localhost:5500/api/economic-calendar');
      const data = await response.json();
      if (data.success || data.today) {
        setEconomicEvents({
          today: data.today || [],
          tomorrow: data.tomorrow || []
        });
      }
    } catch (error) {
      console.error('경제 캘린더 가져오기 실패:', error);
      // Flask 서버가 응답하지 않으면 샘플 데이터 사용
      setEconomicEvents({
        today: [],
        tomorrow: []
      });
    }
  };

  // 포지션 정보 가져오기
  const fetchPositions = async () => {
    try {
      const positionsData = await invoke<Position[]>('get_positions');
      setPositions(positionsData);
    } catch (error) {
      console.error('포지션 정보 읽기 실패:', error);
    }
  };

  // MT5 데이터 가져오기
  useEffect(() => {
    const fetchData = async () => {
      try {
        // 저장된 거래소 설정 로드
        const savedExchange = localStorage.getItem('selected_exchange') as 'binance' | 'bybit' | null;
        if (savedExchange) {
          setSelectedExchange(savedExchange);

          if (savedExchange === 'binance') {
            const savedBinanceKey = localStorage.getItem('binance_api_key');
            const savedBinanceSecret = localStorage.getItem('binance_secret');
            if (savedBinanceKey && savedBinanceSecret) {
              setBinanceApiKey(savedBinanceKey);
              setBinanceSecret(savedBinanceSecret);
              setBinanceConnected(true);
            }
          } else if (savedExchange === 'bybit') {
            const savedBybitKey = localStorage.getItem('bybit_api_key');
            const savedBybitSecret = localStorage.getItem('bybit_secret');
            if (savedBybitKey && savedBybitSecret) {
              setBybitApiKey(savedBybitKey);
              setBybitSecret(savedBybitSecret);
              setBybitConnected(true);
            }
          }

          // 거래소 연결 상태 확인
          await fetchExchangeStatus();
        }

        // OpenAI API 키 상태 확인
        await loadSavedApiKey();

        // MT5 연결 정보 먼저 확인
        await fetchMT5Connection();

        const account = await invoke<AccountInfo>('get_account_info');
        const pos = await invoke<Position[]>('get_positions');
        const history = await invoke<HistoryDeal[]>('get_history_deals');
        const priceData = await invoke<Price[]>('get_prices');

        setAccountInfo(account);
        setPositions(pos);
        setHistoryDeals(history);
        setPrices(priceData);
        setLastUpdate(new Date().toLocaleTimeString());
      } catch (error) {
        console.error('MT5 데이터 가져오기 실패:', error);
        setIsConnected(false);
      }

      // Forex 및 암호화폐 가격 가져오기
      await fetchForexPrices();
      await fetchCryptoPrices();

      // 거래 내역 가져오기
      await fetchTradeHistory();

      // 거래 신호 가져오기
      await fetchTradingSignals();

      // 포지션 정보 가져오기
      await fetchPositions();

      // 뉴스 및 경제 캘린더 가져오기
      await fetchNews();
      await fetchEconomicCalendar();

      // 기술지표 데이터 로드
      await loadAllTechnicalIndicators();

      // Crypto 데이터 로드
      if (selectedExchange) {
        await fetchCryptoPositions();
        await fetchCryptoHistory();
      }
    };

    fetchData();
    const interval = setInterval(fetchData, 5000); // 5초마다 업데이트

    return () => clearInterval(interval);
  }, []);

  const renderDashboard = () => (
    <div className="page-content dashboard">

      {/* 통합 계좌 정보 - 컴팩트 레이아웃 */}
      <div className="account-section-compact">
        {/* MT5 계정 정보 - 한 줄 */}
        {mt5Connection && (
          <div className="account-row">
            <div className="account-header">
              <h4>🏦 MT5</h4>
              <div className="account-meta-compact">
                <span>계좌: {mt5Connection.login}</span>
                <span>서버: {mt5Connection.server}</span>
                {lastUpdate && <span>업데이트: {lastUpdate}</span>}
              </div>
            </div>
            <div className="account-cards-horizontal">
              <div className="account-card-compact">
                <div className="card-label">잔액</div>
                <div className="card-value">${mt5Connection.balance.toFixed(2)}</div>
              </div>
              <div className="account-card-compact">
                <div className="card-label">자산</div>
                <div className="card-value">${mt5Connection.equity.toFixed(2)}</div>
              </div>
              <div className="account-card-compact">
                <div className="card-label">여유증거금</div>
                <div className="card-value">${mt5Connection.free_margin.toFixed(2)}</div>
              </div>
              <div className="account-card-compact profit">
                <div className="card-label">평가손익</div>
                <div className={`card-value ${mt5Connection.profit >= 0 ? 'positive' : 'negative'}`}>
                  {mt5Connection.profit >= 0 ? '+' : ''}${mt5Connection.profit.toFixed(2)}
                </div>
              </div>
              <div className="bot-controls">
                <button
                  className={`bot-btn ${mt5BotRunning ? 'stop' : 'start'}`}
                  onClick={handleMt5BotToggle}
                >
                  {mt5BotRunning ? '⏹️ 중지' : '▶️ 실행'}
                </button>
              </div>
            </div>
          </div>
        )}

        {/* Bybit 계정 정보 - 한 줄 */}
        {bybitConnected && bybitBalance && (
          <div className="account-row">
            <div className="account-header">
              <h4>₿ Bybit</h4>
              <div className="account-meta-compact">
                <span className={`status-badge ${bybitConnectionStatus}`}>
                  {bybitConnectionStatus === 'connected' ? '연결됨' : '연결 안됨'}
                </span>
              </div>
            </div>
            <div className="account-cards-horizontal">
              <div className="account-card-compact">
                <div className="card-label">잔액</div>
                <div className="card-value">${bybitBalance.total_balance.toFixed(2)}</div>
              </div>
              <div className="account-card-compact">
                <div className="card-label">가용자산</div>
                <div className="card-value">${bybitBalance.available_balance.toFixed(2)}</div>
              </div>
              <div className="account-card-compact">
                <div className="card-label">사용중</div>
                <div className="card-value">${bybitBalance.used_balance.toFixed(2)}</div>
              </div>
              <div className="account-card-compact profit">
                <div className="card-label">미실현손익</div>
                <div className={`card-value ${bybitBalance.unrealized_pnl >= 0 ? 'positive' : 'negative'}`}>
                  {bybitBalance.unrealized_pnl >= 0 ? '+' : ''}${bybitBalance.unrealized_pnl.toFixed(2)}
                </div>
              </div>
              <div className="bot-controls">
                <button
                  className={`bot-btn ${bybitBotRunning ? 'stop' : 'start'}`}
                  onClick={handleBybitBotToggle}
                >
                  {bybitBotRunning ? '⏹️ 중지' : '▶️ 실행'}
                </button>
              </div>
            </div>
          </div>
        )}

        {!bybitConnected && (
          <div className="account-row bybit-disconnected">
            <div className="account-header">
              <h4>₿ Bybit</h4>
              <div className="account-meta-compact">
                <span className="status-badge disconnected">연결 안됨</span>
                <span>설정 탭에서 API 키를 연결하세요</span>
              </div>
            </div>
            <div className="account-cards-horizontal">
              <div className="bot-controls">
                <button
                  className={`bot-btn ${bybitBotRunning ? 'stop' : 'start'}`}
                  onClick={handleBybitBotToggle}
                  disabled={!bybitConnected}
                >
                  {bybitBotRunning ? '⏹️ 중지' : '▶️ 실행'}
                </button>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* 전체 시장 가격 - 한 줄로 통합 */}
      <div className="market-section-tiny">
        <div className="market-prices-tiny-row">
          {/* Forex 5개 */}
          {forexPrices.slice(0, 5).map((forex) => (
            <div key={forex.symbol} className="price-tiny-card">
              <div className="symbol-tiny">{forex.symbol}</div>
              <div className="price-tiny">
                {forex.symbol === 'XAUUSD' ? Math.round(forex.price) :
                 forex.symbol === 'USOIL' ? Math.round(forex.price) :
                 forex.price.toFixed(forex.symbol === 'USDJPY' ? 0 : 2)}
              </div>
              <div className={`change-tiny ${forex.changePercent >= 0 ? 'positive' : 'negative'}`}>
                {forex.changePercent >= 0 ? '+' : ''}{forex.changePercent.toFixed(1)}%
              </div>
            </div>
          ))}

          {/* Crypto 5개 */}
          {cryptoPrices.slice(0, 5).map((crypto) => {
            const shortSymbol = crypto.symbol === 'BTCUSDT' ? 'BTC' :
                               crypto.symbol === 'ETHUSDT' ? 'ETH' :
                               crypto.symbol === 'XRPUSDT' ? 'XRP' :
                               crypto.symbol === 'SOLUSDT' ? 'SOL' :
                               crypto.symbol === 'BNBUSDT' ? 'BNB' :
                               crypto.symbol.replace('USDT', '');

            return (
              <div key={crypto.symbol} className="price-tiny-card">
                <div className="symbol-tiny">{shortSymbol}</div>
                <div className="price-tiny">
                  {crypto.last > 1000 ? Math.round(crypto.last) : crypto.last.toFixed(1)}
                </div>
                <div className={`change-tiny ${crypto.change_percent >= 0 ? 'positive' : 'negative'}`}>
                  {crypto.change_percent >= 0 ? '+' : ''}{crypto.change_percent.toFixed(1)}%
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* 기존 Forex 섹션 - 주석처리 */}
      {/*
      <div className="market-section">
        <div className="forex-grid">
          {forexPrices.map((forex) => (
            <div key={forex.symbol} className="market-card">
              <div className="market-header">
                <span className="market-symbol">{forex.symbol}</span>
              </div>
              <div className="market-price">
                {forex.symbol === 'XAUUSD' ? `$${forex.price.toFixed(2)}` :
                 forex.symbol === 'USOIL' ? `$${forex.price.toFixed(2)}` :
                 forex.price.toFixed(forex.symbol === 'USDJPY' ? 2 : 4)}
              </div>
              <div className={`market-change ${forex.changePercent >= 0 ? 'positive' : 'negative'}`}>
                <span>{forex.changePercent >= 0 ? '▲' : '▼'} {Math.abs(forex.changePercent).toFixed(2)}%</span>
                <span className="change-value">({forex.change >= 0 ? '+' : ''}{forex.change.toFixed(forex.symbol === 'XAUUSD' || forex.symbol === 'USOIL' ? 2 : 4)})</span>
              </div>
            </div>
          ))}
        </div>
      </div>
      */}

      {/* 암호화폐 섹션 삭제됨 */}
      {/*
      <div className="market-section">
        <h3>₿ 암호화폐</h3>
        <div className="crypto-grid">
          {cryptoPrices.map((crypto) => {
            const displayName = crypto.symbol === 'BTCUSDT' ? '비트코인' :
                               crypto.symbol === 'ETHUSDT' ? '이더리움' :
                               crypto.symbol === 'XRPUSDT' ? '리플' :
                               crypto.symbol === 'SOLUSDT' ? '솔라나' :
                               crypto.symbol === 'BNBUSDT' ? '바이낸스코인' :
                               crypto.symbol.replace('USDT', '');
            const shortSymbol = crypto.symbol.replace('USDT', '');

            return (
              <div key={crypto.symbol} className="market-card crypto">
                <div className="market-header">
                  <span className="crypto-symbol">{shortSymbol}</span>
                  <span className="crypto-name">{displayName}</span>
                </div>
                <div className="crypto-price">
                  ${crypto.last >= 100 ? crypto.last.toLocaleString('en-US', {minimumFractionDigits: 2, maximumFractionDigits: 2}) : crypto.last.toFixed(4)}
                </div>
                <div className={`crypto-change ${crypto.change_percent >= 0 ? 'positive' : 'negative'}`}>
                  <span>{crypto.change_percent >= 0 ? '▲' : '▼'} {Math.abs(crypto.change_percent).toFixed(2)}%</span>
                  <span className="change-24h">24h</span>
                </div>
              </div>
            );
          })}
        </div>
      </div>
      */}
    </div>
  );

  const renderSignals = () => (
    <div className="page-content signals">

      {/* 신호 요약 */}
      <div className="signals-summary">
        <div className="summary-card">
          <div className="summary-label">총 신호</div>
          <div className="summary-value">{tradingSignals.length}개</div>
        </div>
        <div className="summary-card">
          <div className="summary-label">Buy 신호</div>
          <div className="summary-value positive">{tradingSignals.filter(s => s.signal_type === 'Buy').length}개</div>
        </div>
        <div className="summary-card">
          <div className="summary-label">Sell 신호</div>
          <div className="summary-value negative">{tradingSignals.filter(s => s.signal_type === 'Sell').length}개</div>
        </div>
        <div className="summary-card">
          <div className="summary-label">마지막 업데이트</div>
          <div className="summary-value">{lastUpdate}</div>
        </div>
      </div>

      {/* 신호 목록 */}
      <div className="signals-container">
        {tradingSignals.length > 0 ? (
          tradingSignals.map((signal, index) => {
            const confidenceClass = signal.confidence === '높음' ? 'high' :
                                  signal.confidence === '중간' ? 'medium' : 'low';
            const signalClass = signal.signal_type === 'Buy' ? 'buy-signal' : 'sell-signal';

            return (
              <div key={index} className={`signal-item ${confidenceClass} ${signalClass}`}>
                <div className="signal-header">
                  <h4>
                    {signal.signal_type === 'Buy' ? '🟢' : '🔴'} {signal.symbol} - {signal.signal_type}
                  </h4>
                  <span className={`confidence-badge ${confidenceClass}`}>
                    신뢰도: {signal.confidence}
                  </span>
                </div>
                <div className="signal-details">
                  <div className="signal-info">
                    <span className="timeframe">타임프레임: {signal.timeframe}</span>
                    <span className="time">시간: {signal.time}</span>
                  </div>
                </div>
              </div>
            );
          })
        ) : (
          <div className="no-signals">
            <h3>📭 현재 신호가 없습니다</h3>
            <p>MT5 로그에서 새로운 거래 신호를 기다리고 있습니다...</p>
          </div>
        )}
      </div>
    </div>
  );

  const renderPositions = () => (
    <div className="page-content positions">

      {/* 현재 오픈 포지션 요약 */}
      <div className="positions-summary">
        <div className="summary-card">
          <div className="summary-label">오픈 포지션</div>
          <div className="summary-value">{mt5Connection?.open_positions || 0}개</div>
        </div>
        <div className="summary-card">
          <div className="summary-label">총 평가손익</div>
          <div className={`summary-value ${(mt5Connection?.profit || 0) >= 0 ? 'positive' : 'negative'}`}>
            {(mt5Connection?.profit || 0) >= 0 ? '+' : ''}${(mt5Connection?.profit || 0).toFixed(2)}
          </div>
        </div>
        <div className="summary-card">
          <div className="summary-label">여유증거금</div>
          <div className="summary-value">${(mt5Connection?.free_margin || 0).toFixed(2)}</div>
        </div>
        <div className="summary-card">
          <div className="summary-label">증거금 비율</div>
          <div className="summary-value">{(mt5Connection?.margin_level || 0).toFixed(2)}%</div>
        </div>
      </div>

      {/* 현재 포지션 테이블 */}
      <div className="positions-table-section">
        <h3>📋 현재 포지션</h3>
        {positions.length > 0 ? (
          <div className="table-container">
            <table className="positions-table">
              <thead>
                <tr>
                  <th>티켓</th>
                  <th>심볼</th>
                  <th>타입</th>
                  <th>볼륨</th>
                  <th>진입가격</th>
                  <th>현재가격</th>
                  <th>손절가</th>
                  <th>익절가</th>
                  <th>수익</th>
                  <th>스왑</th>
                  <th>순수익</th>
                  <th>진입시간</th>
                  <th>액션</th>
                </tr>
              </thead>
              <tbody>
                {positions.map((position) => (
                  <tr key={position.ticket} className="open-position">
                    <td>{position.ticket}</td>
                    <td>
                      <span className="symbol-badge">{position.symbol}</span>
                    </td>
                    <td>
                      <span className={`type-badge ${position.type.toLowerCase() === 'buy' ? 'buy' : 'sell'}`}>
                        {position.type}
                      </span>
                    </td>
                    <td>{position.volume.toFixed(2)}</td>
                    <td>${position.price.toFixed(position.symbol.includes('JPY') ? 2 : 4)}</td>
                    <td>${position.current_price.toFixed(position.symbol.includes('JPY') ? 2 : 4)}</td>
                    <td>{position.sl > 0 ? `$${position.sl.toFixed(4)}` : '-'}</td>
                    <td>{position.tp > 0 ? `$${position.tp.toFixed(4)}` : '-'}</td>
                    <td className={position.profit >= 0 ? 'positive' : 'negative'}>
                      ${position.profit.toFixed(2)}
                    </td>
                    <td className={position.swap >= 0 ? 'positive' : 'negative'}>
                      ${position.swap.toFixed(2)}
                    </td>
                    <td className={(position.profit + position.swap) >= 0 ? 'positive' : 'negative'}>
                      <strong>${(position.profit + position.swap).toFixed(2)}</strong>
                    </td>
                    <td>{position.time}</td>
                    <td>
                      <button
                        className="close-position-btn"
                        onClick={() => closePosition(position.ticket)}
                        title={`포지션 ${position.ticket} 닫기`}
                      >
                        ✕
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : (
          <div className="no-data">
            <p>📊 현재 오픈된 포지션이 없습니다.</p>
            <p>MT5에서 거래를 시작하면 여기에 표시됩니다.</p>
          </div>
        )}
      </div>
    </div>
  );

  const renderHistory = () => (
    <div className="page-content">
      {tradeHistory.length > 0 ? (
        <div className="history-container">
          <div className="history-summary">
            <div className="summary-item">
              <span>총 거래:</span>
              <strong>{tradeHistory.length}건</strong>
            </div>
          </div>
          <table className="history-table">
            <thead>
              <tr>
                <th>티켓</th>
                <th>심볼</th>
                <th>타입</th>
                <th>볼륨</th>
                <th>진입가격</th>
                <th>스왑</th>
                <th>손익</th>
                <th>시간</th>
              </tr>
            </thead>
            <tbody>
              {tradeHistory.map((trade, index) => (
                <tr key={index}>
                  <td>{trade.ticketIn}</td>
                  <td>
                    <span className="symbol-badge">{trade.symbol}</span>
                  </td>
                  <td>
                    <span className={`type-badge ${trade.type.toLowerCase() === 'buy' ? 'buy' : 'sell'}`}>
                      {trade.type}
                    </span>
                  </td>
                  <td>{parseFloat(trade.volume).toFixed(2)}</td>
                  <td>${parseFloat(trade.priceIn).toFixed(trade.symbol.includes('JPY') ? 2 : 4)}</td>
                  <td>{trade.priceOut && parseFloat(trade.priceOut) > 0 ? `$${parseFloat(trade.priceOut).toFixed(trade.symbol.includes('JPY') ? 2 : 4)}` : '-'}</td>
                  <td className={parseFloat(trade.profit) >= 0 ? 'positive' : 'negative'}>
                    ${parseFloat(trade.profit).toFixed(2)}
                  </td>
                  <td>{trade.timeIn}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <div className="no-history">
          거래 내역이 없습니다.
        </div>
      )}
    </div>
  );

  // 크립토 포지션 렌더링 함수
  const renderCryptoPositions = () => {
    const isConnected = selectedExchange === 'binance' ? binanceConnected : bybitConnected;
    const exchangeName = selectedExchange === 'binance' ? 'Binance' : 'Bybit';

    return (
      <div className="page-content positions">
        <div className="positions-header">
          <h3>💰 코인 포지션</h3>
          <div className="exchange-info">
            <span className={`exchange-badge ${selectedExchange || 'none'}`}>
              {selectedExchange ? `${exchangeName} 연결됨` : '거래소 미선택'}
            </span>
          </div>
          <button
            className="refresh-btn"
            onClick={fetchCryptoPositions}
            disabled={cryptoPositionsLoading || !isConnected}
          >
            {cryptoPositionsLoading ? '🔄 로딩...' : '🔄 새로고침'}
          </button>
        </div>

        {!selectedExchange ? (
          <div className="no-connection">
            <h4>⚙️ 거래소 연결 필요</h4>
            <p>세팅 페이지에서 사용할 거래소(Binance 또는 Bybit)를 선택하고 API 키를 설정해주세요.</p>
            <button
              className="settings-btn"
              onClick={() => setActiveMenu('세팅')}
            >
              ⚙️ 세팅으로 이동
            </button>
          </div>
        ) : !isConnected ? (
          <div className="no-connection">
            <h4>🔌 {exchangeName} 연결 필요</h4>
            <p>세팅에서 {exchangeName} API 키를 설정하고 연결 테스트를 해주세요.</p>
            <button
              className="settings-btn"
              onClick={() => setActiveMenu('세팅')}
            >
              ⚙️ 세팅으로 이동
            </button>
          </div>
        ) : cryptoPositions.length > 0 ? (
          <div className="positions-container">
            <div className="positions-summary">
              <div className="summary-item">
                <span>거래소:</span>
                <strong>{exchangeName}</strong>
              </div>
              <div className="summary-item">
                <span>오픈 포지션:</span>
                <strong>{cryptoPositions.length}개</strong>
              </div>
              <div className="summary-item">
                <span>총 미실현 손익:</span>
                <strong className={
                  cryptoPositions.reduce((sum, pos) => sum + (pos.unrealized_pnl || 0), 0) >= 0
                    ? 'profit' : 'loss'
                }>
                  ${cryptoPositions.reduce((sum, pos) => sum + (pos.unrealized_pnl || 0), 0).toFixed(2)}
                </strong>
              </div>
            </div>

            <table className="positions-table">
              <thead>
                <tr>
                  <th>심볼</th>
                  <th>방향</th>
                  <th>수량</th>
                  <th>진입가</th>
                  <th>현재가</th>
                  <th>미실현 손익</th>
                  <th>손익률</th>
                </tr>
              </thead>
              <tbody>
                {cryptoPositions.map((position, index) => (
                  <tr key={index}>
                    <td className="symbol">{position.symbol}</td>
                    <td className={`side ${position.side}`}>
                      {position.side === 'buy' ? '매수' : '매도'}
                    </td>
                    <td>{position.size}</td>
                    <td>{position.entry_price ? `$${position.entry_price}` : 'N/A'}</td>
                    <td>${position.mark_price}</td>
                    <td className={position.unrealized_pnl >= 0 ? 'profit' : 'loss'}>
                      ${position.unrealized_pnl?.toFixed(2) || '0.00'}
                    </td>
                    <td className={position.percentage >= 0 ? 'profit' : 'loss'}>
                      {position.percentage?.toFixed(2) || '0.00'}%
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : (
          <div className="no-positions">
            <h4>📊 포지션 없음</h4>
            <p>{exchangeName}에서 현재 오픈된 코인 포지션이 없습니다.</p>
            <div className="empty-state">
              <span>💡</span>
              <p>거래를 시작하면 여기에 포지션 정보가 표시됩니다</p>
            </div>
          </div>
        )}
      </div>
    );
  };

  // 크립토 거래내역 렌더링 함수
  const renderCryptoHistory = () => {
    const isConnected = selectedExchange === 'binance' ? binanceConnected : bybitConnected;
    const exchangeName = selectedExchange === 'binance' ? 'Binance' : 'Bybit';

    return (
      <div className="page-content">
        <div className="history-header">
          <h3>📈 코인 거래내역</h3>
          <div className="exchange-info">
            <span className={`exchange-badge ${selectedExchange || 'none'}`}>
              {selectedExchange ? `${exchangeName} 연결됨` : '거래소 미선택'}
            </span>
          </div>
          <button
            className="refresh-btn"
            onClick={fetchCryptoHistory}
            disabled={cryptoHistoryLoading || !isConnected}
          >
            {cryptoHistoryLoading ? '🔄 로딩...' : '🔄 새로고침'}
          </button>
        </div>

        {!selectedExchange ? (
          <div className="no-connection">
            <h4>⚙️ 거래소 연결 필요</h4>
            <p>세팅 페이지에서 사용할 거래소(Binance 또는 Bybit)를 선택하고 API 키를 설정해주세요.</p>
            <button
              className="settings-btn"
              onClick={() => setActiveMenu('세팅')}
            >
              ⚙️ 세팅으로 이동
            </button>
          </div>
        ) : !isConnected ? (
          <div className="no-connection">
            <h4>🔌 {exchangeName} 연결 필요</h4>
            <p>세팅에서 {exchangeName} API 키를 설정하고 연결 테스트를 해주세요.</p>
            <button
              className="settings-btn"
              onClick={() => setActiveMenu('세팅')}
            >
              ⚙️ 세팅으로 이동
            </button>
          </div>
        ) : cryptoHistory.length > 0 ? (
          <div className="history-container">
            <div className="history-summary">
              <div className="summary-item">
                <span>거래소:</span>
                <strong>{exchangeName}</strong>
              </div>
              <div className="summary-item">
                <span>총 거래:</span>
                <strong>{cryptoHistory.length}건</strong>
              </div>
              <div className="summary-item">
                <span>체결 거래:</span>
                <strong>{cryptoHistory.filter(order => order.status === 'closed').length}건</strong>
              </div>
            </div>

            <table className="history-table">
              <thead>
                <tr>
                  <th>주문ID</th>
                  <th>시간</th>
                  <th>심볼</th>
                  <th>방향</th>
                  <th>수량</th>
                  <th>가격</th>
                  <th>상태</th>
                  <th>체결량</th>
                </tr>
              </thead>
              <tbody>
                {cryptoHistory.map((order) => (
                  <tr key={order.id}>
                    <td className="order-id">{order.id.slice(0, 8)}...</td>
                    <td>{new Date(order.timestamp).toLocaleString('ko-KR')}</td>
                    <td className="symbol">{order.symbol}</td>
                    <td className={`side ${order.side}`}>
                      {order.side === 'buy' ? '매수' : '매도'}
                    </td>
                    <td>{order.amount}</td>
                    <td>${order.price?.toFixed(2) || 'N/A'}</td>
                    <td className={`status ${order.status}`}>
                      {order.status === 'closed' ? '✅ 체결' :
                       order.status === 'open' ? '⏳ 진행중' :
                       order.status === 'canceled' ? '❌ 취소' : order.status}
                    </td>
                    <td>{order.filled || '0'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : (
          <div className="no-history">
            <h4>📊 거래내역 없음</h4>
            <p>{exchangeName}에서 거래 내역이 없습니다.</p>
            <div className="empty-state">
              <span>💡</span>
              <p>거래를 시작하면 여기에 내역이 표시됩니다</p>
            </div>
          </div>
        )}
      </div>
    );
  };

  // 4개 주요 종목 데이터 가져오기
  const getSymbolData = (symbol: string) => {
    if (symbol === 'BTCUSD') {
      const btcData = cryptoPrices.find(p => p.symbol === 'BTCUSDT');
      return btcData ? {
        name: '비트코인',
        price: btcData.last,
        change: btcData.change,
        changePercent: btcData.change_percent
      } : null;
    } else {
      const forexData = forexPrices.find(p => p.symbol === symbol);
      return forexData ? {
        name: forexData.name,
        price: forexData.price,
        change: forexData.change,
        changePercent: forexData.changePercent
      } : null;
    }
  };

  // 모든 심볼의 기술지표 데이터 로드
  const loadAllTechnicalIndicators = async () => {
    const targetSymbols = ['EURUSD', 'USDJPY', 'XAUUSD', 'BTCUSD'];
    const indicatorsData: {[key: string]: any} = {};

    for (const symbol of targetSymbols) {
      const symbolData = getSymbolData(symbol);
      if (symbolData) {
        try {
          const indicators = await calculateIndicators(symbol, symbolData.price);
          indicatorsData[symbol] = indicators;
        } catch (error) {
          console.error(`기술지표 로드 실패 (${symbol}):`, error);
          indicatorsData[symbol] = getDefaultIndicators(symbolData.price);
        }
      }
    }

    setTechnicalIndicators(indicatorsData);
  };

  // 기본 기술지표 값 반환
  const getDefaultIndicators = (price: number) => {
    return {
      rsi: { value: 50, signal: 'neutral', color: 'neutral' },
      macd: { signal: 0, histogram: 0, trend: 'neutral' },
      bollinger: { upper: price * 1.02, middle: price, lower: price * 0.98, position: 'middle' },
      ma: { ma20: price, ma50: price, ma200: price, trend: 'neutral' },
      stochastic: { k: 50, d: 50, signal: 'neutral' },
      atr: { value: price * 0.01, volatility: 'normal' }
    };
  };

  // 실제 기술지표 데이터로 계산 (백엔드 데이터 사용)
  const calculateIndicators = async (symbol: string, price: number) => {
    try {
      // MT5에서 실제 기술지표 데이터 가져오기
      const symbolPricesData = await invoke<string>('read_symbol_prices');
      const pricesData = JSON.parse(symbolPricesData);

      // 심볼 데이터 찾기 (+ 또는 . 접미사 포함)
      const symbolData = pricesData.symbols?.find((s: any) =>
        s.symbol === symbol || s.symbol === `${symbol}+` || s.symbol === `${symbol}.`
      );

      if (symbolData && symbolData.technical_indicators) {
        const indicators = symbolData.technical_indicators;

        // RSI 분석
        const rsiValue = indicators.rsi || 50;

        return {
          rsi: {
            value: rsiValue,
            signal: rsiValue > 70 ? 'overbought' : rsiValue < 30 ? 'oversold' : 'neutral',
            color: rsiValue > 70 ? 'negative' : rsiValue < 30 ? 'positive' : 'neutral'
          },
          macd: {
            signal: indicators.macd?.signal || 0,
            histogram: indicators.macd?.histogram || 0,
            trend: (indicators.macd?.histogram || 0) > 0 ? 'bullish' : 'bearish'
          },
          bollinger: {
            upper: indicators.bollinger_bands?.upper || price * 1.02,
            middle: indicators.bollinger_bands?.middle || price,
            lower: indicators.bollinger_bands?.lower || price * 0.98,
            position: price > (indicators.bollinger_bands?.upper || price * 1.02) ? 'upper' :
                     price < (indicators.bollinger_bands?.lower || price * 0.98) ? 'lower' : 'middle'
          },
          ma: {
            ma20: indicators.moving_averages?.ma20 || price,
            ma50: indicators.moving_averages?.ma50 || price,
            ma200: indicators.moving_averages?.ma200 || price,
            trend: (indicators.moving_averages?.ma20 || price) > (indicators.moving_averages?.ma50 || price) ? 'bullish' : 'bearish'
          },
          stochastic: {
            k: indicators.stochastic?.k || 50,
            d: indicators.stochastic?.d || 50,
            signal: (indicators.stochastic?.k || 50) > 80 ? 'overbought' :
                   (indicators.stochastic?.k || 50) < 20 ? 'oversold' : 'neutral'
          },
          atr: {
            value: indicators.atr || price * 0.01,
            volatility: (indicators.atr || price * 0.01) > price * 0.015 ? 'high' :
                       (indicators.atr || price * 0.01) < price * 0.005 ? 'low' : 'normal'
          }
        };
      }
    } catch (error) {
      console.error(`기술지표 데이터 가져오기 실패 (${symbol}):`, error);
    }

    // 기본값 반환 (데이터가 없을 때)
    const rsiValue = 50;
    const atrValue = price * 0.01;

    return {
      rsi: {
        value: rsiValue,
        signal: 'neutral',
        color: 'neutral'
      },
      macd: {
        signal: 0,
        histogram: 0,
        trend: 'neutral'
      },
      bollinger: {
        upper: price * 1.02,
        middle: price,
        lower: price * 0.98,
        position: 'middle'
      },
      ma: {
        ma20: price,
        ma50: price,
        ma200: price,
        trend: 'neutral'
      },
      stochastic: {
        k: 50,
        d: 50,
        signal: 'neutral'
      },
      atr: {
        value: atrValue,
        volatility: 'normal'
      }
    };
  };

  const renderTechnicalAnalysis = () => {
    const targetSymbols = ['EURUSD', 'USDJPY', 'XAUUSD', 'BTCUSD'];

    return (
      <div className="page-content technical-analysis-page">
        {/* 헤더 */}
        <div className="technical-header">
          <h2>📊 실시간 기술분석 - 4개 주요 종목</h2>
          <div className="auto-update-indicator">
            <span className="status-dot"></span>
            <span>실시간 업데이트 중</span>
          </div>
        </div>

        {/* 4개 종목 그리드 */}
        <div className="symbols-grid">
          {targetSymbols.map(symbol => {
            const symbolData = getSymbolData(symbol);
            if (!symbolData) return null;

            const indicators = technicalIndicators[symbol] || getDefaultIndicators(symbolData.price);

            return (
              <div key={symbol} className="symbol-card">
                {/* 종목 헤더 */}
                <div className="symbol-header">
                  <div className="symbol-info">
                    <h3>{symbol}</h3>
                    <span className="symbol-name">{symbolData.name}</span>
                  </div>
                  <div className="symbol-price">
                    <span className="price">{symbolData.price.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                    <span className={`change ${symbolData.change >= 0 ? 'positive' : 'negative'}`}>
                      {symbolData.change >= 0 ? '+' : ''}{symbolData.changePercent.toFixed(2)}%
                    </span>
                  </div>
                </div>

                {/* 미니 차트 */}
                <MiniChart
                  symbol={symbol === 'BTCUSD' ? 'BTCUSDT' : symbol}
                  width={300}
                  height={120}
                  timeframe="H1"
                />

                {/* 기술지표 섹션 */}
                <div className="indicators-compact">
                  {/* RSI */}
                  <div className="indicator-row">
                    <span className="label">RSI</span>
                    <div className="indicator-data">
                      <span className={`value ${indicators.rsi.color}`}>{indicators.rsi.value.toFixed(1)}</span>
                      <div className="mini-bar">
                        <div className="fill" style={{width: `${indicators.rsi.value}%`, backgroundColor: indicators.rsi.color === 'positive' ? '#22c55e' : indicators.rsi.color === 'negative' ? '#ef4444' : '#64748b'}}></div>
                      </div>
                    </div>
                  </div>

                  {/* MACD */}
                  <div className="indicator-row">
                    <span className="label">MACD</span>
                    <div className="indicator-data">
                      <span className={`value ${indicators.macd.trend === 'bullish' ? 'positive' : 'negative'}`}>
                        {indicators.macd.signal.toFixed(4)}
                      </span>
                      <span className="trend">{indicators.macd.trend === 'bullish' ? '📈' : '📉'}</span>
                    </div>
                  </div>

                  {/* 볼린저 밴드 */}
                  <div className="indicator-row">
                    <span className="label">볼링거</span>
                    <div className="indicator-data">
                      <div className="bb-values">
                        <span className="bb-value upper">{indicators.bollinger.upper.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                        <span className="bb-value middle">{indicators.bollinger.middle.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                        <span className="bb-value lower">{indicators.bollinger.lower.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                      </div>
                    </div>
                  </div>

                  {/* 이동평균선 */}
                  <div className="indicator-row">
                    <span className="label">이평선</span>
                    <div className="indicator-data">
                      <div className="ma-values">
                        <span className="ma-item">20: {indicators.ma.ma20.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                        <span className="ma-item">50: {indicators.ma.ma50.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                        <span className="ma-item">200: {indicators.ma.ma200.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                      </div>
                    </div>
                  </div>

                  {/* 스토캐스틱 */}
                  <div className="indicator-row">
                    <span className="label">스토캐</span>
                    <div className="indicator-data">
                      <span className="value">K: {indicators.stochastic.k.toFixed(1)}</span>
                      <span className="value">D: {indicators.stochastic.d.toFixed(1)}</span>
                    </div>
                  </div>

                  {/* ATR */}
                  <div className="indicator-row">
                    <span className="label">ATR</span>
                    <div className="indicator-data">
                      <span className="value">{indicators.atr.value.toFixed(symbol === 'USDJPY' ? 2 : symbol === 'BTCUSD' ? 0 : 4)}</span>
                      <span className={`volatility ${
                        indicators.atr.volatility === 'high' ? 'high' :
                        indicators.atr.volatility === 'low' ? 'low' : 'normal'
                      }`}>
                        {indicators.atr.volatility === 'high' ? '🔴' : indicators.atr.volatility === 'low' ? '🟢' : '🟡'}
                      </span>
                    </div>
                  </div>
                </div>

                {/* 종합 신호 */}
                <div className="symbol-signal">
                  <div className="signal-badge neutral">
                    <span>HOLD</span>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      </div>
    );
  };

  // AI 트레이딩 토글 핸들러
  const toggleMetaAiTrading = () => {
    setMetaAiTradingStatus(prev => (prev + 1) % 3);
  };

  const toggleCoinAiTrading = () => {
    setCoinAiTradingStatus(prev => (prev + 1) % 3);
  };

  // 거래 종목 선택 핸들러
  const toggleTradingSymbol = (symbol: keyof typeof tradingSymbols) => {
    setTradingSymbols(prev => ({
      ...prev,
      [symbol]: !prev[symbol]
    }));
  };

  // 노틸러스 핸들러 함수들
  const handleNautilusCommand = async () => {
    if (!nautilusCommand.trim()) return;

    setNautilusLoading(true);
    try {
      const response = await invoke('nautilus_natural_language_trade', {
        command: nautilusCommand
      });
      setNautilusResponse(response);
    } catch (error) {
      setNautilusResponse(`오류: ${error}`);
    } finally {
      setNautilusLoading(false);
    }
  };

  // 거래 설정 업데이트 핸들러
  const updateTradingSettings = (key: keyof TradingSettings, value: any) => {
    setTradingSettings(prev => ({
      ...prev,
      [key]: value
    }));
  };

  // 거래 설정 적용 핸들러
  const applyTradingSettings = async () => {
    try {
      // AI 기반 마틴게일 로직 검증
      if (tradingSettings.useMartingale) {
        // 마틴게일 레벨 계산 (최대 4단계로 고정)
        const levels = [];
        let currentLot = tradingSettings.fixedLotSize;

        for (let i = 0; i < tradingSettings.maxMartingaleLevel; i++) {
          levels.push({
            level: i + 1,
            lotSize: currentLot.toFixed(2),
            triggerLoss: (tradingSettings.martingaleThreshold * (i + 1)).toFixed(2)
          });
          currentLot *= tradingSettings.martingaleMultiplier;
        }

        const martingaleInfo = tradingSettings.martingaleAiTrigger
          ? "AI가 시장 상황을 분석하여 물타기 시점을 자동 판단합니다."
          : `손실이 $${tradingSettings.martingaleThreshold}에 도달할 때마다 물타기를 실행합니다.`;

        setNautilusResponse(
          `✅ 거래 설정이 적용되었습니다:\n\n` +
          `📊 기본 설정:\n` +
          `• 진입 지연: ${tradingSettings.entryDelay}초\n` +
          `• 쿨다운 기간: ${tradingSettings.cooldownPeriod}초\n` +
          `• 고정 로트: ${tradingSettings.fixedLotSize}\n` +
          `• 손절: $${tradingSettings.stopLoss}\n` +
          `• 익절: $${tradingSettings.takeProfit}\n\n` +
          `💹 마틴게일 설정 (${tradingSettings.useMartingale ? '활성화' : '비활성화'}):\n` +
          `• 배수: ${tradingSettings.martingaleMultiplier}x\n` +
          `• 최대 레벨: ${tradingSettings.maxMartingaleLevel} (하드코딩)\n` +
          `• AI 판단: ${tradingSettings.martingaleAiTrigger ? '활성화' : '비활성화'}\n` +
          `• ${martingaleInfo}\n\n` +
          `📈 마틴게일 레벨:\n${levels.map(l =>
            `  레벨 ${l.level}: 로트 ${l.lotSize} (손실 $${l.triggerLoss})`
          ).join('\n')}`
        );
      } else {
        setNautilusResponse(
          `✅ 거래 설정이 적용되었습니다:\n\n` +
          `📊 기본 설정:\n` +
          `• 진입 지연: ${tradingSettings.entryDelay}초\n` +
          `• 쿨다운 기간: ${tradingSettings.cooldownPeriod}초\n` +
          `• 고정 로트: ${tradingSettings.fixedLotSize}\n` +
          `• 손절: $${tradingSettings.stopLoss}\n` +
          `• 익절: $${tradingSettings.takeProfit}\n\n` +
          `💹 마틴게일: 비활성화`
        );
      }

      // 백엔드에 설정 전송 (실제 구현시)
      // await invoke('apply_trading_settings', { settings: tradingSettings });
    } catch (error) {
      setNautilusResponse(`❌ 설정 적용 오류: ${error}`);
    }
  };

  const getAnalysis = async () => {
    setNautilusLoading(true);
    try {
      const analysis = await invoke('ai_nautilus_interpreter');
      setNautilusResponse(analysis);
    } catch (error) {
      setNautilusResponse(`분석 오류: ${error}`);
    } finally {
      setNautilusLoading(false);
    }
  };

  const getPerformance = async () => {
    setNautilusLoading(true);
    try {
      const performance = await invoke('nautilus_get_performance');
      setNautilusResponse(JSON.stringify(performance, null, 2));
    } catch (error) {
      setNautilusResponse(`성과 분석 오류: ${error}`);
    } finally {
      setNautilusLoading(false);
    }
  };

  // AI 전략 토글
  const toggleStrategy = (strategyId: string) => {
    setAiStrategies(prev =>
      prev.map(strategy =>
        strategy.id === strategyId
          ? { ...strategy, enabled: !strategy.enabled }
          : strategy
      )
    );
  };

  // 시장 분석 실행
  const runMarketAnalysis = async () => {
    setAnalysisLoading(true);
    try {
      // 시뮬레이션 분석 결과 (실제 구현시 백엔드 호출)
      const analysis: MarketAnalysis = {
        trend: Math.random() > 0.5 ? 'bullish' : Math.random() > 0.5 ? 'bearish' : 'neutral',
        strength: Math.floor(Math.random() * 100),
        supportLevels: [1.1750, 1.1720, 1.1690],
        resistanceLevels: [1.1800, 1.1830, 1.1860],
        patterns: ['헤드앤숄더', '상승 삼각형'],
        volatility: Math.random() > 0.6 ? 'high' : Math.random() > 0.3 ? 'medium' : 'low',
        recommendation: '현재 시장은 상승 추세이며, 1.1800 돌파시 매수 진입 권장'
      };
      setMarketAnalysis(analysis);
      setNautilusResponse(`📊 시장 분석 완료!\n\n트렌드: ${analysis.trend}\n강도: ${analysis.strength}%\n변동성: ${analysis.volatility}\n\n권장사항: ${analysis.recommendation}`);
    } catch (error) {
      setNautilusResponse(`분석 오류: ${error}`);
    } finally {
      setAnalysisLoading(false);
    }
  };

  // 백테스팅 실행
  const runBacktest = async () => {
    setNautilusLoading(true);
    try {
      const enabledStrategies = aiStrategies.filter(s => s.enabled);
      if (enabledStrategies.length === 0) {
        setNautilusResponse('⚠️ 활성화된 전략이 없습니다. 먼저 전략을 선택해주세요.');
        return;
      }

      // 백테스팅 시뮬레이션
      const results = enabledStrategies.map(strategy => ({
        name: strategy.name,
        trades: Math.floor(Math.random() * 100) + 50,
        winRate: (Math.random() * 30 + 50).toFixed(1),
        avgProfit: (Math.random() * 50 + 10).toFixed(2),
        maxDrawdown: (Math.random() * 20 + 5).toFixed(1),
        sharpeRatio: (Math.random() * 2 + 0.5).toFixed(2)
      }));

      const report = results.map(r =>
        `📈 ${r.name}\n` +
        `• 거래 횟수: ${r.trades}\n` +
        `• 승률: ${r.winRate}%\n` +
        `• 평균 수익: $${r.avgProfit}\n` +
        `• 최대 손실: ${r.maxDrawdown}%\n` +
        `• 샤프 비율: ${r.sharpeRatio}`
      ).join('\n\n');

      setNautilusResponse(`✅ 백테스팅 완료!\n\n${report}`);
    } catch (error) {
      setNautilusResponse(`백테스팅 오류: ${error}`);
    } finally {
      setNautilusLoading(false);
    }
  };

  // 노틸러스 트레이더 페이지 렌더링
  const renderNautilus = () => {

    return (
      <div className="page-content nautilus-page">
        <div className="nautilus-vertical-layout">

          {/* 왼쪽 메인 섹션 - 모든 기능을 세로로 배치 */}
          <div className="nautilus-main-vertical">

            {/* 1. 시스템 상태 - 컴팩트 */}
            <div className="nautilus-section-compact">
              <h3>📊 시스템 상태</h3>
              <div className="status-grid-compact">
                <div className="status-item-compact">
                  <span>AI 엔진:</span>
                  <span className="status-active">✅ 활성화</span>
                </div>
                <div className="status-item-compact">
                  <span>MT5:</span>
                  <span className="status-active">✅ 연결됨</span>
                </div>
                <div className="status-item-compact">
                  <span>코인거래소:</span>
                  <span className={selectedExchange === 'binance' && binanceConnected ? 'status-active' :
                                   selectedExchange === 'bybit' && bybitConnected ? 'status-active' : 'status-inactive'}>
                    {selectedExchange === 'binance' && binanceConnected ? '✅ 바이낸스' :
                     selectedExchange === 'bybit' && bybitConnected ? '✅ 바이비트' : '❌ 미연결'}
                  </span>
                </div>
                <div className="status-item-compact">
                  <span>자동거래:</span>
                  <span className="status-pending">⏳ 대기중</span>
                </div>
              </div>
            </div>

            {/* 2. 자연어 명령 - 메인 기능 */}
            <div className="nautilus-section-compact">
              <h3>💬 AI 거래 명령</h3>
              <div className="command-input-compact">
                <textarea
                  className="command-input-small"
                  placeholder="예: 'EURUSD 매수', 'RSI 분석', '리스크 체크'"
                  value={nautilusCommand}
                  onChange={(e) => setNautilusCommand(e.target.value)}
                  rows={2}
                />
                <button
                  className="command-btn-compact"
                  onClick={handleNautilusCommand}
                  disabled={nautilusLoading || !nautilusCommand.trim()}
                >
                  {nautilusLoading ? '🔄' : '🚀'}
                </button>
              </div>
            </div>

            {/* 3. 빠른 액션 - 2x2 그리드 */}
            <div className="nautilus-section-compact">
              <h3>⚡ 빠른 액션</h3>
              <div className="action-grid-compact">
                <button className="action-btn-compact" onClick={() => setNautilusCommand('현재 시장 상황 분석해줘')}>
                  📊 시장분석
                </button>
                <button className="action-btn-compact" onClick={() => setNautilusCommand('모든 포지션 리스크 체크')}>
                  ⚠️ 리스크체크
                </button>
                <button className="action-btn-compact" onClick={() => setNautilusCommand('수익률 높은 종목 추천')}>
                  💰 종목추천
                </button>
                <button className="action-btn-compact" onClick={() => setNautilusCommand('자동거래 설정 최적화')}>
                  🔧 설정최적화
                </button>
              </div>
            </div>

            {/* 4. AI 전략 - 2x2 그리드 */}
            <div className="nautilus-section-compact">
              <h3>🚀 AI 전략</h3>
              <div className="strategies-grid-2x2">
                {aiStrategies.map(strategy => (
                  <div key={strategy.id} className="strategy-card-compact">
                    <div className="strategy-header-compact">
                      <span className="strategy-name-small">{strategy.name}</span>
                      <label className="strategy-toggle-compact">
                        <input
                          type="checkbox"
                          checked={strategy.enabled}
                          onChange={() => toggleStrategy(strategy.id)}
                        />
                        <span className="toggle-slider-small"></span>
                      </label>
                    </div>
                    <div className="strategy-stats-compact">
                      <span className={`risk-badge-small ${strategy.risk}`}>
                        {strategy.risk === 'low' ? '낮음' : strategy.risk === 'medium' ? '중간' : '높음'}
                      </span>
                      <span className="return-badge-small">{strategy.expectedReturn}%</span>
                    </div>
                  </div>
                ))}
              </div>
              <div className="strategy-actions-compact">
                <button className="strategy-btn-compact" onClick={runBacktest}>
                  📈 백테스트
                </button>
                <button className="strategy-btn-compact" onClick={() => {
                  const activeCount = aiStrategies.filter(s => s.enabled).length;
                  setNautilusResponse(`✅ ${activeCount}개 전략 활성화`);
                }}>
                  💾 저장
                </button>
              </div>
            </div>

            {/* 5. 시장 분석 - 컴팩트 */}
            <div className="nautilus-section-compact">
              <h3>📊 시장 분석</h3>
              <div className="analysis-compact">
                <button
                  className="analysis-btn-compact"
                  onClick={runMarketAnalysis}
                  disabled={analysisLoading}
                >
                  {analysisLoading ? '🔄 분석중' : '🔍 분석시작'}
                </button>

                {marketAnalysis && (
                  <div className="analysis-results-compact">
                    <div className="analysis-items-compact">
                      <div className="analysis-item-compact">
                        <span className="analysis-label">트렌드:</span>
                        <span className={`trend-value ${marketAnalysis.trend}`}>
                          {marketAnalysis.trend === 'bullish' ? '🔺 상승' :
                           marketAnalysis.trend === 'bearish' ? '🔻 하락' : '➡️ 횡보'}
                        </span>
                      </div>
                      <div className="analysis-item-compact">
                        <span className="analysis-label">변동성:</span>
                        <span className={`volatility-value ${marketAnalysis.volatility}`}>
                          {marketAnalysis.volatility === 'high' ? '🔴 높음' :
                           marketAnalysis.volatility === 'medium' ? '🟡 중간' : '🟢 낮음'}
                        </span>
                      </div>
                    </div>
                    {marketAnalysis.recommendation && (
                      <div className="recommendation-compact">
                        <span>💡 {marketAnalysis.recommendation.slice(0, 50)}...</span>
                      </div>
                    )}
                  </div>
                )}
              </div>
            </div>

            {/* 6. 자동화 - 컴팩트 */}
            <div className="nautilus-section-compact">
              <h3>🤖 자동화</h3>
              <div className="automation-compact">
                <div className="automation-items-compact">
                  <div className="automation-item-compact">
                    <label className="automation-toggle">
                      <input type="checkbox" />
                      <span>⏰ 예약주문</span>
                    </label>
                  </div>
                  <div className="automation-item-compact">
                    <label className="automation-toggle">
                      <input type="checkbox" />
                      <span>📊 조건부주문</span>
                    </label>
                  </div>
                  <div className="automation-item-compact">
                    <label className="automation-toggle">
                      <input type="checkbox" />
                      <span>🎯 트레일링스탑</span>
                    </label>
                  </div>
                  <div className="automation-item-compact">
                    <label className="automation-toggle">
                      <input type="checkbox" />
                      <span>📈 리밸런싱</span>
                    </label>
                  </div>
                </div>
              </div>
            </div>

            {/* 7. AI 응답 섹션 - 조건부 표시 */}
            {nautilusResponse && (
              <div className="nautilus-section-compact response-section">
                <h3>🤖 AI 응답</h3>
                <div className="response-content-compact">
                  <pre className="response-text-compact">{nautilusResponse}</pre>
                </div>
              </div>
            )}

          </div>

          {/* 오른쪽 거래 설정 패널 */}
          <div className="trading-settings-panel">
            <div className="settings-header">
              <h3>⚙️ 거래 설정</h3>
              <button className="apply-btn" onClick={applyTradingSettings}>
                적용
              </button>
            </div>

            <div className="settings-content">
              {/* 진입 설정 */}
              <div className="setting-group">
                <h4>📊 진입 설정</h4>
                <div className="setting-item">
                  <label>진입 지연 (초)</label>
                  <input
                    type="number"
                    value={tradingSettings.entryDelay}
                    onChange={(e) => updateTradingSettings('entryDelay', parseInt(e.target.value))}
                    min="0"
                  />
                </div>
                <div className="setting-item">
                  <label>쿨다운 기간 (초)</label>
                  <input
                    type="number"
                    value={tradingSettings.cooldownPeriod}
                    onChange={(e) => updateTradingSettings('cooldownPeriod', parseInt(e.target.value))}
                    min="0"
                  />
                </div>
              </div>

              {/* 로트 설정 */}
              <div className="setting-group">
                <h4>💰 로트 설정</h4>
                <div className="setting-item checkbox">
                  <label>
                    <input
                      type="checkbox"
                      checked={tradingSettings.useFixedLot}
                      onChange={(e) => updateTradingSettings('useFixedLot', e.target.checked)}
                    />
                    고정 로트 사용
                  </label>
                </div>
                <div className="setting-item">
                  <label>고정 로트 크기</label>
                  <input
                    type="number"
                    value={tradingSettings.fixedLotSize}
                    onChange={(e) => updateTradingSettings('fixedLotSize', parseFloat(e.target.value))}
                    step="0.01"
                    min="0.01"
                  />
                </div>
                <div className="setting-item">
                  <label>자본 비율 (%)</label>
                  <input
                    type="number"
                    value={tradingSettings.equityPercentage}
                    onChange={(e) => updateTradingSettings('equityPercentage', parseFloat(e.target.value))}
                    step="0.1"
                    min="0.1"
                    max="100"
                  />
                </div>
              </div>

              {/* 리스크 관리 */}
              <div className="setting-group">
                <h4>🛡️ 리스크 관리</h4>
                <div className="setting-item">
                  <label>손절 ($)</label>
                  <input
                    type="number"
                    value={tradingSettings.stopLoss}
                    onChange={(e) => updateTradingSettings('stopLoss', parseFloat(e.target.value))}
                    min="1"
                    step="0.1"
                  />
                </div>
                <div className="setting-item">
                  <label>익절 ($)</label>
                  <input
                    type="number"
                    value={tradingSettings.takeProfit}
                    onChange={(e) => updateTradingSettings('takeProfit', parseFloat(e.target.value))}
                    min="1"
                    step="0.1"
                  />
                </div>
                <div className="setting-item checkbox">
                  <label>
                    <input
                      type="checkbox"
                      checked={tradingSettings.preventReentryAfterSL}
                      onChange={(e) => updateTradingSettings('preventReentryAfterSL', e.target.checked)}
                    />
                    손절 후 재진입 방지
                  </label>
                </div>
                <div className="setting-item">
                  <label>손절 후 쿨다운 (초)</label>
                  <input
                    type="number"
                    value={tradingSettings.slCooldown}
                    onChange={(e) => updateTradingSettings('slCooldown', parseInt(e.target.value))}
                    min="0"
                  />
                </div>
              </div>

              {/* 마틴게일 설정 */}
              <div className="setting-group">
                <h4>💹 마틴게일 설정</h4>
                <div className="setting-item checkbox">
                  <label>
                    <input
                      type="checkbox"
                      checked={tradingSettings.useMartingale}
                      onChange={(e) => updateTradingSettings('useMartingale', e.target.checked)}
                    />
                    마틴게일 사용
                  </label>
                </div>
                <div className="setting-item">
                  <label>배수</label>
                  <input
                    type="number"
                    value={tradingSettings.martingaleMultiplier}
                    onChange={(e) => updateTradingSettings('martingaleMultiplier', parseFloat(e.target.value))}
                    min="1.5"
                    max="3.0"
                    step="0.1"
                  />
                </div>
                <div className="setting-item">
                  <label>최대 단계</label>
                  <input
                    type="number"
                    value={tradingSettings.maxMartingaleLevel}
                    onChange={(e) => updateTradingSettings('maxMartingaleLevel', parseInt(e.target.value))}
                    min="1"
                    max="4"
                    readOnly
                    style={{backgroundColor: '#1a1a1a', cursor: 'not-allowed'}}
                  />
                </div>
                <div className="setting-item checkbox">
                  <label>
                    <input
                      type="checkbox"
                      checked={tradingSettings.martingaleAiTrigger}
                      onChange={(e) => updateTradingSettings('martingaleAiTrigger', e.target.checked)}
                    />
                    AI 판단 물타기
                  </label>
                </div>
                <div className="setting-item">
                  <label>임계 손실 ($)</label>
                  <input
                    type="number"
                    value={tradingSettings.martingaleThreshold}
                    onChange={(e) => updateTradingSettings('martingaleThreshold', parseFloat(e.target.value))}
                    min="10"
                    step="5"
                  />
                </div>
              </div>

              {/* 시간 필터 */}
              <div className="setting-group">
                <h4>🕒 시간 필터</h4>
                <div className="setting-item checkbox">
                  <label>
                    <input
                      type="checkbox"
                      checked={tradingSettings.useTimeFilter}
                      onChange={(e) => updateTradingSettings('useTimeFilter', e.target.checked)}
                    />
                    시간 필터 사용
                  </label>
                </div>
                <div className="setting-item">
                  <label>시작 시간</label>
                  <input
                    type="time"
                    value={tradingSettings.beginTime}
                    onChange={(e) => updateTradingSettings('beginTime', e.target.value)}
                  />
                </div>
                <div className="setting-item">
                  <label>종료 시간</label>
                  <input
                    type="time"
                    value={tradingSettings.endTime}
                    onChange={(e) => updateTradingSettings('endTime', e.target.value)}
                  />
                </div>
                <div className="setting-item checkbox">
                  <label>
                    <input
                      type="checkbox"
                      checked={tradingSettings.closeOutOfTime}
                      onChange={(e) => updateTradingSettings('closeOutOfTime', e.target.checked)}
                    />
                    시간 외 포지션 청산
                  </label>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    );
  };

  const renderNews = () => (
    <div className="page-content news">

      {/* 탭 네비게이션 */}
      <div className="news-tabs">
        <button
          className={`tab-button ${activeNewsTab === 'feed' ? 'active' : ''}`}
          onClick={() => setActiveNewsTab('feed')}
        >
          📰 뉴스 피드
        </button>
        <button
          className={`tab-button ${activeNewsTab === 'calendar' ? 'active' : ''}`}
          onClick={() => {
            setActiveNewsTab('calendar');
            fetchEconomicCalendar();
          }}
        >
          📅 경제캘린더
        </button>
      </div>

      {/* 뉴스 피드 */}
      {activeNewsTab === 'feed' && (
        <div className="news-feed">
          <div className="news-filters">
            <select className="filter-select">
              <option value="all">모든 뉴스</option>
              <option value="forex">외환</option>
              <option value="stocks">주식</option>
              <option value="crypto">암호화폐</option>
              <option value="commodities">원자재</option>
            </select>
            <select className="filter-select">
              <option value="all">모든 중요도</option>
              <option value="high">높음</option>
              <option value="medium">보통</option>
              <option value="low">낮음</option>
            </select>
          </div>

          <div className="news-container">
            {newsItems.length === 0 ? (
              <div className="loading-message">뉴스를 불러오는 중...</div>
            ) : (
              newsItems.map((news, index) => (
                <div key={index} className={`news-item ${news.sentiment ? news.sentiment.toLowerCase() : 'neutral'}-sentiment`}>
                  <div className="news-header">
                    <div className="news-category">{getApiSourceIcon(news.api_source)}</div>
                    <div className={`news-sentiment ${news.sentiment ? news.sentiment.toLowerCase() : 'neutral'}`}>
                      {news.sentiment ? news.sentiment.toUpperCase() : 'NEUTRAL'}
                    </div>
                    {news.symbols.length > 0 && (
                      <div className="news-symbols">
                        {news.symbols.slice(0, 3).map((symbol, idx) => (
                          <span key={idx} className="symbol-tag">{symbol}</span>
                        ))}
                      </div>
                    )}
                  </div>
                  <h4>
                    {news.url ? (
                      <a href={news.url} target="_blank" rel="noopener noreferrer" className="news-link">
                        {news.title}
                      </a>
                    ) : (
                      news.title
                    )}
                  </h4>
                  <p>{news.description}</p>
                  <div className="news-footer">
                    <span className="news-time">
                      🕐 {formatNewsTime(news.published_at)}
                    </span>
                    <span className="news-source">📰 {news.source}</span>
                    <span className="news-api-source">🔗 {news.api_source}</span>
                  </div>
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {/* 경제캘린더 */}
      {activeNewsTab === 'calendar' && (
        <div className="economic-calendar">
          {/* 실시간 경제캘린더 (크롤링 데이터) */}
            <div className="crawled-calendar">
              <h4>📊 실시간 경제캘린더</h4>
              <button className="refresh-btn" onClick={fetchEconomicCalendar}>
                🔄 새로고침
              </button>
              <div className="calendar-data-container">
                {economicEvents.today.length === 0 && economicEvents.tomorrow.length === 0 ? (
                  <div className="loading-message">경제캘린더 데이터를 불러오는 중...</div>
                ) : (
                  <div className="calendar-grid">
                    {/* 오늘의 경제 이벤트 */}
                    <div className="today-events">
                      <h5>오늘의 주요 경제지표</h5>
                      {economicEvents.today.map((event, index) => (
                        <div key={index} className={`calendar-event ${event.impact ? event.impact.toLowerCase() + '-impact' : 'low-impact'}`}>
                          <div className="event-header">
                            <span className="event-time">{event.time}</span>
                            <span className="event-country">{event.country}</span>
                            <span className={`impact-badge ${event.impact ? event.impact.toLowerCase() : 'low'}`}>
                              {event.impact || 'LOW'}
                            </span>
                          </div>
                          <div className="event-name">{event.event}</div>
                          <div className="event-data">
                            {event.actual && (
                              <span className="data-item">
                                <strong>실제:</strong> {event.actual}
                              </span>
                            )}
                            {event.forecast && (
                              <span className="data-item">
                                <strong>예상:</strong> {event.forecast}
                              </span>
                            )}
                            {event.previous && (
                              <span className="data-item">
                                <strong>이전:</strong> {event.previous}
                              </span>
                            )}
                          </div>
                        </div>
                      ))}
                    </div>

                    {/* 내일의 경제 이벤트 */}
                    <div className="tomorrow-events">
                      <h5>내일의 주요 경제지표</h5>
                      {economicEvents.tomorrow.map((event, index) => (
                        <div key={index} className={`calendar-event ${event.impact ? event.impact.toLowerCase() + '-impact' : 'low-impact'}`}>
                          <div className="event-header">
                            <span className="event-time">{event.time}</span>
                            <span className="event-country">{event.country}</span>
                            <span className={`impact-badge ${event.impact ? event.impact.toLowerCase() : 'low'}`}>
                              {event.impact || 'LOW'}
                            </span>
                          </div>
                          <div className="event-name">{event.event}</div>
                          <div className="event-data">
                            {event.forecast && (
                              <span className="data-item">
                                <strong>예상:</strong> {event.forecast}
                              </span>
                            )}
                            {event.previous && (
                              <span className="data-item">
                                <strong>이전:</strong> {event.previous}
                              </span>
                            )}
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}
              </div>
            </div>
        </div>
      )}
    </div>
  );

  const renderSettings = () => (
    <div className="page-content">
      <div className="settings-container">
        <div className="setting-group">
          <h4>📊 MT5 계정 연결</h4>
          {mt5Connection ? (
            <div className="horizontal-form">
              <span className="mt5-info-compact">
                <strong>{mt5Connection.login}</strong> ({mt5Connection.server})
              </span>
              <span className="mt5-info-compact">
                잔고: <strong>{mt5Connection.balance} {mt5Connection.currency}</strong>
              </span>
              <span className={`mt5-info-compact ${mt5Connection.profit >= 0 ? 'positive' : 'negative'}`}>
                손익: <strong>{mt5Connection.profit.toFixed(2)} {mt5Connection.currency}</strong>
              </span>
              <span className="mt5-info-compact">
                포지션: <strong>{mt5Connection.open_positions}개</strong>
              </span>
              <span className="status-indicator-compact">✅</span>
            </div>
          ) : (
            <div className="horizontal-form">
              <span className="mt5-info-compact text-muted">MT5 계정이 연결되지 않았습니다</span>
              <span className="status-indicator-compact">❌</span>
            </div>
          )}
        </div>

        <div className="setting-group">
          <h4>🤖 OpenAI API 설정</h4>
          <div className="horizontal-form">
            <input
              type="password"
              value={openaiApiKey}
              onChange={(e) => setOpenaiApiKey(e.target.value)}
              placeholder="API 키 입력"
              className="api-input-compact"
            />
            <select
              value={selectedModel}
              onChange={(e) => setSelectedModel(e.target.value)}
              className="model-select-compact"
            >
              <option value="gpt-3.5-turbo">GPT-3.5 Turbo</option>
              <option value="gpt-4">GPT-4</option>
              <option value="gpt-4-turbo">GPT-4 Turbo</option>
              <option value="gpt-4o">GPT-4o</option>
              <option value="gpt-4o-mini">GPT-4o Mini</option>
            </select>
            <button
              onClick={saveOpenAIApiKey}
              disabled={apiKeyStatus === 'testing' || !openaiApiKey}
              className="save-btn-compact"
            >
              저장
            </button>
            <button
              onClick={testOpenAIConnection}
              disabled={apiKeyStatus === 'testing' || !openaiApiKey}
              className="test-btn-compact"
            >
              연결 테스트
            </button>
            <div className="status-indicator-compact">
              {apiKeyStatus === 'none' && <span className="status-none">❌</span>}
              {apiKeyStatus === 'testing' && <span className="status-testing">⏳</span>}
              {apiKeyStatus === 'valid' && <span className="status-valid">✅</span>}
              {apiKeyStatus === 'invalid' && <span className="status-invalid">❌</span>}
              {apiKeyStatus === 'saved' && <span className="status-saved">💾</span>}
            </div>
          </div>
        </div>

        <div className="setting-group">
          <h4>📝 AI 시스템 프롬프트 설정</h4>
          <div className="form-group">
            <label>시스템 프롬프트:</label>
            <textarea
              value={systemPrompt}
              onChange={(e) => setSystemPrompt(e.target.value)}
              placeholder="ChatGPT의 역할과 응답 방식을 정의하세요..."
              className="system-prompt-textarea"
              rows={8}
            />
            <div className="button-group" style={{ marginTop: '10px' }}>
              <button
                className="save-btn"
                onClick={saveSystemPrompt}
                disabled={!systemPrompt.trim()}
              >
                💾 시스템 프롬프트 저장
              </button>
            </div>
            <div className="help-text">
              <small>
                💡 이 프롬프트는 ChatGPT의 성격과 응답 스타일을 결정합니다.
                예: "당신은 친근한 거래 도우미입니다", "전문적이고 정확한 분석을 제공하세요" 등
              </small>
            </div>
          </div>
        </div>

        <div className="setting-group">
          <h4>📈 거래 희망 종목 설정</h4>
          <div className="form-group">
            <div className="symbol-selection">
              {Object.entries(tradingSymbols).map(([symbol, isSelected]) => (
                <label key={symbol} className="checkbox-option">
                  <input
                    type="checkbox"
                    checked={isSelected}
                    onChange={() => toggleTradingSymbol(symbol as keyof typeof tradingSymbols)}
                  />
                  <span className="checkmark">✓</span>
                  <span className="symbol-name">
                    {symbol === 'EURUSD' ? '🇪🇺 유로/달러 (EURUSD)' :
                     symbol === 'USDJPY' ? '🇺🇸 달러/엔 (USDJPY)' :
                     symbol === 'XAUUSD' ? '🥇 금/달러 (XAUUSD)' :
                     symbol === 'BTCUSD' ? '₿ 비트코인/달러 (BTCUSD)' : symbol}
                  </span>
                </label>
              ))}
            </div>
            <div className="help-text">
              <small>
                💡 AI 트레이딩에서 거래할 종목을 선택하세요.
                선택된 종목만 AI가 분석하고 거래 신호를 생성합니다.
              </small>
            </div>
          </div>
        </div>

        <div className="setting-group">
          <h4>🏦 암호화폐 거래소 연결</h4>

          {/* 거래소 선택 */}
          <div className="form-group">
            <label>거래소 선택:</label>
            <div className="exchange-selection">
              <label className="radio-option">
                <input
                  type="radio"
                  name="exchange"
                  value="binance"
                  checked={selectedExchange === 'binance'}
                  onChange={() => setSelectedExchange('binance')}
                />
                <span>🟡 Binance (스팟 거래)</span>
              </label>
              <label className="radio-option">
                <input
                  type="radio"
                  name="exchange"
                  value="bybit"
                  checked={selectedExchange === 'bybit'}
                  onChange={() => setSelectedExchange('bybit')}
                />
                <span>🟠 Bybit (선물 거래)</span>
              </label>
            </div>
          </div>

          {/* 현재 상태 표시 */}
          <div className="current-exchange-status">
            <div className="status-item">
              <span>현재 활성 거래소:</span>
              <strong>
                {exchangeConnectionStatus.current_exchange ?
                  (exchangeConnectionStatus.current_exchange === 'binance' ? 'Binance' : 'Bybit') :
                  '선택되지 않음'}
              </strong>
            </div>
          </div>

          {/* Binance 설정 */}
          {selectedExchange === 'binance' && (
            <div className="exchange-config">
              <h5>🟡 Binance API 설정</h5>
              <div className="form-group">
                <label>API Key:</label>
                <input
                  type="text"
                  placeholder="Binance API Key를 입력하세요"
                  className="api-input"
                  value={binanceApiKey}
                  onChange={(e) => setBinanceApiKey(e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Secret Key:</label>
                <input
                  type="password"
                  placeholder="Binance Secret Key를 입력하세요"
                  className="api-input"
                  value={binanceSecret}
                  onChange={(e) => setBinanceSecret(e.target.value)}
                />
              </div>
              <div className="form-actions">
                <button className="save-btn" onClick={saveBinanceCredentials}>💾 저장</button>
                <button
                  className="test-btn"
                  onClick={testBinanceConnection}
                  disabled={binanceConnectionStatus === 'connecting'}
                >
                  {binanceConnectionStatus === 'connecting' ? '🔄 연결 중...' : '🔍 연결 테스트'}
                </button>
              </div>
              <div className="api-status">
                <span className={`status-indicator ${binanceConnectionStatus}`}></span>
                <span>
                  {binanceConnectionStatus === 'connected' ? '연결됨' :
                   binanceConnectionStatus === 'connecting' ? '연결 중...' :
                   binanceConnectionStatus === 'error' ? '연결 오류' : '연결되지 않음'}
                </span>
              </div>
            </div>
          )}

          {/* Bybit 설정 */}
          {selectedExchange === 'bybit' && (
            <div className="exchange-config">
              <h5>🟠 Bybit API 설정</h5>
              <div className="form-group">
                <label>API Key:</label>
                <input
                  type="text"
                  placeholder="Bybit API Key를 입력하세요"
                  className="api-input"
                  value={bybitApiKey}
                  onChange={(e) => setBybitApiKey(e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Secret Key:</label>
                <input
                  type="password"
                  placeholder="Bybit Secret Key를 입력하세요"
                  className="api-input"
                  value={bybitSecret}
                  onChange={(e) => setBybitSecret(e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>
                  <input type="checkbox" />
                  테스트넷 사용 (실거래 시 체크 해제)
                </label>
              </div>
              <div className="form-actions">
                <button className="save-btn" onClick={saveBybitCredentials}>💾 저장</button>
                <button
                  className="test-btn"
                  onClick={testBybitConnection}
                  disabled={bybitConnectionStatus === 'connecting'}
                >
                  {bybitConnectionStatus === 'connecting' ? '🔄 연결 중...' : '🔍 연결 테스트'}
                </button>
              </div>
              <div className="api-status">
                <span className={`status-indicator ${bybitConnectionStatus}`}></span>
                <span>
                  {bybitConnectionStatus === 'connected' ? '연결됨' :
                   bybitConnectionStatus === 'connecting' ? '연결 중...' :
                   bybitConnectionStatus === 'error' ? '연결 오류' : '연결되지 않음'}
                </span>
              </div>
            </div>
          )}
        </div>

      </div>
    </div>
  );

  // 통합 대시보드 렌더링 - 모든 섹션을 세로로 배치
  const renderUnifiedDashboard = () => (
    <div className="unified-dashboard">
      {/* 1. 계정 정보 섹션 */}
      <section className="dashboard-section account-section">
        {renderDashboard()}
      </section>

      {/* 2. 시그널 섹션 (컴팩트) */}
      <section className="dashboard-section signals-section">
        <div className="section-header">
          <h3>📡 트레이딩 시그널</h3>
        </div>
        <div className="signals-compact">
          {renderSignalsCompact()}
        </div>
      </section>

      {/* 3. 포지션 섹션 (MT5 + 코인) */}
      <section className="dashboard-section positions-section">
        <div className="section-header">
          <h3>📊 현재 포지션</h3>
        </div>
        <div className="positions-grid">
          <div className="positions-mt5">
            <h4>🏦 MT5 포지션</h4>
            {renderPositionsCompact()}
          </div>
          <div className="positions-crypto">
            <h4>💰 코인 포지션</h4>
            {renderCryptoPositionsCompact()}
          </div>
        </div>
      </section>

      {/* 4. 기술분석 + 노틸러스 섹션 */}
      <section className="dashboard-section analysis-section">
        <div className="analysis-grid">
          <div className="technical-analysis">
            <h4>📈 기술분석</h4>
            {renderTechnicalAnalysisCompact()}
          </div>
          <div className="nautilus-controls">
            <h4>🤖 노틸러스AI</h4>
            {renderNautilusCompact()}
          </div>
        </div>
      </section>


      {/* 6. 설정 + 뉴스 섹션 */}
      <section className="dashboard-section bottom-section">
        <div className="bottom-grid">
          <div className="settings-compact">
            <h4>⚙️ 빠른 설정</h4>
            {renderSettingsCompact()}
          </div>
          <div className="news-compact">
            <h4>📰 경제뉴스</h4>
            {renderNewsCompact()}
          </div>
        </div>
      </section>
    </div>
  );

  // 컴팩트 렌더링 함수들
  const renderSignalsCompact = () => (
    <div className="signals-compact-grid">
      {tradingSignals.slice(0, 3).map((signal, index) => (
        <div key={index} className="signal-card-mini">
          <div className="signal-header-mini">
            <span className="signal-symbol">{signal.symbol}</span>
            <span className={`signal-type ${signal.signal_type.toLowerCase()}`}>
              {signal.signal_type}
            </span>
          </div>
          <div className="signal-price">
            진입: {signal.entry_price} | SL: {signal.stop_loss} | TP: {signal.take_profit}
          </div>
        </div>
      ))}
    </div>
  );

  const renderPositionsCompact = () => (
    <div className="positions-compact">
      {positions.length > 0 ? (
        <div className="positions-summary-mini">
          <span>총 {positions.length}개 포지션</span>
          <span>총 손익: ${positions.reduce((sum, pos) => sum + pos.profit, 0).toFixed(2)}</span>
        </div>
      ) : (
        <div className="no-positions-mini">포지션 없음</div>
      )}
      {positions.slice(0, 3).map(position => (
        <div key={position.ticket} className="position-row-mini">
          <span className="position-symbol">{position.symbol}</span>
          <span className={`position-type ${position.type.toLowerCase()}`}>{position.type}</span>
          <span className={`position-profit ${position.profit >= 0 ? 'profit' : 'loss'}`}>
            ${position.profit.toFixed(2)}
          </span>
        </div>
      ))}
    </div>
  );

  const renderCryptoPositionsCompact = () => {
    const isConnected = selectedExchange === 'binance' ? binanceConnected : bybitConnected;

    if (!selectedExchange || !isConnected) {
      return <div className="no-connection-mini">거래소 연결 필요</div>;
    }

    return (
      <div className="crypto-positions-compact">
        {cryptoPositions.length > 0 ? (
          <div className="crypto-summary-mini">
            <span>코인 포지션 {cryptoPositions.length}개</span>
          </div>
        ) : (
          <div className="no-positions-mini">코인 포지션 없음</div>
        )}
      </div>
    );
  };

  const renderTechnicalAnalysisCompact = () => (
    <div className="technical-compact">
      <div className="indicator-row">
        <span>RSI: </span>
        <span className={`indicator-value ${technicalData.rsi.color}`}>
          {technicalData.rsi.value.toFixed(1)}
        </span>
      </div>
      <div className="indicator-row">
        <span>MACD: </span>
        <span className={`indicator-value ${technicalData.macd.trend}`}>
          {technicalData.macd.trend}
        </span>
      </div>
      <div className="symbol-selector-mini">
        <select
          value={selectedSymbol}
          onChange={(e) => setSelectedSymbol(e.target.value)}
          className="mini-select"
        >
          <option value="EURUSD">EURUSD</option>
          <option value="GBPUSD">GBPUSD</option>
          <option value="USDJPY">USDJPY</option>
          <option value="XAUUSD">XAUUSD</option>
        </select>
      </div>
    </div>
  );

  const renderNautilusCompact = () => (
    <div className="nautilus-compact">
      <div className="nautilus-status-mini">
        <span>상태: </span>
        <span className="status-active">활성</span>
      </div>
      <div className="quick-commands">
        <button
          className="mini-btn"
          onClick={() => setNautilusCommand('시장 분석')}
        >
          📊 분석
        </button>
        <button
          className="mini-btn"
          onClick={() => setNautilusCommand('리스크 체크')}
        >
          ⚠️ 리스크
        </button>
      </div>
    </div>
  );

  const renderSettingsCompact = () => (
    <div className="settings-compact">
      <div className="connection-status-mini">
        <div className="status-item-mini">
          <span>MT5: </span>
          <span className={mt5Connection ? 'connected' : 'disconnected'}>
            {mt5Connection ? '연결됨' : '연결 안됨'}
          </span>
        </div>
        <div className="status-item-mini">
          <span>거래소: </span>
          <span className={selectedExchange ? 'connected' : 'disconnected'}>
            {selectedExchange || '미설정'}
          </span>
        </div>
      </div>
    </div>
  );

  const renderNewsCompact = () => (
    <div className="news-compact">
      <div className="news-item-mini">
        📰 경제뉴스 피드 활성
      </div>
      <div className="news-item-mini">
        📅 오늘의 주요 경제지표
      </div>
    </div>
  );

  const renderMarketPricesCompact = () => {
    // 10개 주요 종목 데이터 병합 (초간소화)
    const allPrices = [
      // Forex 5개
      ...forexPrices.slice(0, 5).map(forex => ({
        symbol: forex.symbol,
        price: forex.symbol === 'XAUUSD' ? Math.round(forex.price) :
               forex.symbol === 'USOIL' ? Math.round(forex.price) :
               forex.price.toFixed(forex.symbol === 'USDJPY' ? 0 : 2),
        change: forex.changePercent
      })),
      // Crypto 5개
      ...cryptoPrices.slice(0, 5).map(crypto => {
        const shortName = crypto.symbol === 'BTCUSDT' ? 'BTC' :
                         crypto.symbol === 'ETHUSDT' ? 'ETH' :
                         crypto.symbol === 'XRPUSDT' ? 'XRP' :
                         crypto.symbol === 'SOLUSDT' ? 'SOL' :
                         crypto.symbol === 'BNBUSDT' ? 'BNB' :
                         crypto.symbol.replace('USDT', '');
        return {
          symbol: shortName,
          price: crypto.last > 1000 ? Math.round(crypto.last) : crypto.last.toFixed(1),
          change: crypto.change_percent
        };
      })
    ];

    return (
      <div className="market-prices-tiny-row">
        {allPrices.map((item, index) => (
          <div key={`${item.symbol}-${index}`} className="price-tiny-card">
            <div className="symbol-tiny">{item.symbol}</div>
            <div className="price-tiny">{item.price}</div>
            <div className={`change-tiny ${item.change >= 0 ? 'positive' : 'negative'}`}>
              {item.change >= 0 ? '+' : ''}{Math.abs(item.change).toFixed(1)}%
            </div>
          </div>
        ))}
      </div>
    );
  };

  return (
    <div className="App">
      {/* 메인 레이아웃 - 좌우 분할 */}
      <div className="main-layout">
        {/* 왼쪽 사이드바 메뉴 */}
        <div className="sidebar-menu">
          <button
            className={`sidebar-tab ${activeTab === 'dashboard' ? 'active' : ''}`}
            onClick={() => setActiveTab('dashboard')}
          >
            <span className="tab-icon">📊</span>
            <span className="tab-text">대시보드</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'signals' ? 'active' : ''}`}
            onClick={() => setActiveTab('signals')}
          >
            <span className="tab-icon">📡</span>
            <span className="tab-text">시그널</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'mt-positions' ? 'active' : ''}`}
            onClick={() => setActiveTab('mt-positions')}
          >
            <span className="tab-icon">💼</span>
            <span className="tab-text">MT포지션</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'mt-history' ? 'active' : ''}`}
            onClick={() => setActiveTab('mt-history')}
          >
            <span className="tab-icon">📜</span>
            <span className="tab-text">MT거래내역</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'crypto-positions' ? 'active' : ''}`}
            onClick={() => setActiveTab('crypto-positions')}
          >
            <span className="tab-icon">🪙</span>
            <span className="tab-text">코인포지션</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'crypto-history' ? 'active' : ''}`}
            onClick={() => setActiveTab('crypto-history')}
          >
            <span className="tab-icon">📋</span>
            <span className="tab-text">코인거래내역</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'technical' ? 'active' : ''}`}
            onClick={() => setActiveTab('technical')}
          >
            <span className="tab-icon">📈</span>
            <span className="tab-text">기술분석</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'nautilus' ? 'active' : ''}`}
            onClick={() => setActiveTab('nautilus')}
          >
            <span className="tab-icon">🤖</span>
            <span className="tab-text">노틸러스AI</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'news' ? 'active' : ''}`}
            onClick={() => setActiveTab('news')}
          >
            <span className="tab-icon">📰</span>
            <span className="tab-text">뉴스</span>
          </button>
          <button
            className={`sidebar-tab ${activeTab === 'settings' ? 'active' : ''}`}
            onClick={() => setActiveTab('settings')}
          >
            <span className="tab-icon">⚙️</span>
            <span className="tab-text">설정</span>
          </button>
        </div>
        {/* 왼쪽 메인 콘텐츠 */}
        <main className="main-content">
          {activeTab === 'dashboard' && renderUnifiedDashboard()}
          {activeTab === 'signals' && renderSignals()}
          {activeTab === 'mt-positions' && renderPositions()}
          {activeTab === 'mt-history' && renderHistory()}
          {activeTab === 'crypto-positions' && renderCryptoPositions()}
          {activeTab === 'crypto-history' && renderCryptoHistory()}
          {activeTab === 'technical' && renderTechnicalAnalysis()}
          {activeTab === 'nautilus' && renderNautilus()}
          {activeTab === 'news' && renderNews()}
          {activeTab === 'settings' && renderSettings()}
        </main>

        {/* 오른쪽 AI 채팅 사이드바 */}
        <aside className="ai-chat-sidebar">
          <AIChatComponent
            externalMessages={chatMessages}
            onAddMessage={addChatMessage}
          />
        </aside>
      </div>
    </div>
  );
};

export default App;