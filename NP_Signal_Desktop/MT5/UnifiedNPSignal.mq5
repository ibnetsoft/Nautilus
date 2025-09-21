//+------------------------------------------------------------------+
//|                                               UnifiedNautilusAI.mq5       |
//|                                Copyright 2024, Your Company           |
//|                                      https://www.mql5.com   |
//+------------------------------------------------------------------+
#property copyright "Your Company1"
#property link      "https://www.mql5.com"
#property version   "3.00"
#property description "통합 노틸러스AI EA - 계좌 연결 + 자동 거래"

//--- EA 파라메터 (외부 설정 가능)
input string MT5_Login = "1598558";           // MT5 로그인 ID
input string MT5_Password = "8@OZ@y3CmGR&vpl"; // MT5 비밀번호
input string MT5_Server = "Bybit-Demo";        // MT5 서버명

#include <Trade\Trade.mqh>
#include <Files\File.mqh>

CTrade trade;

//--- 설정 변수
string config_file = "config.txt";
string login = "";
string password = "";
string server = "";

//--- 파일 경로 변수 (MQL5 Files 폴더 기준)
string shared_data_path = "shared_data\\";
string orders_path = "shared_data\\orders\\";
string results_path = "shared_data\\results\\";

//--- 연결 요청/응답 파일
string connection_request_file = "connection_request.json";
string connection_response_file = "connection_response.json";


//--- 주문 데이터 구조체
struct OrderData
{
    string symbol;
    double volume;
    string order_type;
    double price;
    double sl;
    double tp;
    string comment;
    ulong ticket;
    string action;
};

//--- 연결 요청 데이터 구조체
struct ConnectionRequest
{
    string login;
    string password;
    string server;
    string action;
};

//+------------------------------------------------------------------+
//| 디렉토리 생성                                                        |
//+------------------------------------------------------------------+
void CreateDirectories()
{
    if(!FolderCreate(shared_data_path, FILE_COMMON))
    {
        Print("공유 데이터 디렉토리 생성 실패: ", shared_data_path, ", 오류: ", GetLastError());
    }
    else
    {
        Print("공유 데이터 디렉토리 생성됨: ", shared_data_path);
    }

    if(!FolderCreate(orders_path, FILE_COMMON))
    {
        Print("주문 디렉토리 생성 실패: ", orders_path, ", 오류: ", GetLastError());
    }
    else
    {
        Print("주문 디렉토리 생성됨: ", orders_path);
    }

    if(!FolderCreate(results_path, FILE_COMMON))
    {
        Print("결과 디렉토리 생성 실패: ", results_path, ", 오류: ", GetLastError());
    }
    else
    {
        Print("결과 디렉토리 생성됨: ", results_path);
    }
}

//+------------------------------------------------------------------+
//| 설정 파일 읽기                                                       |
//+------------------------------------------------------------------+
bool ReadConfig()
{
    login = MT5_Login;
    password = MT5_Password;
    server = MT5_Server;

    Print("EA 파라메터 설정 로드됨 - Login: ", login, ", Server: ", server);
    return true;
}

//+------------------------------------------------------------------+
//| 연결 요청 확인                                                      |
//+------------------------------------------------------------------+
void CheckConnectionRequest()
{
    string request_path = connection_request_file;

    int handle = FileOpen(request_path, FILE_READ|FILE_TXT|FILE_COMMON);
    if(handle == INVALID_HANDLE)
        return;

    string json_content = "";
    while(!FileIsEnding(handle))
    {
        json_content += FileReadString(handle) + "\n";
    }
    FileClose(handle);

    if(StringLen(json_content) == 0)
        return;

    Print("연결 요청 수신됨: ", json_content);

    ConnectionRequest request;
    if(!ParseConnectionRequest(json_content, request))
    {
        Print("연결 요청 파싱 실패");
        FileDelete(request_path, FILE_COMMON);
        return;
    }

    ProcessConnectionRequest(request);
    FileDelete(request_path, FILE_COMMON);
}

//+------------------------------------------------------------------+
//| 연결 요청 파싱                                                      |
//+------------------------------------------------------------------+
bool ParseConnectionRequest(string json, ConnectionRequest &request)
{
    request.login = ExtractJsonValue(json, "login");
    request.password = ExtractJsonValue(json, "password");
    request.server = ExtractJsonValue(json, "server");
    request.action = ExtractJsonValue(json, "action");

    return (request.login != "" && request.password != "" && request.server != "");
}

//+------------------------------------------------------------------+
//| 연결 요청 처리                                                      |
//+------------------------------------------------------------------+
void ProcessConnectionRequest(ConnectionRequest &request)
{
    Print("연결 요청 처리 중: ", request.login, "@", request.server);

    double balance = AccountInfoDouble(ACCOUNT_BALANCE);
    double equity = AccountInfoDouble(ACCOUNT_EQUITY);
    double margin = AccountInfoDouble(ACCOUNT_MARGIN);
    double free_margin = AccountInfoDouble(ACCOUNT_MARGIN_FREE);
    double profit = AccountInfoDouble(ACCOUNT_PROFIT);

    double margin_level = 0;
    if(margin > 0)
        margin_level = (equity / margin) * 100;

    int total_positions = PositionsTotal();

    string response_json = "{\n";
    response_json += "  \"success\": true,\n";
    response_json += "  \"login\": \"" + IntegerToString(AccountInfoInteger(ACCOUNT_LOGIN)) + "\",\n";
    response_json += "  \"server\": \"" + request.server + "\",\n";
    response_json += "  \"balance\": " + DoubleToString(balance, 2) + ",\n";
    response_json += "  \"equity\": " + DoubleToString(equity, 2) + ",\n";
    response_json += "  \"margin\": " + DoubleToString(margin, 2) + ",\n";
    response_json += "  \"free_margin\": " + DoubleToString(free_margin, 2) + ",\n";
    response_json += "  \"margin_level\": " + DoubleToString(margin_level, 2) + ",\n";
    response_json += "  \"profit\": " + DoubleToString(profit, 2) + ",\n";
    response_json += "  \"open_positions\": " + IntegerToString(total_positions) + ",\n";
    response_json += "  \"currency\": \"" + AccountInfoString(ACCOUNT_CURRENCY) + "\",\n";
    response_json += "  \"connected\": true,\n";
    response_json += "  \"message\": \"" + request.server + " 연결 성공 - 실시간 데이터 수신 중\"\n";
    response_json += "}\n";

    SaveConnectionResponse(response_json);
}

//+------------------------------------------------------------------+
//| 연결 응답 저장                                                      |
//+------------------------------------------------------------------+
void SaveConnectionResponse(string response_json)
{
    string response_path = connection_response_file;

    int handle = FileOpen(response_path, FILE_WRITE|FILE_TXT|FILE_COMMON);
    if(handle != INVALID_HANDLE)
    {
        FileWriteString(handle, response_json);
        FileClose(handle);
        Print("연결 응답 저장됨: ", response_path);
    }
    else
    {
        Print("연결 응답 파일 저장 실패: ", response_path, ", 오류: ", GetLastError());
    }
}

//+------------------------------------------------------------------+
//| 새 주문 확인                                                        |
//+------------------------------------------------------------------+
void CheckForNewOrders()
{
    string search_path = orders_path + "*.json";
    string filename;
    long search_handle = FileFindFirst(search_path, filename, FILE_COMMON);

    if(search_handle == INVALID_HANDLE)
        return;

    do
    {
        if(StringFind(filename, "order_") == 0)
        {
            ProcessOrderFile(filename);
        }
    }
    while(FileFindNext(search_handle, filename));

    FileFindClose(search_handle);
}

//+------------------------------------------------------------------+
//| 주문 파일 처리                                                      |
//+------------------------------------------------------------------+
void ProcessOrderFile(string filename)
{
    string full_path = orders_path + filename;

    string json_content = ReadJsonFile(full_path);
    if(json_content == "")
        return;

    string order_id = ExtractOrderId(filename);
    if(order_id == "")
        return;

    if(StringFind(json_content, "\"action\":\"GET_POSITIONS\"") >= 0)
    {
        GetPositions(order_id);
        FileDelete(full_path, FILE_COMMON);
        return;
    }

    if(StringFind(json_content, "\"action\":\"CLOSE\"") >= 0)
    {
        ClosePosition(json_content, order_id);
        FileDelete(full_path, FILE_COMMON);
        return;
    }

    OrderData order;
    if(!ParseOrderJson(json_content, order))
    {
        SaveResult(order_id, false, "JSON 파싱 실패", 0, 0);
        FileDelete(full_path, FILE_COMMON);
        return;
    }

    bool success = ExecuteOrder(order);

    if(success)
    {
        SaveResult(order_id, true, "주문 성공", order.ticket, order.price);
    }
    else
    {
        SaveResult(order_id, false, "주문 실패: " + IntegerToString(GetLastError()), 0, 0);
    }

    FileDelete(full_path, FILE_COMMON);
}

//+------------------------------------------------------------------+
//| 포지션 조회                                                          |
//+------------------------------------------------------------------+
void GetPositions(string order_id)
{
    string positions_json = "{\n";
    positions_json += "    \"order_id\": \"" + order_id + "\",\n";
    positions_json += "    \"success\": true,\n";
    positions_json += "    \"positions\": [\n";

    int total = PositionsTotal();
    for(int i = 0; i < total; i++)
    {
        if(PositionSelectByTicket(PositionGetTicket(i)))
        {
            if(i > 0) positions_json += ",\n";

            positions_json += "        {\n";
            positions_json += "            \"ticket\": " + IntegerToString(PositionGetInteger(POSITION_TICKET)) + ",\n";
            positions_json += "            \"symbol\": \"" + PositionGetString(POSITION_SYMBOL) + "\",\n";
            positions_json += "            \"type\": \"" + (PositionGetInteger(POSITION_TYPE) == POSITION_TYPE_BUY ? "BUY" : "SELL") + "\",\n";
            positions_json += "            \"volume\": " + DoubleToString(PositionGetDouble(POSITION_VOLUME), 2) + ",\n";
            positions_json += "            \"price\": " + DoubleToString(PositionGetDouble(POSITION_PRICE_OPEN), 5) + ",\n";
            positions_json += "            \"current_price\": " + DoubleToString(PositionGetDouble(POSITION_PRICE_CURRENT), 5) + ",\n";
            positions_json += "            \"profit\": " + DoubleToString(PositionGetDouble(POSITION_PROFIT), 2) + "\n";
            positions_json += "        }";
        }
    }

    positions_json += "\n    ],\n";
    positions_json += "    \"total\": " + IntegerToString(total) + ",\n";
    positions_json += "    \"timestamp\": \"" + TimeToString(TimeCurrent()) + "\"\n";
    positions_json += "}\n";

    string filename = results_path + "result_" + order_id + ".json";
    int handle = FileOpen(filename, FILE_WRITE|FILE_TXT|FILE_ANSI|FILE_COMMON);
    if(handle != INVALID_HANDLE)
    {
        FileWriteString(handle, positions_json);
        FileClose(handle);
        Print("포지션 정보 저장됨: ", filename);
    }
    else
    {
        Print("포지션 정보 저장 실패: ", filename, ", 오류: ", GetLastError());
    }
}

//+------------------------------------------------------------------+
//| 포지션 닫기                                                          |
//+------------------------------------------------------------------+
void ClosePosition(string json_content, string order_id)
{
    string ticket_str = ExtractJsonValue(json_content, "ticket");
    ulong ticket = StringToInteger(ticket_str);

    bool success = false;
    string message = "";

    if(ticket > 0)
    {
        if(PositionSelectByTicket(ticket))
        {
            if(trade.PositionClose(ticket))
            {
                success = true;
                message = "포지션 닫기 성공";
            }
            else
            {
                message = "포지션 닫기 실패: " + IntegerToString(GetLastError());
            }
        }
        else
        {
            message = "포지션을 찾을 수 없습니다: " + IntegerToString(ticket);
        }
    }
    else
    {
        int closed = 0;
        int total = PositionsTotal();

        for(int i = total - 1; i >= 0; i--)
        {
            if(PositionSelectByTicket(PositionGetTicket(i)))
            {
                if(trade.PositionClose(PositionGetTicket(i)))
                {
                    closed++;
                }
            }
        }

        success = (closed > 0);
        message = IntegerToString(closed) + "개 포지션 닫음";
    }

    SaveResult(order_id, success, message, ticket, 0);
}

//+------------------------------------------------------------------+
//| JSON 파일 읽기                                                      |
//+------------------------------------------------------------------+
string ReadJsonFile(string filepath)
{
    int handle = FileOpen(filepath, FILE_READ|FILE_TXT|FILE_COMMON);
    if(handle == INVALID_HANDLE)
    {
        Print("파일 읽기 실패: ", filepath, ", 오류 코드: ", GetLastError());
        return "";
    }

    string content = "";
    while(!FileIsEnding(handle))
    {
        content += FileReadString(handle) + "\n";
    }

    FileClose(handle);
    Print("파일 읽기 성공: ", filepath);
    return content;
}

//+------------------------------------------------------------------+
//| 주문 ID 추출                                                        |
//+------------------------------------------------------------------+
string ExtractOrderId(string filename)
{
    string order_id = StringSubstr(filename, 6);
    int dot_pos = StringFind(order_id, ".json");
    if(dot_pos > 0)
        order_id = StringSubstr(order_id, 0, dot_pos);
    return order_id;
}

//+------------------------------------------------------------------+
//| JSON 파싱                                                          |
//+------------------------------------------------------------------+
bool ParseOrderJson(string json, OrderData &order)
{
    order.action = ExtractJsonValue(json, "action");
    order.symbol = ExtractJsonValue(json, "symbol");
    if(order.symbol == "") order.symbol = "EURUSD";

    string volume_str = ExtractJsonValue(json, "volume");
    order.volume = StringToDouble(volume_str);
    if(order.volume <= 0) order.volume = 0.01;

    order.order_type = ExtractJsonValue(json, "order_type");
    if(order.order_type == "") order.order_type = "BUY";

    string price_str = ExtractJsonValue(json, "price");
    order.price = StringToDouble(price_str);

    string sl_str = ExtractJsonValue(json, "sl");
    order.sl = StringToDouble(sl_str);

    string tp_str = ExtractJsonValue(json, "tp");
    order.tp = StringToDouble(tp_str);

    order.comment = ExtractJsonValue(json, "comment");
    if(order.comment == "") order.comment = "API Order";

    return true;
}

//+------------------------------------------------------------------+
//| JSON 값 추출                                                        |
//+------------------------------------------------------------------+
string ExtractJsonValue(string json, string key)
{
    if(json == "" || key == "")
    {
        Print("JSON 또는 키가 비어있음");
        return "";
    }

    string search_key = "\"" + key + "\":";
    int start_pos = StringFind(json, search_key);
    if(start_pos == -1)
    {
        Print("키를 찾을 수 없음: ", key);
        return "";
    }

    start_pos += StringLen(search_key);

    while(start_pos < StringLen(json) && (StringGetCharacter(json, start_pos) == ' ' ||
          StringGetCharacter(json, start_pos) == '\t'))
        start_pos++;

    if(start_pos >= StringLen(json))
    {
        Print("JSON 형식이 잘못됨: ", key);
        return "";
    }

    if(StringGetCharacter(json, start_pos) == '"')
    {
        start_pos++;
        int end_pos = StringFind(json, "\"", start_pos);
        if(end_pos == -1)
        {
            Print("문자열 값 파싱 실패: ", key);
            return "";
        }
        return StringSubstr(json, start_pos, end_pos - start_pos);
    }
    else
    {
        int end_pos = start_pos;
        while(end_pos < StringLen(json))
        {
            ushort ch = StringGetCharacter(json, end_pos);
            if(ch == ',' || ch == '}' || ch == '\n' || ch == '\r' || ch == ' ')
                break;
            end_pos++;
        }
        string value = StringSubstr(json, start_pos, end_pos - start_pos);
        if(value == "")
        {
            Print("값이 비어있음: ", key);
        }
        return value;
    }
}

//+------------------------------------------------------------------+
//| 주문 실행                                                          |
//+------------------------------------------------------------------+
bool ExecuteOrder(OrderData &order)
{
    if(!SymbolSelect(order.symbol, true))
    {
        Print("심볼 선택 실패: ", order.symbol, ", 오류: ", GetLastError());
        return false;
    }

    if(SymbolInfoDouble(order.symbol, SYMBOL_ASK) == 0 || SymbolInfoDouble(order.symbol, SYMBOL_BID) == 0)
    {
        Print("심볼 가격 정보 가져오기 실패: ", order.symbol);
        return false;
    }

    ENUM_ORDER_TYPE order_type_enum;
    if(order.order_type == "BUY")
        order_type_enum = ORDER_TYPE_BUY;
    else if(order.order_type == "SELL")
        order_type_enum = ORDER_TYPE_SELL;
    else
    {
        Print("잘못된 주문 타입: ", order.order_type);
        return false;
    }

    double execution_price;
    if(order.price <= 0)
    {
        if(order_type_enum == ORDER_TYPE_BUY)
            execution_price = SymbolInfoDouble(order.symbol, SYMBOL_ASK);
        else
            execution_price = SymbolInfoDouble(order.symbol, SYMBOL_BID);
    }
    else
    {
        execution_price = order.price;
    }

    double min_volume = SymbolInfoDouble(order.symbol, SYMBOL_VOLUME_MIN);
    double max_volume = SymbolInfoDouble(order.symbol, SYMBOL_VOLUME_MAX);
    if(order.volume < min_volume || order.volume > max_volume)
    {
        Print("잘못된 볼륨: ", order.volume, ", 허용 범위: ", min_volume, " ~ ", max_volume);
        return false;
    }

    bool result = false;
    if(order_type_enum == ORDER_TYPE_BUY)
    {
        result = trade.Buy(order.volume, order.symbol, execution_price, order.sl, order.tp, order.comment);
    }
    else
    {
        result = trade.Sell(order.volume, order.symbol, execution_price, order.sl, order.tp, order.comment);
    }

    if(result)
    {
        order.ticket = trade.ResultOrder();
        order.price = trade.ResultPrice();
        Print("주문 성공 - Ticket: ", order.ticket, ", Price: ", order.price, ", Symbol: ", order.symbol);
    }
    else
    {
        Print("주문 실패 - Symbol: ", order.symbol, ", 오류: ", GetLastError());
    }

    return result;
}

//+------------------------------------------------------------------+
//| 결과 저장                                                          |
//+------------------------------------------------------------------+
void SaveResult(string order_id, bool success, string message, ulong ticket, double price)
{
    string filename = results_path + "result_" + order_id + ".json";

    int handle = FileOpen(filename, FILE_WRITE|FILE_TXT|FILE_ANSI|FILE_COMMON);
    if(handle == INVALID_HANDLE)
    {
        Print("결과 파일 생성 실패: ", filename, ", 오류: ", GetLastError());
        return;
    }

    FileWriteString(handle, "{\n");
    FileWriteString(handle, "    \"order_id\": \"" + order_id + "\",\n");
    FileWriteString(handle, "    \"success\": " + (success ? "true" : "false") + ",\n");
    FileWriteString(handle, "    \"message\": \"" + message + "\",\n");
    FileWriteString(handle, "    \"ticket\": " + IntegerToString(ticket) + ",\n");
    FileWriteString(handle, "    \"price\": " + DoubleToString(price, 5) + ",\n");
    FileWriteString(handle, "    \"timestamp\": \"" + TimeToString(TimeCurrent()) + "\",\n");
    FileWriteString(handle, "    \"status\": \"" + (success ? "completed" : "failed") + "\"\n");
    FileWriteString(handle, "}\n");

    FileClose(handle);
    Print("결과 저장됨: ", filename);
}

//+------------------------------------------------------------------+
//| Expert initialization function                                   |
//+------------------------------------------------------------------+
int OnInit()
{
    Print("🚀 UnifiedNautilusAI EA 시작됨");

    if(!ReadConfig())
    {
        Print("❌ 설정 읽기 실패");
        return INIT_FAILED;
    }

    CreateDirectories();
    UpdateAccountInfo();

    if(!EventSetTimer(1))
    {
        Print("타이머 설정 실패, 오류: ", GetLastError());
        return INIT_FAILED;
    }

    return INIT_SUCCEEDED;
}

//+------------------------------------------------------------------+
//| Expert deinitialization function                                 |
//+------------------------------------------------------------------+
void OnDeinit(const int reason)
{
    EventKillTimer();
    Print("💤 UnifiedNautilusAI EA 종료됨, 이유: ", reason);
}

//+------------------------------------------------------------------+
//| Timer function                                                    |
//+------------------------------------------------------------------+
void OnTimer()
{
    CheckConnectionRequest();
    UpdateAccountInfo();
    UpdatePositions();
    UpdateSymbolPrices();
    CheckForNewOrders();
}

//+------------------------------------------------------------------+
//| 포지션 정보 업데이트                                            |
//+------------------------------------------------------------------+
void UpdatePositions()
{
    string positions_json = "[\n";
    int total = PositionsTotal();

    for(int i = 0; i < total; i++)
    {
        ulong ticket = PositionGetTicket(i);
        if(PositionSelectByTicket(ticket))
        {
            if(i > 0) positions_json += ",\n";

            positions_json += "  {\n";
            positions_json += "    \"ticket\": " + IntegerToString(ticket) + ",\n";
            positions_json += "    \"symbol\": \"" + PositionGetString(POSITION_SYMBOL) + "\",\n";
            positions_json += "    \"type\": \"" + (PositionGetInteger(POSITION_TYPE) == POSITION_TYPE_BUY ? "BUY" : "SELL") + "\",\n";
            positions_json += "    \"volume\": " + DoubleToString(PositionGetDouble(POSITION_VOLUME), 2) + ",\n";
            positions_json += "    \"price\": " + DoubleToString(PositionGetDouble(POSITION_PRICE_OPEN), 5) + ",\n";
            positions_json += "    \"current_price\": " + DoubleToString(PositionGetDouble(POSITION_PRICE_CURRENT), 5) + ",\n";
            positions_json += "    \"sl\": " + DoubleToString(PositionGetDouble(POSITION_SL), 5) + ",\n";
            positions_json += "    \"tp\": " + DoubleToString(PositionGetDouble(POSITION_TP), 5) + ",\n";
            positions_json += "    \"profit\": " + DoubleToString(PositionGetDouble(POSITION_PROFIT), 2) + ",\n";
            positions_json += "    \"swap\": " + DoubleToString(PositionGetDouble(POSITION_SWAP), 2) + ",\n";
            positions_json += "    \"commission\": " + DoubleToString(PositionGetDouble(POSITION_COMMISSION), 2) + ",\n";
            positions_json += "    \"magic\": " + IntegerToString(PositionGetInteger(POSITION_MAGIC)) + ",\n";
            positions_json += "    \"comment\": \"" + PositionGetString(POSITION_COMMENT) + "\",\n";
            positions_json += "    \"time\": \"" + TimeToString(PositionGetInteger(POSITION_TIME), TIME_DATE|TIME_SECONDS) + "\"\n";
            positions_json += "  }";
        }
    }

    positions_json += "\n]\n";

    string positions_file = "shared_data\\positions.json";
    int file_handle = FileOpen(positions_file, FILE_WRITE|FILE_TXT|FILE_ANSI|FILE_COMMON);
    if(file_handle != INVALID_HANDLE)
    {
        FileWriteString(file_handle, positions_json);
        FileClose(file_handle);
        Print("포지션 정보 저장됨: ", positions_file);
    }
    else
    {
        Print("포지션 정보 저장 실패: ", positions_file, ", 오류: ", GetLastError());
    }
}

//+------------------------------------------------------------------+
//| 심볼 가격 정보 업데이트                                          |
//+------------------------------------------------------------------+
void UpdateSymbolPrices()
{
    string symbols[] = {"EURUSD+", "USOUSD", "GBPUSD+", "USDJPY+", "XAUUSD+"};
    string displayNames[] = {"EURUSD", "USOUSD", "GBPUSD", "USDJPY", "XAUUSD"};

    string prices_json = "{\n";
    prices_json += "  \"timestamp\": \"" + TimeToString(TimeCurrent(), TIME_DATE|TIME_SECONDS) + "\",\n";
    prices_json += "  \"prices\": {\n";

    int validSymbolCount = 0;

    for(int i = 0; i < ArraySize(symbols); i++)
    {
        string symbol = symbols[i];
        string displayName = displayNames[i];

        if(!SymbolSelect(symbol, true))
        {
            Print("심볼을 찾을 수 없음: ", symbol);
            continue;
        }

        double bid = SymbolInfoDouble(symbol, SYMBOL_BID);
        double ask = SymbolInfoDouble(symbol, SYMBOL_ASK);
        double last = SymbolInfoDouble(symbol, SYMBOL_LAST);

        if(last == 0) last = bid;

        double close_prev[];
        double high_day[];
        double low_day[];
        double open_day[];
        
        if(CopyClose(symbol, PERIOD_D1, 1, 1, close_prev) <= 0 ||
           CopyHigh(symbol, PERIOD_D1, 0, 1, high_day) <= 0 ||
           CopyLow(symbol, PERIOD_D1, 0, 1, low_day) <= 0 ||
           CopyOpen(symbol, PERIOD_D1, 0, 1, open_day) <= 0)
        {
        Print("가격 데이터 가져오기 실패: ", symbol, ", 오류: ", GetLastError());
        continue;
    }

        double change = 0;
        double change_percent = 0;

        if(close_prev[0] > 0)
        {
            change = last - close_prev[0];
            change_percent = (change / close_prev[0]) * 100;
        }

        double spread = ask - bid;
        long volume = SymbolInfoInteger(symbol, SYMBOL_VOLUME);

        if(validSymbolCount > 0) prices_json += ",\n";

        prices_json += "    \"" + displayName + "\": {\n";
        prices_json += "      \"bid\": " + DoubleToString(bid, 5) + ",\n";
        prices_json += "      \"ask\": " + DoubleToString(ask, 5) + ",\n";
        prices_json += "      \"last\": " + DoubleToString(last, 5) + ",\n";
        prices_json += "      \"spread\": " + DoubleToString(spread, 5) + ",\n";
        prices_json += "      \"change\": " + DoubleToString(change, 5) + ",\n";
        prices_json += "      \"change_percent\": " + DoubleToString(change_percent, 2) + ",\n";
        prices_json += "      \"volume\": " + IntegerToString(volume) + ",\n";
        prices_json += "      \"high_day\": " + DoubleToString(high_day[0], 5) + ",\n";
        prices_json += "      \"low_day\": " + DoubleToString(low_day[0], 5) + ",\n";
        prices_json += "      \"open_day\": " + DoubleToString(open_day[0], 5) + ",\n";
        prices_json += "      \"close_prev\": " + DoubleToString(close_prev[0], 5) + ",\n";
        prices_json += "      \"time\": \"" + TimeToString(SymbolInfoInteger(symbol, SYMBOL_TIME), TIME_DATE|TIME_SECONDS) + "\"\n";
        prices_json += "    }";

        validSymbolCount++;
    }

    prices_json += "\n  }\n";
    prices_json += "}\n";

    string prices_file = "symbol_prices.json";
    int file_handle = FileOpen(prices_file, FILE_WRITE|FILE_TXT|FILE_ANSI|FILE_COMMON);
    if(file_handle != INVALID_HANDLE)
    {
        FileWriteString(file_handle, prices_json);
        FileClose(file_handle);
        Print("심볼 가격 정보 저장됨: ", prices_file);
    }
    else
    {
        Print("심볼 가격 파일 저장 실패: ", prices_file, ", 오류: ", GetLastError());
    }
}

//+------------------------------------------------------------------+
//| 계좌 정보 업데이트                                               |
//+------------------------------------------------------------------+
void UpdateAccountInfo()
{
    double balance = AccountInfoDouble(ACCOUNT_BALANCE);
    double equity = AccountInfoDouble(ACCOUNT_EQUITY);
    double margin = AccountInfoDouble(ACCOUNT_MARGIN);
    double free_margin = AccountInfoDouble(ACCOUNT_MARGIN_FREE);
    double profit = AccountInfoDouble(ACCOUNT_PROFIT);
    int total_positions = PositionsTotal();

    double margin_level = 0;
    if(margin > 0)
        margin_level = (equity / margin) * 100;

    string response_json = "{\n";
    response_json += "  \"success\": true,\n";
    response_json += "  \"login\": \"" + IntegerToString(AccountInfoInteger(ACCOUNT_LOGIN)) + "\",\n";
    response_json += "  \"server\": \"" + server + "\",\n";
    response_json += "  \"balance\": " + DoubleToString(balance, 2) + ",\n";
    response_json += "  \"equity\": " + DoubleToString(equity, 2) + ",\n";
    response_json += "  \"margin\": " + DoubleToString(margin, 2) + ",\n";
    response_json += "  \"free_margin\": " + DoubleToString(free_margin, 2) + ",\n";
    response_json += "  \"margin_level\": " + DoubleToString(margin_level, 2) + ",\n";
    response_json += "  \"profit\": " + DoubleToString(profit, 2) + ",\n";
    response_json += "  \"open_positions\": " + IntegerToString(total_positions) + ",\n";
    response_json += "  \"currency\": \"" + AccountInfoString(ACCOUNT_CURRENCY) + "\",\n";
    response_json += "  \"connected\": true,\n";
    response_json += "  \"message\": \"" + server + " 연결 성공 - 실시간 데이터 수신 중\"\n";
    response_json += "}\n";

    SaveConnectionResponse(response_json);
}

//+------------------------------------------------------------------+
//| 거래 내역 업데이트                                               |
//+------------------------------------------------------------------+
//---
