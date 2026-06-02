use chrono::{DateTime, Utc, Local, TimeZone};
use serde_json::json;

pub fn get_current_timestamp() -> serde_json::Value {
    let now = Utc::now();
    let local = Local::now();
    
    json!({
        "unix_seconds": now.timestamp(),
        "unix_milliseconds": now.timestamp_millis(),
        "unix_microseconds": now.timestamp_micros(),
        "iso_8601": now.to_rfc3339(),
        "utc_datetime": now.to_rfc2822(),
        "local_datetime": local.to_rfc2822(),
        "date": now.format("%Y-%m-%d").to_string(),
        "time": now.format("%H:%M:%S").to_string()
    })
}

pub fn convert_timestamp(timestamp: i64, from_unit: &str) -> serde_json::Value {
    let seconds = match from_unit {
        "seconds" => timestamp,
        "milliseconds" => timestamp / 1000,
        "microseconds" => timestamp / 1_000_000,
        "nanoseconds" => timestamp / 1_000_000_000,
        _ => timestamp,
    };
    
    let datetime = Utc.timestamp_opt(seconds, 0);
    
    match datetime {
        chrono::LocalResult::Single(dt) => {
            let local = Local.timestamp_opt(seconds, 0).unwrap();
            
            json!({
                "unix_seconds": seconds,
                "unix_milliseconds": seconds * 1000,
                "unix_microseconds": seconds * 1_000_000,
                "iso_8601": dt.to_rfc3339(),
                "utc_datetime": dt.to_rfc2822(),
                "local_datetime": local.to_rfc2822(),
                "date": dt.format("%Y-%m-%d").to_string(),
                "time": dt.format("%H:%M:%S").to_string(),
                "year": dt.year(),
                "month": dt.month(),
                "day": dt.day(),
                "hour": dt.hour(),
                "minute": dt.minute(),
                "second": dt.second(),
                "weekday": dt.weekday().to_string()
            })
        }
        _ => json!({"error": "Invalid timestamp"})
    }
}

pub fn parse_date_string(date_str: &str, format: &str) -> Result<serde_json::Value, String> {
    let datetime = if format == "auto" {
        DateTime::parse_from_rfc3339(date_str)
            .map(|dt| dt.with_timezone(&Utc))
            .or_else(|_| DateTime::parse_from_rfc2822(date_str).map(|dt| dt.with_timezone(&Utc)))
            .or_else(|_| {
                Utc.datetime_from_str(date_str, "%Y-%m-%d %H:%M:%S")
            })
    } else {
        Utc.datetime_from_str(date_str, format)
    };
    
    match datetime {
        Ok(dt) => Ok(convert_timestamp(dt.timestamp(), "seconds")),
        Err(e) => Err(format!("Parse error: {}", e))
    }
}

pub fn get_timezones() -> Vec<serde_json::Value> {
    vec![
        json!({"name": "UTC", "offset": "+00:00"}),
        json!({"name": "Asia/Shanghai", "offset": "+08:00"}),
        json!({"name": "Asia/Tokyo", "offset": "+09:00"}),
        json!({"name": "Asia/Dubai", "offset": "+04:00"}),
        json!({"name": "Europe/London", "offset": "+00:00/+01:00"}),
        json!({"name": "Europe/Paris", "offset": "+01:00/+02:00"}),
        json!({"name": "America/New_York", "offset": "-05:00/-04:00"}),
        json!({"name": "America/Los_Angeles", "offset": "-08:00/-07:00"}),
        json!({"name": "Australia/Sydney", "offset": "+10:00/+11:00"}),
    ]
}
