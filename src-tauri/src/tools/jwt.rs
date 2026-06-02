use serde_json::{Value, json};
use base64::{Engine as _, engine::general_purpose};

pub fn decode_jwt(token: &str) -> Result<Value, String> {
    let parts: Vec<&str> = token.split('.').collect();
    
    if parts.len() != 3 {
        return Err("Invalid JWT format: expected 3 parts".to_string());
    }
    
    // Decode header
    let header = decode_base64_url(parts[0])?;
    let header_json: Value = serde_json::from_str(&header)
        .map_err(|e| format!("Invalid header JSON: {}", e))?;
    
    // Decode payload
    let payload = decode_base64_url(parts[1])?;
    let payload_json: Value = serde_json::from_str(&payload)
        .map_err(|e| format!("Invalid payload JSON: {}", e))?;
    
    // Decode signature (as hex)
    let signature = general_purpose::URL_SAFE_NO_PAD.decode(parts[2])
        .or_else(|_| general_purpose::STANDARD.decode(parts[2]))
        .map_err(|e| format!("Invalid signature: {}", e))?;
    
    Ok(json!({
        "header": header_json,
        "payload": payload_json,
        "signature": hex::encode(signature)
    }))
}

pub fn validate_jwt(token: &str, _secret: Option<String>) -> Result<bool, String> {
    let parts: Vec<&str> = token.split('.').collect();
    
    if parts.len() != 3 {
        return Ok(false);
    }
    
    // Check if payload is valid JSON
    let payload = decode_base64_url(parts[1])?;
    let payload_json: Value = serde_json::from_str(&payload)
        .map_err(|_| return Ok(false))?;
    
    // Check expiration
    if let Some(exp) = payload_json.get("exp").and_then(|v| v.as_i64()) {
        let now = chrono::Utc::now().timestamp();
        if exp < now {
            return Ok(false); // Token expired
        }
    }
    
    // Note: Full signature validation requires the secret key and algorithm
    // This is a basic structure validation
    Ok(true)
}

fn decode_base64_url(input: &str) -> Result<String, String> {
    // Add padding if necessary
    let padding = 4 - (input.len() % 4);
    let padded = if padding != 4 {
        format!("{}{}", input, "=".repeat(padding))
    } else {
        input.to_string()
    };
    
    let bytes = general_purpose::URL_SAFE.decode(&padded)
        .or_else(|_| general_purpose::STANDARD.decode(&padded))
        .map_err(|e| format!("Base64 decode error: {}", e))?;
    
    String::from_utf8(bytes)
        .map_err(|e| format!("UTF-8 decode error: {}", e))
}

pub fn get_jwt_info(token: &str) -> Result<Value, String> {
    let decoded = decode_jwt(token)?;
    let payload = decoded.get("payload").ok_or("Missing payload")?;
    
    let issuer = payload.get("iss").and_then(|v| v.as_str());
    let subject = payload.get("sub").and_then(|v| v.as_str());
    let audience = payload.get("aud").cloned();
    let expiration = payload.get("exp").and_then(|v| v.as_i64());
    let issued_at = payload.get("iat").and_then(|v| v.as_i64());
    
    Ok(json!({
        "issuer": issuer,
        "subject": subject,
        "audience": audience,
        "expiration": expiration,
        "issued_at": issued_at,
        "algorithm": decoded.get("header").and_then(|h| h.get("alg")).cloned()
    }))
}
