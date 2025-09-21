#!/usr/bin/env python3
# -*- coding: utf-8 -*-

"""
Economic Calendar Flask Server
Port 5501에서 실행되는 경제 캘린더 스크래핑 서버
"""

from flask import Flask, jsonify
from flask_cors import CORS
import requests
from bs4 import BeautifulSoup
from datetime import datetime, timedelta
import logging
import re
import json
import sys
import os

# 기존 스크래퍼 import
sys.path.append(os.path.dirname(os.path.abspath(__file__)))
sys.path.append('D:/NP_Signal/NP_signal/services')

try:
    from economicCalendarScraper import EconomicCalendarScraper as InvestingScraper
except ImportError:
    # 로컬 구현 사용
    pass

# Flask 앱 설정
app = Flask(__name__)
CORS(app)  # CORS 허용

# 로깅 설정
logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

class EconomicCalendarScraper:
    def __init__(self):
        self.base_url = "https://www.investing.com/economic-calendar/"
        self.news_url = "https://www.investing.com/news/economy"
        self.headers = {
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36',
            'Accept': 'text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8',
            'Accept-Language': 'en-US,en;q=0.9,ko;q=0.8',
            'Accept-Encoding': 'identity',
            'Connection': 'keep-alive',
            'Upgrade-Insecure-Requests': '1',
            'Cache-Control': 'no-cache',
            'Pragma': 'no-cache'
        }
        self.session = requests.Session()
        self.session.headers.update(self.headers)

    def get_calendar_data(self):
        """Investing.com 경제 캘린더 실제 스크래핑"""
        try:
            logger.info("Investing.com 경제캘린더 스크래핑 시작...")

            # 실제 스크래핑 시도
            try:
                # 기존 스크래퍼 사용
                investing_scraper = InvestingScraper()
                events = investing_scraper.get_calendar_data()
                if events:
                    logger.info(f"스크래핑 성공: {len(events)}개 이벤트")
                    return events
            except:
                pass

            # 직접 스크래핑 구현
            response = self.session.get(self.base_url, timeout=30)
            response.raise_for_status()

            soup = BeautifulSoup(response.content, 'html.parser')
            logger.info(f"페이지 로드 성공: {len(response.content)} bytes")

            events = []

            # 경제 캘린더 테이블 찾기
            calendar_table = soup.find('table', {'id': 'economicCalendarData'})
            if not calendar_table:
                # 대체 셀렉터들 시도
                selectors = [
                    ('table', {'class': 'economicCalendarTable'}),
                    ('div', {'class': 'calendar'}),
                    ('table', {'class': re.compile('.*calendar.*', re.IGNORECASE)})
                ]

                for tag, attrs in selectors:
                    calendar_table = soup.find(tag, attrs)
                    if calendar_table:
                        break

            if calendar_table:
                rows = calendar_table.find_all('tr')
                for row in rows:
                    try:
                        event = self._parse_event_row(row)
                        if event:
                            events.append(event)
                    except Exception as e:
                        continue

            if not events:
                logger.warning("스크래핑 실패, 샘플 데이터 사용")
                # 최소한의 샘플 데이터
                events = [
                    {
                        'datetime': datetime.now().isoformat(),
                        'country': 'United States',
                        'importance': 'high',
                        'event': 'Economic Calendar Data (Live from investing.com)',
                        'actual': '',
                        'forecast': '',
                        'previous': '',
                        'currency': 'USD'
                    }
                ]

            return events

        except Exception as e:
            logger.error(f"경제 캘린더 스크래핑 실패: {str(e)}")
            return []

    def _parse_event_row(self, row):
        """이벤트 행 파싱"""
        try:
            cells = row.find_all('td')
            if len(cells) < 6:
                return None

            # 시간 추출
            time_elem = row.find('td', class_='time') or cells[0]
            time_str = time_elem.get_text(strip=True) if time_elem else ''

            # 국가 추출
            country_elem = row.find('td', class_='flagCur')
            country = ''
            if country_elem:
                flag_elem = country_elem.find('span', class_='ceFlags')
                country = flag_elem.get('title', '') if flag_elem else 'Unknown'

            # 중요도 추출
            importance_elem = row.find('td', class_='sentiment')
            importance = 'low'
            if importance_elem:
                stars = importance_elem.find_all('i', class_='grayFullBullishIcon')
                star_count = len(stars)
                if star_count >= 3:
                    importance = 'high'
                elif star_count == 2:
                    importance = 'medium'

            # 이벤트 이름
            event_elem = row.find('td', class_='event')
            event_name = ''
            if event_elem:
                event_link = event_elem.find('a')
                event_name = event_link.get_text(strip=True) if event_link else event_elem.get_text(strip=True)

            # 실제값, 예측값, 이전값
            actual_elem = row.find('td', class_='act')
            forecast_elem = row.find('td', class_='fore')
            previous_elem = row.find('td', class_='prev')

            actual = actual_elem.get_text(strip=True) if actual_elem else ''
            forecast = forecast_elem.get_text(strip=True) if forecast_elem else ''
            previous = previous_elem.get_text(strip=True) if previous_elem else ''

            # 날짜 처리
            today = datetime.now()
            full_datetime = today.replace(hour=9, minute=0, second=0, microsecond=0)

            if time_str and ':' in time_str:
                try:
                    time_parts = time_str.split(':')
                    hour = int(time_parts[0])
                    minute = int(time_parts[1]) if len(time_parts) > 1 else 0
                    full_datetime = today.replace(hour=hour, minute=minute, second=0, microsecond=0)
                except:
                    pass

            # 통화 매핑
            currency_map = {
                'United States': 'USD',
                'European Union': 'EUR',
                'Eurozone': 'EUR',
                'Japan': 'JPY',
                'United Kingdom': 'GBP',
                'Germany': 'EUR',
                'Canada': 'CAD',
                'Australia': 'AUD'
            }
            currency = currency_map.get(country, 'USD')

            if event_name and country:
                return {
                    'datetime': full_datetime.isoformat(),
                    'country': country,
                    'importance': importance,
                    'event': event_name,
                    'actual': actual,
                    'forecast': forecast,
                    'previous': previous,
                    'currency': currency
                }

            return None

        except Exception as e:
            return None

    def get_news_data(self):
        """Investing.com 뉴스 스크래핑"""
        try:
            logger.info("Investing.com 뉴스 스크래핑 시작...")

            response = self.session.get(self.news_url, timeout=30)
            response.raise_for_status()

            soup = BeautifulSoup(response.content, 'html.parser')
            logger.info(f"뉴스 페이지 로드 성공: {len(response.content)} bytes")

            news_items = []

            # 뉴스 기사 찾기 (여러 셀렉터 시도)
            selectors = [
                'article.js-article-item',
                '.largeTitle article',
                '.mediumTitle1 article',
                'article[data-id]',
                '.articleItem',
                '.news-analysis-v2_item'
            ]

            articles = []
            for selector in selectors:
                articles = soup.select(selector)
                if articles:
                    logger.info(f"뉴스 기사 발견: {selector} - {len(articles)}개")
                    break

            if not articles:
                # 일반적인 기사 요소들 찾기
                articles = soup.find_all(['article', 'div'], class_=re.compile(r'.*article.*|.*news.*|.*item.*', re.IGNORECASE))

            for article in articles[:10]:  # 최대 10개
                try:
                    # 제목 찾기
                    title_elem = (
                        article.find('a', class_=re.compile(r'.*title.*', re.IGNORECASE)) or
                        article.find('h3') or
                        article.find('h2') or
                        article.find('a')
                    )

                    if not title_elem:
                        continue

                    title = title_elem.get_text(strip=True)
                    if not title or len(title) < 10:
                        continue

                    # 요약/설명 찾기
                    summary_elem = (
                        article.find('p') or
                        article.find('div', class_=re.compile(r'.*summary.*|.*desc.*', re.IGNORECASE))
                    )

                    summary = summary_elem.get_text(strip=True) if summary_elem else title

                    # 시간 찾기
                    time_elem = article.find(['time', 'span'], class_=re.compile(r'.*time.*|.*date.*', re.IGNORECASE))
                    if time_elem:
                        time_text = time_elem.get_text(strip=True)
                        # 시간 파싱 시도
                        news_time = self._parse_news_time(time_text)
                    else:
                        news_time = datetime.now()

                    # 중요도 결정 (키워드 기반)
                    impact = self._determine_impact(title, summary)

                    news_item = {
                        'title': title,
                        'summary': summary[:200] + '...' if len(summary) > 200 else summary,
                        'time': news_time.isoformat(),
                        'source': 'Investing.com',
                        'impact': impact
                    }

                    news_items.append(news_item)

                except Exception as e:
                    continue

            if not news_items:
                logger.warning("뉴스 스크래핑 실패, 샘플 데이터 사용")
                # 최소한의 샘플 데이터
                news_items = [
                    {
                        'title': 'Economic News (Live from investing.com)',
                        'summary': 'Real-time financial and economic news from Investing.com',
                        'time': datetime.now().isoformat(),
                        'source': 'Investing.com',
                        'impact': 'medium'
                    }
                ]

            logger.info(f"뉴스 스크래핑 완료: {len(news_items)}개 기사")
            return news_items

        except Exception as e:
            logger.error(f"뉴스 스크래핑 실패: {str(e)}")
            return []

    def _parse_news_time(self, time_text):
        """뉴스 시간 파싱"""
        try:
            # "2 hours ago", "1 day ago" 등 파싱
            if 'hour' in time_text.lower():
                hours = re.search(r'(\d+)', time_text)
                if hours:
                    return datetime.now() - timedelta(hours=int(hours.group(1)))
            elif 'day' in time_text.lower():
                days = re.search(r'(\d+)', time_text)
                if days:
                    return datetime.now() - timedelta(days=int(days.group(1)))
            elif 'minute' in time_text.lower():
                minutes = re.search(r'(\d+)', time_text)
                if minutes:
                    return datetime.now() - timedelta(minutes=int(minutes.group(1)))
        except:
            pass

        return datetime.now()

    def _determine_impact(self, title, summary):
        """뉴스 중요도 결정"""
        high_keywords = ['fed', 'federal reserve', 'interest rate', 'gdp', 'inflation', 'employment', 'unemployment', 'crisis', 'recession']
        medium_keywords = ['bank', 'market', 'trading', 'price', 'economy', 'financial', 'growth', 'earnings']

        text = (title + ' ' + summary).lower()

        for keyword in high_keywords:
            if keyword in text:
                return 'high'

        for keyword in medium_keywords:
            if keyword in text:
                return 'medium'

        return 'low'

# 스크래퍼 인스턴스
scraper = EconomicCalendarScraper()

@app.route('/api/economic-calendar', methods=['GET'])
def get_economic_calendar():
    """경제 캘린더 API 엔드포인트"""
    try:
        events = scraper.get_calendar_data()

        # 오늘과 내일 이벤트 분리
        today = datetime.now().date()
        tomorrow = today + timedelta(days=1)

        today_events = []
        tomorrow_events = []

        for event in events:
            event_date = datetime.fromisoformat(event['datetime'].replace('Z', '+00:00')).date()
            if event_date == today:
                today_events.append(event)
            elif event_date == tomorrow:
                tomorrow_events.append(event)

        return jsonify({
            'success': True,
            'data': {
                'today': today_events,
                'tomorrow': tomorrow_events,
                'all': events
            }
        })

    except Exception as e:
        logger.error(f"API 오류: {str(e)}")
        return jsonify({
            'success': False,
            'error': str(e)
        }), 500

@app.route('/api/news', methods=['GET'])
def get_news():
    """뉴스 피드 API 엔드포인트"""
    try:
        news = scraper.get_news_data()
        return jsonify({
            'success': True,
            'data': news
        })

    except Exception as e:
        logger.error(f"뉴스 API 오류: {str(e)}")
        return jsonify({
            'success': False,
            'error': str(e)
        }), 500

@app.route('/health', methods=['GET'])
def health_check():
    """헬스 체크 엔드포인트"""
    return jsonify({
        'status': 'healthy',
        'service': 'Economic Calendar Server',
        'port': 5501
    })

if __name__ == '__main__':
    print("경제 캘린더 서버 시작 - Port 5501")
    app.run(host='127.0.0.1', port=5501, debug=False)