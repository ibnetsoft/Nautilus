// 암호화폐 가격 API 서비스
export interface CryptoPriceData {
  symbol: string;
  last: number;
  bid: number;
  ask: number;
  change: number;
  change_percent: number;
  volume: number;
  market_type: string;
}

export interface ExchangeConfig {
  exchange: 'binance' | 'bybit';
  apiKey?: string;
  apiSecret?: string;
}

class CryptoPriceService {
  private config: ExchangeConfig = { exchange: 'binance' };

  // 설정 업데이트
  updateConfig(config: ExchangeConfig) {
    this.config = config;
  }

  // 바이낸스 API에서 가격 가져오기 (무료, API 키 불필요)
  private async fetchBinancePrices(symbols: string[]): Promise<CryptoPriceData[]> {
    try {
      // 24시간 가격 변화 데이터
      const tickerResponse = await fetch('https://api.binance.com/api/v3/ticker/24hr');
      const tickerData = await tickerResponse.json();

      // 현재 가격 데이터
      const priceResponse = await fetch('https://api.binance.com/api/v3/ticker/price');
      const priceData = await priceResponse.json();

      // 주문서 데이터 (bid/ask)
      const bookTickerResponse = await fetch('https://api.binance.com/api/v3/ticker/bookTicker');
      const bookTickerData = await bookTickerResponse.json();

      const results: CryptoPriceData[] = [];

      for (const symbol of symbols) {
        const ticker = tickerData.find((t: any) => t.symbol === symbol);
        const price = priceData.find((p: any) => p.symbol === symbol);
        const bookTicker = bookTickerData.find((bt: any) => bt.symbol === symbol);

        if (ticker && price && bookTicker) {
          results.push({
            symbol,
            last: parseFloat(price.price),
            bid: parseFloat(bookTicker.bidPrice),
            ask: parseFloat(bookTicker.askPrice),
            change: parseFloat(ticker.priceChange),
            change_percent: parseFloat(ticker.priceChangePercent),
            volume: parseFloat(ticker.volume),
            market_type: 'crypto'
          });
        }
      }

      return results;
    } catch (error) {
      console.error('바이낸스 API 오류:', error);
      throw error;
    }
  }

  // Bybit API에서 가격 가져오기
  private async fetchBybitPrices(symbols: string[]): Promise<CryptoPriceData[]> {
    try {
      const results: CryptoPriceData[] = [];

      for (const symbol of symbols) {
        // Bybit v5 API 사용
        const response = await fetch(`https://api.bybit.com/v5/market/tickers?category=spot&symbol=${symbol}`);
        const data = await response.json();

        if (data.retCode === 0 && data.result?.list?.length > 0) {
          const ticker = data.result.list[0];
          results.push({
            symbol,
            last: parseFloat(ticker.lastPrice),
            bid: parseFloat(ticker.bid1Price),
            ask: parseFloat(ticker.ask1Price),
            change: parseFloat(ticker.price24hPcnt) * parseFloat(ticker.lastPrice) / 100,
            change_percent: parseFloat(ticker.price24hPcnt),
            volume: parseFloat(ticker.volume24h),
            market_type: 'crypto'
          });
        }
      }

      return results;
    } catch (error) {
      console.error('Bybit API 오류:', error);
      throw error;
    }
  }

  // 메인 가격 가져오기 함수
  async fetchCryptoPrices(symbols: string[] = ['BTCUSDT', 'ETHUSDT', 'XRPUSDT', 'SOLUSDT', 'BNBUSDT']): Promise<CryptoPriceData[]> {
    try {
      // Bybit API 키가 설정되어 있으면 Bybit 사용, 아니면 바이낸스 사용
      if (this.config.exchange === 'bybit' && this.config.apiKey) {
        console.log('🔄 Bybit API에서 암호화폐 가격 가져오는 중...');
        return await this.fetchBybitPrices(symbols);
      } else {
        console.log('🔄 바이낸스 API에서 암호화폐 가격 가져오는 중...');
        return await this.fetchBinancePrices(symbols);
      }
    } catch (error) {
      console.error('암호화폐 가격 가져오기 실패, 더미 데이터 사용:', error);

      // 실패시 더미 데이터 반환
      return [
        { symbol: 'BTCUSDT', last: 96850.50, bid: 96845.20, ask: 96855.80, change: 1250.30, change_percent: 1.31, volume: 25847563210, market_type: 'crypto' },
        { symbol: 'ETHUSDT', last: 3685.25, bid: 3684.10, ask: 3686.40, change: 85.15, change_percent: 2.36, volume: 15236547890, market_type: 'crypto' },
        { symbol: 'XRPUSDT', last: 2.42, bid: 2.419, ask: 2.421, change: 0.15, change_percent: 6.61, volume: 8569874521, market_type: 'crypto' },
        { symbol: 'SOLUSDT', last: 238.65, bid: 238.45, ask: 238.85, change: -5.20, change_percent: -2.13, volume: 3587412365, market_type: 'crypto' },
        { symbol: 'BNBUSDT', last: 714.30, bid: 714.10, ask: 714.50, change: 12.40, change_percent: 1.77, volume: 1874523698, market_type: 'crypto' }
      ];
    }
  }

  // 단일 심볼 가격 가져오기
  async fetchSinglePrice(symbol: string): Promise<CryptoPriceData | null> {
    try {
      const prices = await this.fetchCryptoPrices([symbol]);
      return prices.length > 0 ? prices[0] : null;
    } catch (error) {
      console.error(`${symbol} 가격 가져오기 실패:`, error);
      return null;
    }
  }
}

// 글로벌 인스턴스
export const cryptoPriceService = new CryptoPriceService();

// React Hook 스타일로 사용할 수 있는 함수
export const useCryptoPrices = () => {
  return {
    fetchPrices: cryptoPriceService.fetchCryptoPrices.bind(cryptoPriceService),
    fetchSinglePrice: cryptoPriceService.fetchSinglePrice.bind(cryptoPriceService),
    updateConfig: cryptoPriceService.updateConfig.bind(cryptoPriceService)
  };
};