use base64::{Engine as _, engine::general_purpose};

pub fn encode_text(text: &str, url_safe: bool) -> String {
    if url_safe {
        general_purpose::URL_SAFE.encode(text.as_bytes())
    } else {
        general_purpose::STANDARD.encode(text.as_bytes())
    }
}

pub fn decode_text(encoded: &str, url_safe: bool) -> Result<String, String> {
    let bytes = if url_safe {
        general_purpose::URL_SAFE.decode(encoded)
    } else {
        general_purpose::STANDARD.decode(encoded)
    };
    
    match bytes {
        Ok(b) => String::from_utf8(b)
            .map_err(|e| format!("Invalid UTF-8 sequence: {}", e)),
        Err(e) => Err(format!("Base64 decode error: {}", e)),
    }
}

pub fn encode_file(bytes: &[u8], url_safe: bool) -> String {
    if url_safe {
        general_purpose::URL_SAFE.encode(bytes)
    } else {
        general_purpose::STANDARD.encode(bytes)
    }
}

pub fn decode_to_bytes(encoded: &str, url_safe: bool) -> Result<Vec<u8>, String> {
    if url_safe {
        general_purpose::URL_SAFE.decode(encoded)
    } else {
        general_purpose::STANDARD.decode(encoded)
    }
    .map_err(|e| format!("Base64 decode error: {}", e))
}
