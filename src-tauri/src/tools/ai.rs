use serde_json::json;

pub fn explain_code(code: &str, language: Option<&str>) -> String {
    let lang = language.unwrap_or("unknown");
    
    // Simple rule-based code explanation
    // In production, this would call an LLM API
    
    let mut explanation = format!("## Code Explanation ({}):\n\n", lang);
    
    // Count lines and basic metrics
    let lines: Vec<&str> = code.lines().collect();
    let line_count = lines.len();
    let char_count = code.len();
    
    explanation.push_str(&format!("**Statistics:**\n"));
    explanation.push_str(&format!("- Lines of code: {}\n", line_count));
    explanation.push_str(&format!("- Characters: {}\n\n", char_count));
    
    // Detect patterns
    explanation.push_str("**Detected Patterns:**\n");
    
    if code.contains("fn ") || code.contains("function ") || code.contains("def ") {
        let func_count = code.matches("fn ").count() + 
                        code.matches("function ").count() + 
                        code.matches("def ").count();
        explanation.push_str(&format!("- {} function(s) defined\n", func_count));
    }
    
    if code.contains("if ") || code.contains("else") {
        explanation.push_str("- Conditional statements detected\n");
    }
    
    if code.contains("for ") || code.contains("while ") {
        explanation.push_str("- Loop structures detected\n");
    }
    
    if code.contains("class ") || code.contains("struct ") {
        explanation.push_str("- Data structures defined\n");
    }
    
    if code.contains("import ") || code.contains("use ") || code.contains("require(") {
        explanation.push_str("- External dependencies imported\n");
    }
    
    explanation.push_str("\n**Note:** This is a local, offline analysis. For detailed AI-powered explanations, consider integrating with an LLM API.");
    
    explanation
}

pub fn generate_json_schema(description: &str) -> Result<String, String> {
    // Generate a sample JSON schema based on description keywords
    // In production, this would use an LLM
    
    let schema = json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Generated Schema",
        "description": description,
        "type": "object",
        "properties": {
            "id": {
                "type": "string",
                "description": "Unique identifier"
            },
            "name": {
                "type": "string",
                "description": "Name field"
            },
            "createdAt": {
                "type": "string",
                "format": "date-time",
                "description": "Creation timestamp"
            },
            "metadata": {
                "type": "object",
                "description": "Additional metadata"
            }
        },
        "required": ["id", "name"]
    });
    
    serde_json::to_string_pretty(&schema)
        .map_err(|e| e.to_string())
}

pub fn format_sql(sql: &str) -> String {
    // Simple SQL formatter
    let keywords = vec![
        "SELECT", "FROM", "WHERE", "AND", "OR", "INSERT", "UPDATE", "DELETE",
        "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "ON", "GROUP", "BY",
        "ORDER", "HAVING", "LIMIT", "OFFSET", "CREATE", "TABLE", "VALUES",
        "SET", "ALTER", "DROP", "INDEX", "VIEW", "TRIGGER", "PROCEDURE"
    ];
    
    let mut formatted = String::new();
    let mut indent_level = 0;
    let mut in_string = false;
    let mut string_char = ' ';
    
    let chars: Vec<char> = sql.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        let ch = chars[i];
        
        // Handle strings
        if ch == '\'' || ch == '"' {
            if !in_string {
                in_string = true;
                string_char = ch;
            } else if ch == string_char {
                in_string = false;
            }
            formatted.push(ch);
            i += 1;
            continue;
        }
        
        if in_string {
            formatted.push(ch);
            i += 1;
            continue;
        }
        
        // Handle parentheses
        if ch == '(' {
            formatted.push(ch);
            indent_level += 1;
            i += 1;
            continue;
        }
        
        if ch == ')' {
            formatted.push(ch);
            indent_level = indent_level.saturating_sub(1);
            i += 1;
            continue;
        }
        
        // Handle commas
        if ch == ',' {
            formatted.push(ch);
            formatted.push('\n');
            formatted.push_str(&"  ".repeat(indent_level));
            i += 1;
            // Skip whitespace after comma
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            continue;
        }
        
        // Handle semicolons
        if ch == ';' {
            formatted.push(ch);
            formatted.push('\n');
            indent_level = 0;
            i += 1;
            continue;
        }
        
        // Check for keywords
        let rest: String = chars[i..].iter().collect();
        let mut found_keyword = false;
        
        for keyword in &keywords {
            if rest.to_uppercase().starts_with(keyword) {
                // Check if it's a whole word
                let after_keyword = &rest[keyword.len()..];
                if after_keyword.is_empty() || !after_keyword.chars().next().unwrap().is_alphanumeric() {
                    // Add newline before major keywords
                    if ["SELECT", "INSERT", "UPDATE", "DELETE", "CREATE", "ALTER", "DROP"].contains(&keyword.as_str()) {
                        if !formatted.is_empty() && !formatted.ends_with('\n') {
                            formatted.push('\n');
                        }
                    }
                    
                    formatted.push_str(&keyword.to_uppercase());
                    i += keyword.len();
                    found_keyword = true;
                    break;
                }
            }
        }
        
        if !found_keyword {
            formatted.push(ch);
            i += 1;
        }
    }
    
    formatted
}

pub fn suggest_regex(pattern_description: &str) -> String {
    // Suggest regex patterns based on description
    let desc_lower = pattern_description.to_lowercase();
    
    if desc_lower.contains("email") {
        return r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$".to_string();
    }
    
    if desc_lower.contains("phone") || desc_lower.contains("telephone") {
        return r"^\+?[\d\s-()]{7,20}$".to_string();
    }
    
    if desc_lower.contains("url") || desc_lower.contains("website") {
        return r"https?://(?:[-\w.])+(?:[:\d]+)?(?:/(?:[\w/_.])*)?".to_string();
    }
    
    if desc_lower.contains("ip") && desc_lower.contains("v4") {
        return r"^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$".to_string();
    }
    
    if desc_lower.contains("date") && desc_lower.contains("iso") {
        return r"^\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01])$".to_string();
    }
    
    if desc_lower.contains("credit") || desc_lower.contains("card") {
        return r"^(?:4[0-9]{12}(?:[0-9]{3})?|5[1-5][0-9]{14}|3[47][0-9]{13})$".to_string();
    }
    
    format!("// No specific pattern found for: {}\n// Try describing the format more specifically", pattern_description)
}
