use time::{Date, Duration, Month, OffsetDateTime, Weekday};

use super::{NormalizedSymbol, TencentMarket, exchange_offset};
use crate::StockConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuoteWindow {
    Trading {
        since: OffsetDateTime,
    },
    Closed {
        last_close: Option<OffsetDateTime>,
        next_open: OffsetDateTime,
    },
}

/// Find the union of watched markets' quote windows in exchange time (UTC+8).
/// An unrecognised symbol does not justify suppressing live requests.
pub(crate) fn quote_window(stocks: &[StockConfig], now: OffsetDateTime) -> Option<QuoteWindow> {
    let mut markets = Vec::new();
    for stock in stocks {
        let market = NormalizedSymbol::parse(&stock.symbol).ok()?.market;
        if !markets.contains(&market) {
            markets.push(market);
        }
    }
    let today = now.to_offset(exchange_offset()).date();
    let windows_on = |date| {
        markets
            .iter()
            .flat_map(move |&market| quote_windows(market, date))
    };

    if let Some(since) = windows_on(today)
        .filter_map(|(start, end)| (start <= now && now < end).then_some(start))
        .min()
    {
        return Some(QuoteWindow::Trading { since });
    }

    // Two weeks covers all supplied holiday blocks. Beyond it, fall back to
    // ordinary polling rather than risking an indefinite pause.
    let last_close = (0..=14).find_map(|days| {
        windows_on(today.checked_sub(Duration::days(days))?)
            .filter_map(|(_, end)| (end <= now).then_some(end))
            .max()
    });
    let next_open = (0..=14).find_map(|days| {
        windows_on(today.checked_add(Duration::days(days))?)
            .filter_map(|(start, _)| (start > now).then_some(start))
            .min()
    })?;
    Some(QuoteWindow::Closed {
        last_close,
        next_open,
    })
}

fn quote_windows(
    market: TencentMarket,
    date: Date,
) -> impl Iterator<Item = (OffsetDateTime, OffsetDateTime)> {
    let day = trading_day(market, date);
    let midnight = date.midnight().assume_offset(exchange_offset());
    market
        .trading_sessions()
        .into_iter()
        .enumerate()
        .filter_map(move |(index, (open, close))| {
            if day == TradingDay::Closed || (day == TradingDay::Half && index == 1) {
                return None;
            }
            // For HK equities the closing auction can extend beyond the
            // continuous session, including on a half-day.
            let closing_auction =
                market == TencentMarket::HongKong && (index == 1 || day == TradingDay::Half);
            let close = if closing_auction { close + 10 } else { close };
            Some((
                midnight.checked_add(Duration::minutes(i64::from(open)))?,
                midnight.checked_add(Duration::minutes(i64::from(close)))?,
            ))
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TradingDay {
    Full,
    Half,
    Closed,
}

fn trading_day(market: TencentMarket, date: Date) -> TradingDay {
    use Month::*;
    if matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday) {
        return TradingDay::Closed;
    }
    let on = (date.year(), date.month(), date.day());
    if market != TencentMarket::HongKong {
        // SSE, SZSE and BSE align for this published calendar. Unknown years
        // intentionally retain ordinary weekday hours rather than guess dates.
        // https://www.sse.com.cn/disclosure/dealinstruc/closed/
        // https://investor.szse.cn/English/services/trading/calendar/index.html
        // https://www.bse.cn/important_news/200027428.html
        return if matches!(
            on,
            (2026, January, 1..=3)
                | (2026, February, 15..=23)
                | (2026, April, 4..=6)
                | (2026, May, 1..=5)
                | (2026, June, 19..=21)
                | (2026, September, 25..=27)
                | (2026, October, 1..=7)
        ) {
            TradingDay::Closed
        } else {
            TradingDay::Full
        };
    }

    // HKEX securities-market calendars: CT/075/25 and CT/077/26.
    match on {
        (2026, January | May | July | October, 1)
        | (2026, February, 17..=19)
        | (2026, April, 3 | 6 | 7)
        | (2026, May | December, 25)
        | (2026, June | October, 19)
        | (2027, January | July | October, 1)
        | (2027, February | October, 8)
        | (2027, February | June, 9)
        | (2027, March, 26 | 29)
        | (2027, April, 5)
        | (2027, May, 13)
        | (2027, September, 16)
        | (2027, December, 27) => TradingDay::Closed,
        (2026, February, 16) | (2027, February, 5) | (2026 | 2027, December, 24 | 31) => {
            TradingDay::Half
        }
        _ => TradingDay::Full,
    }
}
