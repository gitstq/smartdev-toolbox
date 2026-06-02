use serde_json::{Value, json};

pub fn format_json(json_str: &str, indent: Option<String>) -> Result<String, String> {
    let indent = indent.unwrap_or_else(|| "  ".to_string());
    let value: Value = serde_json::from_str(json_str)
        .map_err(|e| format!("Invalid JSON: {}", e))?;
    
    let formatted = serde_json::to_string_pretty(&value)
        .map_err(|e| format!("Formatting error: {}", e))?;
    
    // Replace default 2-space indent with custom indent
    if indent != "  " {
        let lines: Vec<String> = formatted
            .lines()
            .map(|line| {
                let leading_spaces = line.chars().take_while(|c| *c == ' ').count();
                let indent_level = leading_spaces / 2;
                let new_indent = indent.repeat(indent_level);
                format!("{}{}", new_indent, &line[leading_spaces..])
            })
            .collect();
        return Ok(lines.join("\n"));
    }
    
    Ok(formatted)
}

pub fn minify_json(json_str: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(json_str)
        .map_err(|e| format!("Invalid JSON: {}", e))?;
    
    serde_json::to_string(&value)
        .map_err(|e| format!("Minify error: {}", e))
}

pub fn validate_json(json_str: &str) -> Result<bool, String> {
    match serde_json::from_str::<Value>(json_str) {
        Ok(_) => Ok(true),
        Err(e) => Err(format!("Validation error: {}", e)),
    }
}

pub fn json_to_yaml(json_str: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(json_str)
        .map_err(|e| format!("Invalid JSON: {}", e))?;
    
    Ok(convert_value_to_yaml(&value, 0))
}

fn convert_value_to_yaml(value: &Value, indent: usize) -> String {
    let indent_str = "  ".repeat(indent);
    
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => {
            if s.contains('\n') || s.contains('"') || s.contains(':') {
                format!("'{}'", s.replace('\'', "''"))
            } else {
                s.clone()
            }
        }
        Value::Array(arr) => {
            if arr.is_empty() {
                return "[]".to_string();
            }
            arr.iter()
                .map(|v| {
                    let yaml_val = convert_value_to_yaml(v, indent + 1);
                    if yaml_val.contains('\n') {
                        format!("{}- {}", indent_str, yaml_val.replace('\n', &format!("\n{}  ", indent_str)))
                    } else {
                        format!("{}- {}", indent_str, yaml_val)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        Value::Object(obj) => {
            if obj.is_empty() {
                return "{}".to_string();
            }
            obj.iter()
                .map(|(k, v)| {
                    let yaml_val = convert_value_to_yaml(v, indent + 1);
                    if yaml_val.contains('\n') {
                        format!("{}{}:\n{}", indent_str, k, yaml_val)
                    } else {
                        format!("{}{}: {}", indent_str, k, yaml_val)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    }
}

pub fn json_to_csv(json_str: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(json_str)
        .map_err(|e| format!("Invalid JSON: {}", e))?;
    
    match value {
        Value::Array(arr) if !arr.is_empty() => {
            let mut csv = String::new();
            
            // Get headers from first object
            if let Some(Value::Object(first)) = arr.first() {
                let headers: Vec<String> = first.keys().cloned().collect();
                csv.push_str(&headers.join(","));
                csv.push('\n');
                
                // Add data rows
                for item in arr {
                    if let Value::Object(obj) = item {
                        let row: Vec<String> = headers
                            .iter()
                            .map(|h| {
                                match obj.get(h) {
                                    Some(Value::String(s)) => format!("\"{}\"", s.replace('"', "\"\"")),
                                    Some(v) => v.to_string(),
                                    None => String::new(),
                                }
                            })
                            .collect();
                        csv.push_str(&row.join(","));
                        csv.push('\n');
                    }
                }
            }
            Ok(csv)
        }
        _ => Err("JSON must be a non-empty array of objects".to_string()),
    }
}

pub fn get_json_stats(json_str: &str) -> Result<serde_json::Value, String> {
    let value: Value = serde_json::from_str(json_str)
        .map_err(|e| format!("Invalid JSON: {}", e))?;
    
    fn count_values(v: &Value) -> (usize, usize, usize, usize, usize) {
        match v {
            Value::Null => (1, 0, 0, 0, 0),
            Value::Bool(_) => (0, 1, 0, 0, 0),
            Value::Number(_) => (0, 0, 1, 0, 0),
            Value::String(_) => (0, 0, 0, 1, 0),
            Value::Array(arr) => {
                let mut counts = (0, 0, 0, 0, 1);
                for item in arr {
                    let c = count_values(item);
                    counts.0 += c.0;
                    counts.1 += c.1;
                    counts.2 += c.2;
                    counts.3 += c.3;
                    counts.4 += c.4;
                }
                counts
            }
            Value::Object(obj) => {
                let mut counts = (0, 0, 0, 0, 1);
                for item in obj.values() {
                    let c = count_values(item);
                    counts.0 += c.0;
                    counts.1 += c.1;
                    counts.2 += c.2;
                    counts.3 += c.3;
                    counts.4 += c.4;
                }
                counts
            }
        }
    }
    
    let (nulls, bools, numbers, strings, objects) = count_values(&value);
    
    Ok(json!({
        "null_count": nulls,
        "boolean_count": bools,
        "number_count": numbers,
        "string_count": strings,
        "object_array_count": objects,
        "total_nodes": nulls + bools + numbers + strings + objects
    }))
}
