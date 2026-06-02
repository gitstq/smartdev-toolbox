pub fn convert_base(number: &str, from_base: u32, to_base: u32) -> Result<String, String> {
    if from_base < 2 || from_base > 36 {
        return Err("From base must be between 2 and 36".to_string());
    }
    if to_base < 2 || to_base > 36 {
        return Err("To base must be between 2 and 36".to_string());
    }
    
    // Parse from source base
    let decimal = u128::from_str_radix(number, from_base)
        .map_err(|e| format!("Invalid number for base {}: {}", from_base, e))?;
    
    // Convert to target base
    if decimal == 0 {
        return Ok("0".to_string());
    }
    
    let mut result = String::new();
    let mut n = decimal;
    
    while n > 0 {
        let digit = (n % to_base as u128) as u32;
        let char = if digit < 10 {
            (b'0' + digit as u8) as char
        } else {
            (b'a' + (digit - 10) as u8) as char
        };
        result.push(char);
        n /= to_base as u128;
    }
    
    Ok(result.chars().rev().collect())
}

pub fn format_number(number: f64, decimals: Option<usize>, _locale: Option<String>) -> String {
    let decimals = decimals.unwrap_or(2);
    
    if decimals == 0 {
        format!("{:.0}", number)
    } else {
        format!("{:.1$}", number, decimals)
    }
}

pub fn convert_bytes(bytes: u64, unit: &str) -> f64 {
    match unit {
        "KB" => bytes as f64 / 1024.0,
        "MB" => bytes as f64 / (1024.0 * 1024.0),
        "GB" => bytes as f64 / (1024.0 * 1024.0 * 1024.0),
        "TB" => bytes as f64 / (1024.0 * 1024.0 * 1024.0 * 1024.0),
        _ => bytes as f64,
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];
    
    if bytes == 0 {
        return "0 B".to_string();
    }
    
    let exp = (bytes as f64).log(1024.0).min(5.0) as usize;
    let value = bytes as f64 / 1024f64.powi(exp as i32);
    
    format!("{:.2} {}", value, UNITS[exp])
}

pub fn calculate(expression: &str) -> Result<f64, String> {
    // Basic calculator - supports +, -, *, /, (, ), ^
    eval_expression(expression.trim())
}

fn eval_expression(expr: &str) -> Result<f64, String> {
    // Remove spaces
    let expr: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
    
    if expr.is_empty() {
        return Err("Empty expression".to_string());
    }
    
    // Simple recursive descent parser
    parse_expr(&expr, &mut 0)
}

fn parse_expr(expr: &str, pos: &mut usize) -> Result<f64, String> {
    let mut result = parse_term(expr, pos)?;
    
    while *pos < expr.len() {
        let op = expr.chars().nth(*pos).unwrap();
        match op {
            '+' => {
                *pos += 1;
                result += parse_term(expr, pos)?;
            }
            '-' => {
                *pos += 1;
                result -= parse_term(expr, pos)?;
            }
            _ => break,
        }
    }
    
    Ok(result)
}

fn parse_term(expr: &str, pos: &mut usize) -> Result<f64, String> {
    let mut result = parse_factor(expr, pos)?;
    
    while *pos < expr.len() {
        let op = expr.chars().nth(*pos).unwrap();
        match op {
            '*' => {
                *pos += 1;
                result *= parse_factor(expr, pos)?;
            }
            '/' => {
                *pos += 1;
                let divisor = parse_factor(expr, pos)?;
                if divisor == 0.0 {
                    return Err("Division by zero".to_string());
                }
                result /= divisor;
            }
            '%' => {
                *pos += 1;
                result %= parse_factor(expr, pos)?;
            }
            _ => break,
        }
    }
    
    Ok(result)
}

fn parse_factor(expr: &str, pos: &mut usize) -> Result<f64, String> {
    let mut result = parse_power(expr, pos)?;
    
    if *pos < expr.len() && expr.chars().nth(*pos).unwrap() == '^' {
        *pos += 1;
        let exponent = parse_factor(expr, pos)?;
        result = result.powf(exponent);
    }
    
    Ok(result)
}

fn parse_power(expr: &str, pos: &mut usize) -> Result<f64, String> {
    if *pos >= expr.len() {
        return Err("Unexpected end of expression".to_string());
    }
    
    let ch = expr.chars().nth(*pos).unwrap();
    
    if ch == '(' {
        *pos += 1;
        let result = parse_expr(expr, pos)?;
        if *pos >= expr.len() || expr.chars().nth(*pos).unwrap() != ')' {
            return Err("Missing closing parenthesis".to_string());
        }
        *pos += 1;
        Ok(result)
    } else if ch.is_digit(10) || ch == '.' {
        parse_number(expr, pos)
    } else if ch == '-' {
        *pos += 1;
        Ok(-parse_power(expr, pos)?)
    } else {
        Err(format!("Unexpected character: {}", ch))
    }
}

fn parse_number(expr: &str, pos: &mut usize) -> Result<f64, String> {
    let start = *pos;
    
    while *pos < expr.len() {
        let ch = expr.chars().nth(*pos).unwrap();
        if ch.is_digit(10) || ch == '.' {
            *pos += 1;
        } else {
            break;
        }
    }
    
    let num_str = &expr[start..*pos];
    num_str.parse::<f64>()
        .map_err(|e| format!("Invalid number: {}", e))
}
