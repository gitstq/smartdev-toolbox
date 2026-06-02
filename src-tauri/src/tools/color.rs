use serde_json::json;

#[derive(Debug, Clone)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8, a: f32) -> Self {
        Color { r, g, b, a }
    }
    
    pub fn from_hex(hex: &str) -> Result<Self, String> {
        let hex = hex.trim_start_matches('#');
        
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).map_err(|e| e.to_string())?;
                let g = u8::from_str_radix(&hex[2..4], 16).map_err(|e| e.to_string())?;
                let b = u8::from_str_radix(&hex[4..6], 16).map_err(|e| e.to_string())?;
                Ok(Color::new(r, g, b, 1.0))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).map_err(|e| e.to_string())?;
                let g = u8::from_str_radix(&hex[2..4], 16).map_err(|e| e.to_string())?;
                let b = u8::from_str_radix(&hex[4..6], 16).map_err(|e| e.to_string())?;
                let a = u8::from_str_radix(&hex[6..8], 16).map_err(|e| e.to_string())?;
                Ok(Color::new(r, g, b, a as f32 / 255.0))
            }
            3 => {
                let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).map_err(|e| e.to_string())?;
                let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).map_err(|e| e.to_string())?;
                let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).map_err(|e| e.to_string())?;
                Ok(Color::new(r, g, b, 1.0))
            }
            _ => Err("Invalid hex color format".to_string()),
        }
    }
    
    pub fn from_rgb(rgb: &str) -> Result<Self, String> {
        let parts: Vec<&str> = rgb.trim_start_matches("rgb(").trim_end_matches(')').split(',').collect();
        if parts.len() != 3 {
            return Err("Invalid RGB format".to_string());
        }
        
        let r = parts[0].trim().parse().map_err(|e| format!("Invalid red: {}", e))?;
        let g = parts[1].trim().parse().map_err(|e| format!("Invalid green: {}", e))?;
        let b = parts[2].trim().parse().map_err(|e| format!("Invalid blue: {}", e))?;
        
        Ok(Color::new(r, g, b, 1.0))
    }
    
    pub fn from_hsl(hsl: &str) -> Result<Self, String> {
        let parts: Vec<&str> = hsl.trim_start_matches("hsl(").trim_end_matches(')').split(',').collect();
        if parts.len() != 3 {
            return Err("Invalid HSL format".to_string());
        }
        
        let h: f32 = parts[0].trim().trim_end_matches('°').parse().map_err(|e| format!("Invalid hue: {}", e))?;
        let s: f32 = parts[1].trim().trim_end_matches('%').parse().map_err(|e| format!("Invalid saturation: {}", e))?;
        let l: f32 = parts[2].trim().trim_end_matches('%').parse().map_err(|e| format!("Invalid lightness: {}", e))?;
        
        Ok(hsl_to_rgb(h, s / 100.0, l / 100.0))
    }
    
    pub fn to_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
    
    pub fn to_rgb(&self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }
    
    pub fn to_rgba(&self) -> String {
        format!("rgba({}, {}, {}, {})", self.r, self.g, self.b, self.a)
    }
    
    pub fn to_hsl(&self) -> String {
        let (h, s, l) = rgb_to_hsl(self.r, self.g, self.b);
        format!("hsl({}, {}%, {}%)", h.round(), (s * 100.0).round(), (l * 100.0).round())
    }
    
    pub fn to_cmyk(&self) -> String {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        
        let k = 1.0 - r.max(g).max(b);
        let c = if k < 1.0 { (1.0 - r - k) / (1.0 - k) } else { 0.0 };
        let m = if k < 1.0 { (1.0 - g - k) / (1.0 - k) } else { 0.0 };
        let y = if k < 1.0 { (1.0 - b - k) / (1.0 - k) } else { 0.0 };
        
        format!("cmyk({}%, {}%, {}%, {}%)", (c * 100.0).round(), (m * 100.0).round(), (y * 100.0).round(), (k * 100.0).round())
    }
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    
    let (r1, g1, b1) = match h as i32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    
    Color::new(
        ((r1 + m) * 255.0) as u8,
        ((g1 + m) * 255.0) as u8,
        ((b1 + m) * 255.0) as u8,
        1.0
    )
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let diff = max - min;
    
    let l = (max + min) / 2.0;
    
    let s = if diff == 0.0 {
        0.0
    } else {
        diff / (1.0 - (2.0 * l - 1.0).abs())
    };
    
    let h = if diff == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / diff % 6.0)
    } else if max == g {
        60.0 * ((b - r) / diff + 2.0)
    } else {
        60.0 * ((r - g) / diff + 4.0)
    };
    
    let h = if h < 0.0 { h + 360.0 } else { h };
    
    (h, s, l)
}

pub fn convert_color(color: &str, from_format: &str, to_format: &str) -> Result<String, String> {
    let color_obj = match from_format.to_lowercase().as_str() {
        "hex" => Color::from_hex(color)?,
        "rgb" => Color::from_rgb(color)?,
        "hsl" => Color::from_hsl(color)?,
        _ => return Err(format!("Unsupported from format: {}", from_format)),
    };
    
    match to_format.to_lowercase().as_str() {
        "hex" => Ok(color_obj.to_hex()),
        "rgb" => Ok(color_obj.to_rgb()),
        "rgba" => Ok(color_obj.to_rgba()),
        "hsl" => Ok(color_obj.to_hsl()),
        "cmyk" => Ok(color_obj.to_cmyk()),
        _ => Err(format!("Unsupported to format: {}", to_format)),
    }
}

pub fn generate_palette(base_color: &str, palette_type: &str) -> Vec<String> {
    let base = match Color::from_hex(base_color) {
        Ok(c) => c,
        Err(_) => return vec![],
    };
    
    let (h, s, l) = rgb_to_hsl(base.r, base.g, base.b);
    
    match palette_type {
        "monochromatic" => {
            (0..5).map(|i| {
                let new_l = (l + (i as f32 - 2.0) * 0.15).clamp(0.1, 0.9);
                hsl_to_rgb(h, s, new_l).to_hex()
            }).collect()
        }
        "analogous" => {
            vec![
                hsl_to_rgb((h - 30.0 + 360.0) % 360.0, s, l).to_hex(),
                hsl_to_rgb((h - 15.0 + 360.0) % 360.0, s, l).to_hex(),
                base.to_hex(),
                hsl_to_rgb((h + 15.0) % 360.0, s, l).to_hex(),
                hsl_to_rgb((h + 30.0) % 360.0, s, l).to_hex(),
            ]
        }
        "complementary" => {
            let comp = hsl_to_rgb((h + 180.0) % 360.0, s, l);
            vec![
                base.to_hex(),
                hsl_to_rgb(h, s * 0.7, l).to_hex(),
                hsl_to_rgb(h, s * 0.4, l).to_hex(),
                comp.to_hex(),
                hsl_to_rgb((h + 180.0) % 360.0, s * 0.7, l).to_hex(),
            ]
        }
        "triadic" => {
            vec![
                base.to_hex(),
                hsl_to_rgb((h + 120.0) % 360.0, s, l).to_hex(),
                hsl_to_rgb((h + 240.0) % 360.0, s, l).to_hex(),
                hsl_to_rgb(h, s * 0.6, l).to_hex(),
                hsl_to_rgb((h + 120.0) % 360.0, s * 0.6, l).to_hex(),
            ]
        }
        _ => vec![base.to_hex()],
    }
}
