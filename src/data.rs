use yahoo_finance_api as yahoo;
use tokio_test;
pub struct ChartData {
    pub data: Vec<(f64, f64)>,
    pub intervals: [f64; 5]
}
pub fn chart_making(ticker: &str, resolution: &str, interval: &str) -> ChartData {
    let ticker = "AAPL";
    let resolution = "1d";
    let interval = "1mo";
    let provider = yahoo::YahooConnector::new().unwrap();
    let response = tokio_test::block_on(provider.get_quote_range(ticker, resolution, interval)).unwrap();
    let quotes = response.quotes().unwrap();
    println!("{:?}", quotes);
    let mut data = vec![];
    let mut highest_close: f64 = 0.0;
    let mut lowest_close: f64 = 0.0;
    for quote in quotes {
        let timestamp: f64 = quote.timestamp as f64;
        let close = quote.close;
        if close > highest_close {
            highest_close = close
        }
        else if close < lowest_close {
            lowest_close = close
        }
        data.push((timestamp, close));
    }
    let increments = (highest_close - lowest_close).round() / 5.0;
    let intervals = [lowest_close + increments, lowest_close + increments * 2.0, lowest_close + increments * 3.0, lowest_close + increments * 4.0, lowest_close + increments * 5.0];
    let stuff = ChartData {
        data: data,
        intervals: intervals
    };
    stuff
}

