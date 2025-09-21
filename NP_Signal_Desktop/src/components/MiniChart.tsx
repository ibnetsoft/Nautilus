import React, { useState, useEffect } from 'react';
import { LineChart, Line, XAxis, YAxis, ResponsiveContainer, Tooltip } from 'recharts';

interface ChartDataPoint {
  timestamp: string;
  datetime: string;
  open: number;
  high: number;
  low: number;
  close: number;
  volume: number;
}

interface ChartData {
  symbol: string;
  timeframe: string;
  source: string;
  data: ChartDataPoint[];
  current_price: number;
  price_change: number;
  price_change_percent: number;
}

interface MiniChartProps {
  symbol: string;
  width?: number;
  height?: number;
  timeframe?: string;
}

const MiniChart: React.FC<MiniChartProps> = ({
  symbol,
  width = 300,
  height = 120,
  timeframe = 'H1'
}) => {
  const [chartData, setChartData] = useState<ChartData | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const fetchChartData = async () => {
      setLoading(true);
      setError(null);

      try {
        // 차트 데이터 서비스 API 호출
        const response = await fetch(`http://localhost:5500/api/chart-data/${symbol}?timeframe=${timeframe}&limit=20`, {
          method: 'GET',
          headers: {
            'Content-Type': 'application/json',
          }
        });

        if (!response.ok) {
          throw new Error(`HTTP ${response.status}: ${response.statusText}`);
        }

        const result = await response.json();

        if (result.status === 'success' && result.data) {
          setChartData(result.data);
        } else {
          throw new Error(result.message || 'Failed to fetch chart data');
        }
      } catch (err) {
        console.error(`Chart data fetch error for ${symbol}:`, err);
        setError(err instanceof Error ? err.message : 'Unknown error');
      } finally {
        setLoading(false);
      }
    };

    fetchChartData();

    // 30초마다 데이터 업데이트
    const interval = setInterval(fetchChartData, 30000);

    return () => clearInterval(interval);
  }, [symbol, timeframe]);

  // 데이터 포맷팅 - Recharts용
  const formatDataForChart = (data: ChartDataPoint[]) => {
    return data.map((point, index) => ({
      index,
      close: point.close,
      time: new Date(point.timestamp).toLocaleTimeString('ko-KR', {
        hour: '2-digit',
        minute: '2-digit'
      }),
      fullDate: point.datetime
    }));
  };

  // 툴팁 컴포넌트
  const CustomTooltip = ({ active, payload, label }: any) => {
    if (active && payload && payload.length) {
      const data = payload[0].payload;
      return (
        <div className="mini-chart-tooltip">
          <p className="tooltip-time">{data.time}</p>
          <p className="tooltip-price">
            가격: {payload[0].value.toFixed(symbol === 'USDJPY' ? 2 : symbol.includes('BTC') ? 0 : 4)}
          </p>
        </div>
      );
    }
    return null;
  };

  // 로딩 상태
  if (loading) {
    return (
      <div className="mini-chart-container" style={{ width, height }}>
        <div className="mini-chart-loading">
          <div className="loading-spinner"></div>
          <span>차트 로딩 중...</span>
        </div>
      </div>
    );
  }

  // 에러 상태
  if (error || !chartData) {
    return (
      <div className="mini-chart-container" style={{ width, height }}>
        <div className="mini-chart-error">
          <span className="error-icon">📊</span>
          <span className="error-text">차트 없음</span>
          {error && <span className="error-detail">{error.substring(0, 20)}...</span>}
        </div>
      </div>
    );
  }

  const formattedData = formatDataForChart(chartData.data);
  const isPositive = chartData.price_change >= 0;
  const lineColor = isPositive ? '#22c55e' : '#ef4444';

  return (
    <div className="mini-chart-container" style={{ width, height }}>
      {/* 차트 헤더 */}
      <div className="mini-chart-header">
        <span className="chart-source">{chartData.source.toUpperCase()}</span>
        <span className={`chart-change ${isPositive ? 'positive' : 'negative'}`}>
          {isPositive ? '+' : ''}{chartData.price_change_percent.toFixed(2)}%
        </span>
      </div>

      {/* 차트 영역 */}
      <div className="mini-chart-content">
        <ResponsiveContainer width="100%" height="100%">
          <LineChart data={formattedData} margin={{ top: 5, right: 5, left: 5, bottom: 5 }}>
            <XAxis
              dataKey="index"
              axisLine={false}
              tickLine={false}
              tick={false}
            />
            <YAxis
              axisLine={false}
              tickLine={false}
              tick={false}
              domain={['dataMin - 0.1%', 'dataMax + 0.1%']}
            />
            <Tooltip content={<CustomTooltip />} />
            <Line
              type="monotone"
              dataKey="close"
              stroke={lineColor}
              strokeWidth={1.5}
              dot={false}
              activeDot={{ r: 3, fill: lineColor }}
            />
          </LineChart>
        </ResponsiveContainer>
      </div>

      {/* 현재가 표시 */}
      <div className="mini-chart-price">
        <span className="current-price">
          {chartData.current_price.toFixed(symbol === 'USDJPY' ? 2 : symbol.includes('BTC') ? 0 : 4)}
        </span>
      </div>
    </div>
  );
};

export default MiniChart;