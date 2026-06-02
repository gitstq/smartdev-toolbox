use serde_json::json;

pub fn convert_case(text: &str, target_case: &str) -> String {
    match target_case {
        "upper" => text.to_uppercase(),
        "lower" => text.to_lowercase(),
        "title" => text.split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
        "camel" => {
            let words: Vec<&str> = text.split_whitespace().collect();
            if words.is_empty() {
                return String::new();
            }
            let first = words[0].to_lowercase();
            let rest: String = words[1..].iter()
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        None => String::new(),
                        Some(c) => c.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                    }
                })
                .collect();
            first + &rest
        }
        "snake" => text.split_whitespace()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join("_"),
        "kebab" => text.split_whitespace()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join("-"),
        "pascal" => text.split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                }
            })
            .collect::<String>(),
        _ => text.to_string(),
    }
}

pub fn escape_text(text: &str, format: &str) -> String {
    match format {
        "json" => text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t"),
        "html" => text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#x27;"),
        "url" => urlencoding::encode(text).to_string(),
        "xml" => text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;"),
        _ => text.to_string(),
    }
}

pub fn unescape_text(text: &str, format: &str) -> Result<String, String> {
    match format {
        "json" => Ok(text.replace("\\n", "\n")
            .replace("\\r", "\r")
            .replace("\\t", "\t")
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")),
        "html" => Ok(text.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#x27;", "'")
            .replace("&amp;", "&")),
        "url" => urlencoding::decode(text)
            .map(|s| s.to_string())
            .map_err(|e| e.to_string()),
        "xml" => Ok(text.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&")),
        _ => Ok(text.to_string()),
    }
}

pub fn count_stats(text: &str) -> serde_json::Value {
    let chars = text.chars().count();
    let chars_no_spaces = text.chars().filter(|c| !c.is_whitespace()).count();
    let words = text.split_whitespace().count();
    let lines = text.lines().count();
    let bytes = text.len();
    
    json!({
        "characters": chars,
        "characters_no_spaces": chars_no_spaces,
        "words": words,
        "lines": lines,
        "bytes": bytes
    })
}

pub fn remove_duplicates(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::new();
    
    for line in lines {
        if seen.insert(line) {
            result.push(line);
        }
    }
    
    result.join("\n")
}

pub fn sort_lines(text: &str, reverse: bool) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    
    if reverse {
        lines.sort_by(|a, b| b.cmp(a));
    } else {
        lines.sort();
    }
    
    lines.join("\n")
}

pub fn reverse_text(text: &str) -> String {
    text.chars().rev().collect()
}

pub fn trim_lines(text: &str) -> String {
    text.lines()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn remove_empty_lines(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}
