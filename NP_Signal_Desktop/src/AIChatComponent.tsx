import React, { useState, useEffect, useRef } from 'react';
import io from 'socket.io-client';

// Types
interface ChatMessage {
  id: string;
  text: string;
  sender: 'user' | 'ai';
  timestamp: Date;
  isTyping?: boolean;
}

interface Notification {
  id: string;
  type: 'trading' | 'technical' | 'news' | 'risk' | 'system';
  priority: 'critical' | 'high' | 'medium' | 'low';
  title: string;
  message: string;
  timestamp: string;
  data?: any;
  actions?: Array<{label: string; action: string}>;
}

interface AIResponse {
  message: string;
  analysis?: any;
  recommendation?: string;
  confidence?: number;
}

interface AIChatComponentProps {
  externalMessages?: {id: string, text: string, sender: 'user' | 'ai' | 'system', timestamp: Date}[];
  onAddMessage?: (text: string, sender?: 'user' | 'ai' | 'system') => void;
}

const AIChatComponent: React.FC<AIChatComponentProps> = ({ externalMessages = [], onAddMessage }) => {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [notifications, setNotifications] = useState<Notification[]>([]);
  const [inputMessage, setInputMessage] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [isConnected, setIsConnected] = useState(false);
  const [notificationsEnabled, setNotificationsEnabled] = useState(false);
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const socketRef = useRef<any>(null);

  // 외부 메시지를 내부 메시지와 병합
  useEffect(() => {
    if (externalMessages.length > 0) {
      const convertedMessages = externalMessages.map(msg => ({
        id: msg.id,
        text: msg.text,
        sender: msg.sender as 'user' | 'ai',
        timestamp: msg.timestamp,
        isTyping: false
      }));
      setMessages(prev => {
        // 중복 메시지 방지
        const existingIds = prev.map(m => m.id);
        const newMessages = convertedMessages.filter(m => !existingIds.includes(m.id));
        return [...prev, ...newMessages];
      });
    }
  }, [externalMessages]);

  useEffect(() => {
    // 초기 연결 상태 확인
    checkConnection();

    // Socket.IO 연결 설정
    socketRef.current = io('http://localhost:5500');

    socketRef.current.on('connect', () => {
      console.log('Socket 연결됨');
      setIsConnected(true);
    });

    socketRef.current.on('disconnect', () => {
      console.log('Socket 연결 해제됨');
      setIsConnected(false);
    });

    socketRef.current.on('notification', (notification: Notification) => {
      console.log('새 알림 수신:', notification);
      addNotificationAsMessage(notification);
      setNotifications(prev => [notification, ...prev.slice(0, 49)]); // 최대 50개 유지
    });

    // 환영 메시지 추가
    const welcomeMessage: ChatMessage = {
      id: 'welcome',
      text: '🤖 노틸러스AI 알림 시스템에 연결되었습니다!\n\n실시간 거래 알림을 받으려면 "알림 시작" 버튼을 클릭하세요.',
      sender: 'ai',
      timestamp: new Date()
    };
    setMessages([welcomeMessage]);

    return () => {
      if (socketRef.current) {
        socketRef.current.disconnect();
      }
    };
  }, []);

  useEffect(() => {
    scrollToBottom();
  }, [messages]);

  const checkConnection = async () => {
    try {
      const response = await fetch('http://localhost:5500/api/health');
      setIsConnected(response.ok);
    } catch (error) {
      setIsConnected(false);
    }
  };

  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  };

  const sendMessage = async () => {
    if (!inputMessage.trim() || isLoading) return;

    const userMessage: ChatMessage = {
      id: Date.now().toString(),
      text: inputMessage.trim(),
      sender: 'user',
      timestamp: new Date()
    };

    setMessages(prev => [...prev, userMessage]);
    setInputMessage('');
    setIsLoading(true);

    // 타이핑 인디케이터 추가
    const typingMessage: ChatMessage = {
      id: 'typing',
      text: '답변을 생성하고 있습니다...',
      sender: 'ai',
      timestamp: new Date(),
      isTyping: true
    };
    setMessages(prev => [...prev, typingMessage]);

    try {
      const response = await fetch('http://localhost:5500/api/ai-chat', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          message: userMessage.text,
          context: {
            timestamp: new Date().toISOString(),
            user_query: userMessage.text
          }
        })
      });

      if (!response.ok) {
        throw new Error('AI 서비스에 연결할 수 없습니다.');
      }

      const aiResponse: AIResponse = await response.json();

      // 타이핑 메시지 제거하고 실제 응답 추가
      setMessages(prev => {
        const withoutTyping = prev.filter(msg => msg.id !== 'typing');
        const aiMessage: ChatMessage = {
          id: Date.now().toString(),
          text: aiResponse.message,
          sender: 'ai',
          timestamp: new Date()
        };
        return [...withoutTyping, aiMessage];
      });

    } catch (error) {
      // 타이핑 메시지 제거하고 에러 메시지 추가
      setMessages(prev => {
        const withoutTyping = prev.filter(msg => msg.id !== 'typing');
        const errorMessage: ChatMessage = {
          id: Date.now().toString(),
          text: '죄송합니다. 현재 AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도해주세요.',
          sender: 'ai',
          timestamp: new Date()
        };
        return [...withoutTyping, errorMessage];
      });
    } finally {
      setIsLoading(false);
    }
  };

  const handleKeyPress = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      sendMessage();
    }
  };

  const formatTime = (date: Date) => {
    return date.toLocaleTimeString('ko-KR', {
      hour: '2-digit',
      minute: '2-digit'
    });
  };

  const addNotificationAsMessage = (notification: Notification) => {
    const priorityEmoji = {
      critical: '🚨',
      high: '⚠️',
      medium: '📊',
      low: 'ℹ️'
    };

    const typeEmoji = {
      trading: '💰',
      technical: '📈',
      news: '📰',
      risk: '⚠️',
      system: '🔧'
    };

    const message: ChatMessage = {
      id: notification.id,
      text: `${priorityEmoji[notification.priority]} ${typeEmoji[notification.type]} **${notification.title}**\n\n${notification.message}`,
      sender: 'ai',
      timestamp: new Date(notification.timestamp)
    };

    setMessages(prev => [...prev, message]);
  };

  const toggleNotifications = async () => {
    try {
      const endpoint = notificationsEnabled ? '/api/notifications/stop' : '/api/notifications/start';
      const response = await fetch(`http://localhost:5500${endpoint}`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        }
      });

      if (response.ok) {
        setNotificationsEnabled(!notificationsEnabled);
        const statusMessage: ChatMessage = {
          id: Date.now().toString(),
          text: notificationsEnabled ? '🔕 AI 알림 시스템이 중지되었습니다.' : '🔔 AI 알림 시스템이 시작되었습니다! 실시간 모니터링을 시작합니다.',
          sender: 'ai',
          timestamp: new Date()
        };
        setMessages(prev => [...prev, statusMessage]);
      }
    } catch (error) {
      console.error('알림 상태 변경 실패:', error);
    }
  };

  const sendTestNotification = async () => {
    try {
      const response = await fetch('http://localhost:5500/api/notifications/test', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          title: '테스트 알림',
          message: '알림 시스템이 정상적으로 작동하고 있습니다.',
          data: { test: true }
        })
      });

      if (response.ok) {
        console.log('테스트 알림 전송됨');
      }
    } catch (error) {
      console.error('테스트 알림 실패:', error);
    }
  };

  const triggerLearningCycle = async () => {
    try {
      const response = await fetch('http://localhost:5500/api/learning/trigger', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        }
      });

      if (response.ok) {
        const statusMessage: ChatMessage = {
          id: Date.now().toString(),
          text: '🧠 AI 학습 사이클이 즉시 실행됩니다. 분석 결과는 곧 알림으로 전송됩니다.',
          sender: 'ai',
          timestamp: new Date()
        };
        setMessages(prev => [...prev, statusMessage]);
      } else {
        const errorData = await response.json();
        const errorMessage: ChatMessage = {
          id: Date.now().toString(),
          text: `⚠️ 학습 실행 실패: ${errorData.message}`,
          sender: 'ai',
          timestamp: new Date()
        };
        setMessages(prev => [...prev, errorMessage]);
      }
    } catch (error) {
      console.error('학습 사이클 실행 실패:', error);
    }
  };

  const clearChat = () => {
    setMessages([{
      id: 'welcome',
      text: '알림이 초기화되었습니다. 새로운 알림을 받으려면 알림 시작 버튼을 클릭하세요.',
      sender: 'ai',
      timestamp: new Date()
    }]);
    setNotifications([]);
  };

  return (
    <div className="ai-chat-container">
      {/* 헤더 */}
      <div className="chat-header">
        <div className="chat-title">
          <div className="ai-icon">🤖</div>
          <span>AI 어시스턴트</span>
        </div>
        <div className="chat-controls">
          <div className={`connection-status ${isConnected ? 'connected' : 'disconnected'}`}>
            <span className="status-dot"></span>
            <span className="status-text">
              {isConnected ? '연결됨' : '연결 끊김'}
            </span>
          </div>
          <button
            className={`notification-toggle-btn ${notificationsEnabled ? 'active' : ''}`}
            onClick={toggleNotifications}
            title={notificationsEnabled ? '알림 중지' : '알림 시작'}
          >
            {notificationsEnabled ? '🔔' : '🔕'}
          </button>
          <button
            className="test-notification-btn"
            onClick={sendTestNotification}
            title="테스트 알림"
            disabled={!notificationsEnabled}
          >
            🧪
          </button>
          <button
            className="learning-trigger-btn"
            onClick={triggerLearningCycle}
            title="AI 학습 실행"
            disabled={!notificationsEnabled}
          >
            🧠
          </button>
          <button
            className="clear-chat-btn"
            onClick={clearChat}
            title="알림 초기화"
          >
            🗑️
          </button>
        </div>
      </div>

      {/* 메시지 영역 */}
      <div className="messages-container">
        {messages.map((message) => (
          <div
            key={message.id}
            className={`message ${message.sender} ${message.isTyping ? 'typing' : ''}`}
          >
            <div className="message-content">
              <div className="message-text">
                {message.isTyping ? (
                  <div className="typing-indicator">
                    <span></span>
                    <span></span>
                    <span></span>
                  </div>
                ) : (
                  message.text
                )}
              </div>
              <div className="message-time">
                {formatTime(message.timestamp)}
              </div>
            </div>
          </div>
        ))}
        <div ref={messagesEndRef} />
      </div>

      {/* 알림 상태 표시 */}
      <div className="notification-status">
        <div className="status-info">
          <span className={`status-indicator ${notificationsEnabled ? 'active' : 'inactive'}`}>
            {notificationsEnabled ? '🟢' : '🔴'}
          </span>
          <span className="status-text">
            {notificationsEnabled ? 'AI 모니터링 활성화' : 'AI 모니터링 비활성화'}
          </span>
        </div>
        <div className="notification-count">
          총 알림: {notifications.length}개
        </div>
      </div>
    </div>
  );
};

export default AIChatComponent;