use rand::{thread_rng, Rng};
use rand::distributions::Alphanumeric;
use serde_json::json;

const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";

pub fn generate_password(length: Option<usize>, options: Option<serde_json::Value>) -> String {
    let length = length.unwrap_or(16);
    
    let opts = options.unwrap_or(json!({
        "uppercase": true,
        "lowercase": true,
        "numbers": true,
        "symbols": true
    }));
    
    let mut charset = String::new();
    
    if opts.get("lowercase").and_then(|v| v.as_bool()).unwrap_or(true) {
        charset.push_str(LOWERCASE);
    }
    if opts.get("uppercase").and_then(|v| v.as_bool()).unwrap_or(true) {
        charset.push_str(UPPERCASE);
    }
    if opts.get("numbers").and_then(|v| v.as_bool()).unwrap_or(true) {
        charset.push_str(NUMBERS);
    }
    if opts.get("symbols").and_then(|v| v.as_bool()).unwrap_or(true) {
        charset.push_str(SYMBOLS);
    }
    
    if charset.is_empty() {
        charset.push_str(LOWERCASE);
    }
    
    let mut rng = thread_rng();
    let password: String = (0..length)
        .map(|_| {
            let idx = rng.gen_range(0..charset.len());
            charset.chars().nth(idx).unwrap()
        })
        .collect();
    
    password
}

pub fn check_strength(password: &str) -> serde_json::Value {
    let mut score = 0;
    let mut feedback = Vec::new();
    
    // Length check
    if password.len() >= 8 {
        score += 1;
    } else {
        feedback.push("Password should be at least 8 characters");
    }
    
    if password.len() >= 12 {
        score += 1;
    }
    
    // Character variety checks
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_numbers = password.chars().any(|c| c.is_ascii_digit());
    let has_symbols = password.chars().any(|c| !c.is_alphanumeric());
    
    if has_lowercase {
        score += 1;
    } else {
        feedback.push("Add lowercase letters");
    }
    
    if has_uppercase {
        score += 1;
    } else {
        feedback.push("Add uppercase letters");
    }
    
    if has_numbers {
        score += 1;
    } else {
        feedback.push("Add numbers");
    }
    
    if has_symbols {
        score += 1;
    } else {
        feedback.push("Add special characters");
    }
    
    // Determine strength label
    let strength = match score {
        0..=2 => "weak",
        3..=4 => "fair",
        5..=6 => "good",
        _ => "strong",
    };
    
    json!({
        "score": score,
        "max_score": 6,
        "strength": strength,
        "length": password.len(),
        "has_lowercase": has_lowercase,
        "has_uppercase": has_uppercase,
        "has_numbers": has_numbers,
        "has_symbols": has_symbols,
        "feedback": feedback
    })
}

pub fn generate_passphrase(word_count: Option<usize>, separator: Option<String>) -> String {
    let words = vec![
        "apple", "banana", "cherry", "date", "elderberry", "fig", "grape",
        "honeydew", "kiwi", "lemon", "mango", "nectarine", "orange", "papaya",
        "quince", "raspberry", "strawberry", "tangerine", "ugli", "vanilla",
        "watermelon", "xigua", "yam", "zucchini", "azure", "blue", "cyan",
        "diamond", "emerald", "fuchsia", "gold", "hazel", "ivory", "jade",
        "khaki", "lavender", "magenta", "navy", "olive", "purple", "quartz",
        "red", "silver", "teal", "umber", "violet", "white", "yellow", "zinc"
    ];
    
    let count = word_count.unwrap_or(4);
    let sep = separator.unwrap_or_else(|| "-".to_string());
    let mut rng = thread_rng();
    
    let passphrase: Vec<String> = (0..count)
        .map(|_| {
            let idx = rng.gen_range(0..words.len());
            words[idx].to_string()
        })
        .collect();
    
    passphrase.join(&sep)
}
