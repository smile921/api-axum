-- 融资融券每日余额表
CREATE TABLE IF NOT EXISTS margin_trading_day (
                                                  id                      INTEGER PRIMARY KEY AUTOINCREMENT,
                                                  trade_date              TEXT    NOT NULL,   -- 交易日期 yyyyMMdd
                                                  margin_buy_balance      INTEGER NOT NULL,   -- 融资余额（万元）
                                                  short_sell_balance      INTEGER NOT NULL,   -- 融券余额（万元）
                                                  short_sell_volume       INTEGER NOT NULL,   -- 融券余量（万股）
                                                  margin_buy_amount       INTEGER NOT NULL,   -- 融资买入额（万元）
                                                  margin_repay_amount     INTEGER NOT NULL,   -- 融资偿还额（万元）
                                                  total_balance           INTEGER NOT NULL,   -- 融资融券余额（万元）
                                                  short_sell_qty          INTEGER NOT NULL,   -- 融券卖出量（万股）

                                                  UNIQUE(trade_date)                          -- 每天一条，防重复
    );

-- 常用查询：按日期范围拉取
CREATE INDEX IF NOT EXISTS idx_margin_trading_day_date
    ON margin_trading_day(trade_date);
