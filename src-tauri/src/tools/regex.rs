use regex::Regex;
use serde_json::json;

pub fn test_regex(pattern: &str, text: &str) -> Result<Vec<serde_json::Value>, String> {
    let regex = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    let mut matches = Vec::new();
    
    for (i, mat) in regex.find_iter(text).enumerate() {
        let groups: Vec<serde_json::Value> = regex
            .captures_iter(&text[mat.start()..mat.end()])
            .next()
            .map(|caps| {
                caps.iter()
                    .enumerate()
                    .map(|(j, m)| {
                        json!({
                            "group_index": j,
                            "match": m.map(|m| m.as_str().to_string()),
                            "start": m.map(|m| mat.start() + m.start()),
                            "end": m.map(|m| mat.start() + m.end())
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        
        matches.push(json!({
            "match_index": i,
            "full_match": mat.as_str(),
            "start": mat.start(),
            "end": mat.end(),
            "groups": groups
        }));
    }
    
    Ok(matches)
}

pub fn replace_regex(pattern: &str, text: &str, replacement: &str) -> Result<String, String> {
    let regex = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    Ok(regex.replace_all(text, replacement).to_string())
}

pub fn split_regex(pattern: &str, text: &str) -> Result<Vec<String>, String> {
    let regex = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    Ok(regex.split(text).map(|s| s.to_string()).collect())
}

pub fn get_common_patterns() -> Vec<serde_json::Value> {
    vec![
        json!({"name": "Email", "pattern": r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$", "description": "Match email addresses"}),
        json!({"name": "URL", "pattern": r"https?://(?:[-\w.])+(?:[:\d]+)?(?:/(?:[\w/_.])*(?:\?(?:[\w&=%.])*)?(?:#(?:[\w.])*)?)?", "description": "Match HTTP/HTTPS URLs"}),
        json!({"name": "IPv4", "pattern": r"^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$", "description": "Match IPv4 addresses"}),
        json!({"name": "Phone (US)", "pattern": r"^\(?([0-9]{3})\)?[-.\s]?([0-9]{3})[-.\s]?([0-9]{4})$", "description": "Match US phone numbers"}),
        json!({"name": "Credit Card", "pattern": r"^(?:4[0-9]{12}(?:[0-9]{3})?|5[1-5][0-9]{14}|3[47][0-9]{13}|3(?:0[0-5]|[68][0-9])[0-9]{11}|6(?:011|5[0-9]{2})[0-9]{12})$", "description": "Match credit card numbers"}),
        json!({"name": "Hex Color", "pattern": r"^#(?:[0-9a-fA-F]{3}){1,2}$", "description": "Match hex color codes"}),
        json!({"name": "UUID", "pattern": r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$", "description": "Match UUIDs"}),
        json!({"name": "Date (YYYY-MM-DD)", "pattern": r"^\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01])$", "description": "Match dates in YYYY-MM-DD format"}),
    ]
}

pub fn escape_regex(text: &str) -> String {
    regex::escape(text)
}
