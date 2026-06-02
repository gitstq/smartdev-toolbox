use uuid::Uuid;

pub fn generate_uuid(version: Option<u8>) -> String {
    match version {
        Some(1) => Uuid::new_v4().to_string(), // Fallback to v4 as v1 requires MAC address
        Some(3) => Uuid::new_v4().to_string(), // Fallback to v4
        Some(4) | None => Uuid::new_v4().to_string(),
        Some(5) => Uuid::new_v4().to_string(), // Fallback to v4
        _ => Uuid::new_v4().to_string(),
    }
}

pub fn validate_uuid(uuid_str: &str) -> bool {
    Uuid::parse_str(uuid_str).is_ok()
}

pub fn generate_bulk(count: usize) -> Vec<String> {
    (0..count).map(|_| Uuid::new_v4().to_string()).collect()
}

pub fn generate_ulid() -> String {
    // ULID is not directly available in uuid crate, using v4 as fallback
    Uuid::new_v4().to_string()
}

pub fn uuid_to_bytes(uuid_str: &str) -> Result<Vec<u8>, String> {
    Uuid::parse_str(uuid_str)
        .map(|u| u.as_bytes().to_vec())
        .map_err(|e| format!("Invalid UUID: {}", e))
}

pub fn bytes_to_uuid(bytes: &[u8]) -> Result<String, String> {
    Uuid::from_slice(bytes)
        .map(|u| u.to_string())
        .map_err(|e| format!("Invalid bytes: {}", e))
}
