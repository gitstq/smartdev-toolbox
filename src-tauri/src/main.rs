// Prevents additional console window on Windows in release mode
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tools;

use tauri::{Manager, Window};
use tools::*;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // JSON Tools
            json_format,
            json_minify,
            json_validate,
            json_to_yaml,
            
            // Base64 Tools
            base64_encode,
            base64_decode,
            
            // Hash Tools
            hash_md5,
            hash_sha256,
            hash_sha512,
            
            // UUID Tools
            uuid_generate,
            uuid_validate,
            
            // Password Tools
            password_generate,
            password_check_strength,
            
            // JWT Tools
            jwt_decode,
            jwt_validate,
            
            // Timestamp Tools
            timestamp_now,
            timestamp_convert,
            
            // Color Tools
            color_convert,
            color_generate_palette,
            
            // Regex Tools
            regex_test,
            regex_replace,
            
            // Text Tools
            text_case_convert,
            text_escape,
            text_unescape,
            text_count,
            
            // Number Tools
            number_convert_base,
            number_format,
            
            // QR Code Tools
            qrcode_generate,
            
            // Clipboard
            copy_to_clipboard,
            
            // AI Features
            ai_explain_code,
            ai_generate_json,
            ai_format_sql,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// JSON Tools
#[tauri::command]
fn json_format(json_str: String, indent: Option<String>) -> Result<String, String> {
    tools::json::format_json(&json_str, indent)
}

#[tauri::command]
fn json_minify(json_str: String) -> Result<String, String> {
    tools::json::minify_json(&json_str)
}

#[tauri::command]
fn json_validate(json_str: String) -> Result<bool, String> {
    tools::json::validate_json(&json_str)
}

#[tauri::command]
fn json_to_yaml(json_str: String) -> Result<String, String> {
    tools::json::json_to_yaml(&json_str)
}

// Base64 Tools
#[tauri::command]
fn base64_encode(text: String, url_safe: Option<bool>) -> String {
    tools::base64::encode_text(&text, url_safe.unwrap_or(false))
}

#[tauri::command]
fn base64_decode(encoded: String, url_safe: Option<bool>) -> Result<String, String> {
    tools::base64::decode_text(&encoded, url_safe.unwrap_or(false))
}

// Hash Tools
#[tauri::command]
fn hash_md5(text: String) -> String {
    tools::hash::calculate_md5(&text)
}

#[tauri::command]
fn hash_sha256(text: String) -> String {
    tools::hash::calculate_sha256(&text)
}

#[tauri::command]
fn hash_sha512(text: String) -> String {
    tools::hash::calculate_sha512(&text)
}

// UUID Tools
#[tauri::command]
fn uuid_generate(version: Option<u8>) -> String {
    tools::uuid::generate_uuid(version)
}

#[tauri::command]
fn uuid_validate(uuid_str: String) -> bool {
    tools::uuid::validate_uuid(&uuid_str)
}

// Password Tools
#[tauri::command]
fn password_generate(length: Option<usize>, options: Option<serde_json::Value>) -> String {
    tools::password::generate_password(length, options)
}

#[tauri::command]
fn password_check_strength(password: String) -> serde_json::Value {
    tools::password::check_strength(&password)
}

// JWT Tools
#[tauri::command]
fn jwt_decode(token: String) -> Result<serde_json::Value, String> {
    tools::jwt::decode_jwt(&token)
}

#[tauri::command]
fn jwt_validate(token: String, secret: Option<String>) -> Result<bool, String> {
    tools::jwt::validate_jwt(&token, secret)
}

// Timestamp Tools
#[tauri::command]
fn timestamp_now() -> serde_json::Value {
    tools::timestamp::get_current_timestamp()
}

#[tauri::command]
fn timestamp_convert(timestamp: i64, from_unit: String) -> serde_json::Value {
    tools::timestamp::convert_timestamp(timestamp, &from_unit)
}

// Color Tools
#[tauri::command]
fn color_convert(color: String, from_format: String, to_format: String) -> Result<String, String> {
    tools::color::convert_color(&color, &from_format, &to_format)
}

#[tauri::command]
fn color_generate_palette(base_color: String, palette_type: String) -> Vec<String> {
    tools::color::generate_palette(&base_color, &palette_type)
}

// Regex Tools
#[tauri::command]
fn regex_test(pattern: String, text: String) -> Result<Vec<serde_json::Value>, String> {
    tools::regex::test_regex(&pattern, &text)
}

#[tauri::command]
fn regex_replace(pattern: String, text: String, replacement: String) -> Result<String, String> {
    tools::regex::replace_regex(&pattern, &text, &replacement)
}

// Text Tools
#[tauri::command]
fn text_case_convert(text: String, target_case: String) -> String {
    tools::text::convert_case(&text, &target_case)
}

#[tauri::command]
fn text_escape(text: String, format: String) -> String {
    tools::text::escape_text(&text, &format)
}

#[tauri::command]
fn text_unescape(text: String, format: String) -> Result<String, String> {
    tools::text::unescape_text(&text, &format)
}

#[tauri::command]
fn text_count(text: String) -> serde_json::Value {
    tools::text::count_stats(&text)
}

// Number Tools
#[tauri::command]
fn number_convert_base(number: String, from_base: u32, to_base: u32) -> Result<String, String> {
    tools::number::convert_base(&number, from_base, to_base)
}

#[tauri::command]
fn number_format(number: f64, decimals: Option<usize>, locale: Option<String>) -> String {
    tools::number::format_number(number, decimals, locale)
}

// QR Code Tools
#[tauri::command]
fn qrcode_generate(text: String, size: Option<u32>) -> Result<String, String> {
    tools::qrcode::generate_qr(&text, size)
}

// Clipboard
#[tauri::command]
fn copy_to_clipboard(window: Window, text: String) -> Result<(), String> {
    window
        .app_handle()
        .clipboard()
        .write_text(text)
        .map_err(|e| e.to_string())
}

// AI Features
#[tauri::command]
fn ai_explain_code(code: String, language: Option<String>) -> String {
    tools::ai::explain_code(&code, language.as_deref())
}

#[tauri::command]
fn ai_generate_json(description: String) -> Result<String, String> {
    tools::ai::generate_json_schema(&description)
}

#[tauri::command]
fn ai_format_sql(sql: String) -> String {
    tools::ai::format_sql(&sql)
}
