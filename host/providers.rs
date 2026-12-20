use super::*;
use chrono::{DateTime, Utc};
use reqwest::blocking::{Client, RequestBuilder};
use std::io::Read;

pub const BASE: &str = "quote SYMBOL | price_history SYMBOL RANGE (Yahoo adjusted daily closes, RANGE one of 1mo 3mo 6mo 1y 2y 5y)";
pub const PREMIUM: &str = "Tauric: profile SYMBOL | estimates SYMBOL | statements SYMBOL | filings SYMBOL | ownership SYMBOL | corporate_actions SYMBOL | technicals SYMBOL | calendar SYMBOL | news SEARCH TERMS | article ID | macro_series KEY | series SEARCH TERMS | markets AREA (AREA one of summary sectors yield-curve credit macro cross-asset)";
pub const SAMPLE: &str = "price_history DEMO 1mo (synthetic)";
pub const QUESTION: &str = "How did DEMO perform and how large was its drawdown?";

fn read(request: RequestBuilder) -> Res<Value> {
    let response = request.send()?.error_for_status()?;
    let mut bytes = Vec::new();
    response.take(4_000_001).read_to_end(&mut bytes)?;
    if bytes.len() > 4_000_000 {
        return Err("response too large".into());
    }
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn model(client: &Client, role: &str, prompt: &str) -> Res<String> {
    let (system, user) = prompt.split_once("\n---TASK---\n").ok_or("missing task")?;
    let default = env::var("TA_MODEL")?;
    let model = if role == "lead" {
        default
    } else {
        env::var("TA_QUICK_MODEL").unwrap_or(default)
    };
    let (result, path) = if env::var("TA_PROVIDER").as_deref() == Ok("anthropic") {
        (read(client.post("https://api.anthropic.com/v1/messages")
        .header("x-api-key",env::var("ANTHROPIC_API_KEY")?).header("anthropic-version","2023-06-01")
        .json(&json!({"model":model,"max_tokens":4096,"system":system,"messages":[{"role":"user","content":user}]})))?,
        "/content/0/text")
    } else {
        let base = env::var("TA_BASE_URL").unwrap_or_else(|_| "https://api.openai.com/v1".into());
        let mut req = client.post(format!("{}/chat/completions", base.trim_end_matches('/')));
        // A custom endpoint never inherits credentials for OpenAI.
        if env::var("TA_BASE_URL").is_ok() {
            if let Ok(key) = env::var("TA_API_KEY") {
                req = req.bearer_auth(key);
            }
        } else {
            req = req.bearer_auth(env::var("OPENAI_API_KEY")?);
        }
        (read(req.json(&json!({"model":model,"messages":[{"role":"system","content":system},{"role":"user","content":user}]})))?,
         "/choices/0/message/content")
    };
    Ok(result
        .pointer(path)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or("empty model reply")?
        .into())
}

fn token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-^_=".contains(&b))
}

fn bars(result: &Value) -> Res<String> {
    let dates = result["timestamp"].as_array().ok_or("missing dates")?;
    let closes = result
        .pointer("/indicators/adjclose/0/adjclose")
        .and_then(Value::as_array)
        .ok_or("no adjusted closes")?;
    if dates.len() != closes.len() {
        return Err("inconsistent price history".into());
    }
    let mut rows = Vec::new();
    let offset = result["meta"]["gmtoffset"].as_i64().unwrap_or(0);
    for (date, price) in dates.iter().zip(closes) {
        if let Some(p) = price.as_f64().filter(|x| *x > 0.0) {
            let t = date
                .as_i64()
                .and_then(|x| x.checked_add(offset))
                .and_then(|x| DateTime::from_timestamp(x, 0))
                .ok_or("invalid timestamp")?;
            rows.push(format!("{}={p}", t.date_naive()));
        }
    }
    if rows.is_empty() {
        return Err("empty history".into());
    }
    Ok(rows.join(" "))
}

pub fn data(client: &Client, query: &str) -> Res<String> {
    let (name, arg) = query.split_once(' ').ok_or("expected tool and arguments")?;
    if query.len() > 256 {
        return Err("arguments too long".into());
    }
    if matches!(name, "quote" | "price_history") {
        let (symbol, range) = if name == "quote" {
            (arg, "5d")
        } else {
            let (symbol, range) = arg.split_once(' ').ok_or("expected symbol and range")?;
            if !matches!(range, "1mo" | "3mo" | "6mo" | "1y" | "2y" | "5y") {
                return Err("invalid range".into());
            }
            (symbol, range)
        };
        if !token(symbol) {
            return Err("invalid symbol".into());
        }
        let result = read(
            client
                .get(format!(
                    "https://query1.finance.yahoo.com/v8/finance/chart/{symbol}"
                ))
                .query(&[
                    ("range", range),
                    ("interval", "1d"),
                    ("includeAdjustedClose", "true"),
                ]),
        )?;
        let item = &result["chart"]["result"][0];
        if name == "price_history" {
            return bars(item);
        }
        let meta = &item["meta"];
        if !meta["regularMarketPrice"].is_number() {
            return Err("no quote".into());
        }
        return Ok(meta.to_string());
    }
    if !matches!(name, "news" | "series") && !token(arg) {
        return Err("invalid argument".into());
    }
    let mut params = Vec::new();
    let path = match name {
        "news" | "series" => {
            params.extend([("q", arg), ("limit", "8")]);
            if name == "news" {
                "news/search".to_string()
            } else {
                "series".to_string()
            }
        }
        "article" => format!("news/{arg}"),
        "macro_series" => {
            params.push(("limit", "30"));
            format!("series/{arg}/observations")
        }
        "markets" => format!(
            "markets/{}",
            match arg {
                "summary" => "equity/summary",
                "sectors" => "equity/sectors",
                "yield-curve" => "rates/yield-curve",
                "credit" => "credit/spreads",
                "macro" => "macro/snapshot",
                "cross-asset" => "cross-asset",
                _ => return Err("unknown market".into()),
            }
        ),
        _ => {
            let suffix = match name {
                "profile" | "filings" | "technicals" | "calendar" => name,
                "estimates" => "analyst",
                "statements" => "financials",
                "ownership" => "institutional-holders",
                "corporate_actions" => "corporate-actions",
                _ => return Err("unknown data tool".into()),
            };
            format!("securities/{arg}/{suffix}")
        }
    };
    let key = env::var("TAURIC_API_KEY").map_err(|_| "Tauric data unavailable")?;
    let text = read(
        client
            .get(format!("https://api.tauric.ai/v1/{path}"))
            .bearer_auth(key)
            .query(&params),
    )?
    .to_string();
    if text.len() > 24000 {
        Ok(format!(
            "{} [truncated]",
            text.chars().take(22000).collect::<String>()
        ))
    } else {
        Ok(text)
    }
}

pub fn provenance(label: &str, demo: bool) -> String {
    let vendor = match label
        .split_ascii_whitespace()
        .take(2)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["DATA", _] if demo => "synthetic fixture",
        ["DATA", "quote" | "price_history"] => "Yahoo Finance",
        ["DATA", _] => "Tauric",
        _ => return format!("{label} (computed)"),
    };
    if demo {
        format!("{label} ({vendor})")
    } else {
        format!("{label} ({vendor}, retrieved {})", Utc::now().date_naive())
    }
}

#[test]
fn history_skips_gaps() {
    let input =
        json!({"timestamp":[0,86400,172800],"indicators":{"adjclose":[{"adjclose":[1,null,2]}]}});
    assert_eq!(bars(&input).unwrap(), "1970-01-01=1 1970-01-03=2");
    assert!(!token("../other"));
}
