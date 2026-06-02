// SmartDev Toolbox - Main Application

// Navigation
document.querySelectorAll('.nav-item').forEach(item => {
    item.addEventListener('click', () => {
        // Update active nav
        document.querySelectorAll('.nav-item').forEach(i => i.classList.remove('active'));
        item.classList.add('active');
        
        // Show corresponding panel
        const tool = item.dataset.tool;
        document.querySelectorAll('.tool-panel').forEach(panel => panel.classList.remove('active'));
        document.getElementById(`${tool}-panel`).classList.add('active');
        
        // Update title
        const titles = {
            json: 'JSON Tools',
            base64: 'Base64 Converter',
            hash: 'Hash Generator',
            uuid: 'UUID Generator',
            password: 'Password Generator',
            qrcode: 'QR Code Generator',
            jwt: 'JWT Decoder',
            timestamp: 'Timestamp Converter',
            color: 'Color Converter',
            regex: 'Regex Tester',
            text: 'Text Tools',
            number: 'Number Base Converter',
            ai: 'AI Assistant'
        };
        document.getElementById('page-title').textContent = titles[tool] || 'SmartDev Toolbox';
    });
});

// Tabs
document.querySelectorAll('.tabs, .ai-tabs').forEach(tabContainer => {
    tabContainer.querySelectorAll('.tab').forEach(tab => {
        tab.addEventListener('click', () => {
            const parent = tab.closest('.tool-section');
            parent.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
            tab.classList.add('active');
            
            parent.querySelectorAll('.tab-content').forEach(content => {
                content.classList.remove('active');
            });
            document.getElementById(tab.dataset.tab).classList.add('active');
        });
    });
});

// JSON Tools
async function formatJSON() {
    const input = document.getElementById('json-input').value;
    const output = document.getElementById('json-output');
    const status = document.getElementById('json-status');
    
    try {
        const parsed = JSON.parse(input);
        output.value = JSON.stringify(parsed, null, 2);
        status.textContent = '✅ JSON formatted successfully';
        status.className = 'status success';
    } catch (e) {
        output.value = '';
        status.textContent = `❌ Error: ${e.message}`;
        status.className = 'status error';
    }
}

async function minifyJSON() {
    const input = document.getElementById('json-input').value;
    const output = document.getElementById('json-output');
    const status = document.getElementById('json-status');
    
    try {
        const parsed = JSON.parse(input);
        output.value = JSON.stringify(parsed);
        status.textContent = '✅ JSON minified successfully';
        status.className = 'status success';
    } catch (e) {
        output.value = '';
        status.textContent = `❌ Error: ${e.message}`;
        status.className = 'status error';
    }
}

async function validateJSON() {
    const input = document.getElementById('json-input').value;
    const status = document.getElementById('json-status');
    
    try {
        JSON.parse(input);
        status.textContent = '✅ Valid JSON';
        status.className = 'status success';
    } catch (e) {
        status.textContent = `❌ Invalid JSON: ${e.message}`;
        status.className = 'status error';
    }
}

async function jsonToYaml() {
    const input = document.getElementById('json-input').value;
    const output = document.getElementById('json-output');
    const status = document.getElementById('json-status');
    
    try {
        const parsed = JSON.parse(input);
        output.value = convertToYaml(parsed);
        status.textContent = '✅ Converted to YAML';
        status.className = 'status success';
    } catch (e) {
        output.value = '';
        status.textContent = `❌ Error: ${e.message}`;
        status.className = 'status error';
    }
}

function convertToYaml(obj, indent = 0) {
    const spaces = '  '.repeat(indent);
    
    if (obj === null) return 'null';
    if (typeof obj === 'boolean') return obj.toString();
    if (typeof obj === 'number') return obj.toString();
    if (typeof obj === 'string') {
        if (obj.includes('\n') || obj.includes(':') || obj.includes('#')) {
            return `"${obj.replace(/"/g, '\\"')}"`;
        }
        return obj;
    }
    if (Array.isArray(obj)) {
        if (obj.length === 0) return '[]';
        return obj.map(item => {
            const yaml = convertToYaml(item, indent + 1);
            if (yaml.includes('\n')) {
                return `${spaces}- ${yaml.trim()}`;
            }
            return `${spaces}- ${yaml}`;
        }).join('\n');
    }
    if (typeof obj === 'object') {
        const entries = Object.entries(obj);
        if (entries.length === 0) return '{}';
        return entries.map(([key, value]) => {
            const yaml = convertToYaml(value, indent + 1);
            if (yaml.includes('\n') && !yaml.startsWith('\n')) {
                return `${spaces}${key}:\n${yaml}`;
            }
            return `${spaces}${key}: ${yaml}`;
        }).join('\n');
    }
    return String(obj);
}

// Base64
function encodeBase64() {
    const input = document.getElementById('base64-input-encode').value;
    const urlSafe = document.getElementById('base64-urlsafe').checked;
    const output = document.getElementById('base64-output');
    
    try {
        let encoded = btoa(unescape(encodeURIComponent(input)));
        if (urlSafe) {
            encoded = encoded.replace(/\+/g, '-').replace(/\//g, '_').replace(/=/g, '');
        }
        output.value = encoded;
    } catch (e) {
        output.value = `Error: ${e.message}`;
    }
}

function decodeBase64() {
    const input = document.getElementById('base64-input-decode').value;
    const urlSafe = document.getElementById('base64-urlsafe-decode').checked;
    const output = document.getElementById('base64-output');
    
    try {
        let decoded = input;
        if (urlSafe) {
            decoded = decoded.replace(/-/g, '+').replace(/_/g, '/');
        }
        // Add padding if needed
        while (decoded.length % 4) {
            decoded += '=';
        }
        output.value = decodeURIComponent(escape(atob(decoded)));
    } catch (e) {
        output.value = `Error: ${e.message}`;
    }
}

// Hash
async function generateHash(algorithm) {
    const input = document.getElementById('hash-input').value;
    const encoder = new TextEncoder();
    const data = encoder.encode(input);
    
    let hashBuffer;
    if (algorithm === 'md5') {
        // Simple MD5 implementation for demo
        document.getElementById('hash-md5').textContent = simpleMD5(input);
        return;
    } else if (algorithm === 'sha256') {
        hashBuffer = await crypto.subtle.digest('SHA-256', data);
    } else if (algorithm === 'sha512') {
        hashBuffer = await crypto.subtle.digest('SHA-512', data);
    }
    
    const hashArray = Array.from(new Uint8Array(hashBuffer));
    const hashHex = hashArray.map(b => b.toString(16).padStart(2, '0')).join('');
    
    document.getElementById(`hash-${algorithm}`).textContent = hashHex;
}

function simpleMD5(string) {
    // This is a placeholder - in production use a proper MD5 library
    return 'MD5 not available in browser crypto - use SHA-256 or SHA-512';
}

// UUID
function generateUUID() {
    const uuid = 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function(c) {
        const r = Math.random() * 16 | 0;
        const v = c === 'x' ? r : (r & 0x3 | 0x8);
        return v.toString(16);
    });
    
    document.getElementById('uuid-value').textContent = uuid;
    addToHistory(uuid);
}

function addToHistory(uuid) {
    const historyList = document.querySelector('.history-list');
    const item = document.createElement('div');
    item.className = 'history-item';
    item.innerHTML = `
        <span>${uuid}</span>
        <button class="btn btn-small" onclick="copyToClipboard('${uuid}')">Copy</button>
    `;
    historyList.insertBefore(item, historyList.firstChild);
    
    // Keep only last 5
    while (historyList.children.length > 5) {
        historyList.removeChild(historyList.lastChild);
    }
}

// Password
function updatePasswordLength() {
    const length = document.getElementById('password-length').value;
    document.getElementById('password-length-value').textContent = length;
}

function generatePassword() {
    const length = parseInt(document.getElementById('password-length').value);
    const useUpper = document.getElementById('password-uppercase').checked;
    const useLower = document.getElementById('password-lowercase').checked;
    const useNumbers = document.getElementById('password-numbers').checked;
    const useSymbols = document.getElementById('password-symbols').checked;
    
    const upper = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
    const lower = 'abcdefghijklmnopqrstuvwxyz';
    const numbers = '0123456789';
    const symbols = '!@#$%^&*()_+-=[]{}|;:,.<>?';
    
    let chars = '';
    if (useUpper) chars += upper;
    if (useLower) chars += lower;
    if (useNumbers) chars += numbers;
    if (useSymbols) chars += symbols;
    
    if (chars === '') chars = lower;
    
    let password = '';
    for (let i = 0; i < length; i++) {
        password += chars.charAt(Math.floor(Math.random() * chars.length));
    }
    
    document.getElementById('password-value').textContent = password;
    updatePasswordStrength(password);
}

function updatePasswordStrength(password) {
    let score = 0;
    if (password.length >= 8) score++;
    if (password.length >= 12) score++;
    if (/[a-z]/.test(password) && /[A-Z]/.test(password)) score++;
    if (/[0-9]/.test(password)) score++;
    if (/[^a-zA-Z0-9]/.test(password)) score++;
    
    const strengthBar = document.getElementById('password-strength');
    let strengthClass = 'weak';
    if (score >= 4) strengthClass = 'strong';
    else if (score >= 2) strengthClass = 'fair';
    
    strengthBar.innerHTML = `<div class="password-strength-bar ${strengthClass}"></div>`;
}

// QR Code
function generateQRCode() {
    const text = document.getElementById('qrcode-input').value;
    const display = document.getElementById('qrcode-display');
    
    if (!text) {
        display.innerHTML = '<p style="color: #666;">Enter text to generate QR code</p>';
        return;
    }
    
    // Generate a simple SVG QR-like pattern
    const size = 200;
    const moduleSize = 8;
    const hash = simpleHash(text);
    
    let svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}" width="${size}" height="${size}">`;
    svg += `<rect width="${size}" height="${size}" fill="white"/>`;
    
    const qrSize = 21;
    const offset = (size - qrSize * moduleSize) / 2;
    
    for (let y = 0; y < qrSize; y++) {
        for (let x = 0; x < qrSize; x++) {
            const idx = y * qrSize + x;
            const bit = (hash >> (idx % 32)) & 1;
            
            // Finder patterns
            const isFinder = (y < 7 && x < 7) || 
                           (y < 7 && x >= qrSize - 7) || 
                           (y >= qrSize - 7 && x < 7);
            
            let fill;
            if (isFinder) {
                const inFinder = (y > 1 && y < 5 && x > 1 && x < 5) ||
                               y === 0 || y === 6 || x === 0 || x === 6;
                fill = inFinder ? 'black' : 'white';
            } else {
                fill = bit ? 'black' : 'white';
            }
            
            if (fill === 'black') {
                svg += `<rect x="${offset + x * moduleSize}" y="${offset + y * moduleSize}" width="${moduleSize}" height="${moduleSize}" fill="black"/>`;
            }
        }
    }
    
    svg += '</svg>';
    display.innerHTML = svg;
}

function simpleHash(text) {
    let hash = 5381;
    for (let i = 0; i < text.length; i++) {
        hash = ((hash << 5) + hash) + text.charCodeAt(i);
    }
    return Math.abs(hash);
}

// JWT
function decodeJWT() {
    const token = document.getElementById('jwt-input').value.trim();
    
    if (!token) {
        document.getElementById('jwt-header').textContent = '';
        document.getElementById('jwt-payload').textContent = '';
        document.getElementById('jwt-signature').textContent = '';
        return;
    }
    
    const parts = token.split('.');
    if (parts.length !== 3) {
        document.getElementById('jwt-header').textContent = 'Invalid JWT format';
        return;
    }
    
    try {
        const header = JSON.parse(atob(parts[0].replace(/-/g, '+').replace(/_/g, '/')));
        const payload = JSON.parse(atob(parts[1].replace(/-/g, '+').replace(/_/g, '/')));
        
        document.getElementById('jwt-header').textContent = JSON.stringify(header, null, 2);
        document.getElementById('jwt-payload').textContent = JSON.stringify(payload, null, 2);
        document.getElementById('jwt-signature').textContent = parts[2];
    } catch (e) {
        document.getElementById('jwt-header').textContent = `Error: ${e.message}`;
    }
}

// Timestamp
function refreshTimestamp() {
    const now = new Date();
    const timestamp = Math.floor(now.getTime() / 1000);
    
    document.getElementById('current-timestamp').innerHTML = `
        <div>Unix: ${timestamp}</div>
        <div>ISO: ${now.toISOString()}</div>
        <div>Local: ${now.toLocaleString()}</div>
    `;
}

function convertTimestamp() {
    const input = document.getElementById('timestamp-input').value;
    const unit = document.getElementById('timestamp-unit').value;
    
    if (!input) return;
    
    let ms = parseInt(input);
    if (unit === 'seconds') ms *= 1000;
    else if (unit === 'microseconds') ms /= 1000;
    
    const date = new Date(ms);
    
    document.getElementById('timestamp-result').innerHTML = `
        <div>UTC: ${date.toUTCString()}</div>
        <div>Local: ${date.toLocaleString()}</div>
        <div>ISO: ${date.toISOString()}</div>
        <div>Date: ${date.toDateString()}</div>
        <div>Time: ${date.toTimeString()}</div>
    `;
}

// Color
function updateColorFromPicker() {
    const color = document.getElementById('color-picker').value;
    document.getElementById('color-hex').value = color;
    updateColorPreview(color);
    convertColor('hex');
}

function updateColorPreview(hex) {
    document.getElementById('color-preview').style.backgroundColor = hex;
}

function convertColor(from) {
    let r, g, b;
    
    if (from === 'hex') {
        const hex = document.getElementById('color-hex').value;
        const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex);
        if (result) {
            r = parseInt(result[1], 16);
            g = parseInt(result[2], 16);
            b = parseInt(result[3], 16);
        }
    } else if (from === 'rgb') {
        const rgb = document.getElementById('color-rgb').value;
        const match = rgb.match(/\d+/g);
        if (match) {
            r = parseInt(match[0]);
            g = parseInt(match[1]);
            b = parseInt(match[2]);
        }
    }
    
    if (r !== undefined) {
        const hex = `#${((1 << 24) + (r << 16) + (g << 8) + b).toString(16).slice(1)}`;
        const hsl = rgbToHsl(r, g, b);
        
        document.getElementById('color-hex').value = hex;
        document.getElementById('color-rgb').value = `rgb(${r}, ${g}, ${b})`;
        document.getElementById('color-hsl').value = `hsl(${hsl[0]}, ${hsl[1]}%, ${hsl[2]}%)`;
        document.getElementById('color-cmyk').value = rgbToCmyk(r, g, b);
        document.getElementById('color-picker').value = hex;
        updateColorPreview(hex);
    }
}

function rgbToHsl(r, g, b) {
    r /= 255; g /= 255; b /= 255;
    const max = Math.max(r, g, b);
    const min = Math.min(r, g, b);
    let h, s, l = (max + min) / 2;
    
    if (max === min) {
        h = s = 0;
    } else {
        const d = max - min;
        s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
        switch (max) {
            case r: h = ((g - b) / d + (g < b ? 6 : 0)) / 6; break;
            case g: h = ((b - r) / d + 2) / 6; break;
            case b: h = ((r - g) / d + 4) / 6; break;
        }
    }
    
    return [Math.round(h * 360), Math.round(s * 100), Math.round(l * 100)];
}

function rgbToCmyk(r, g, b) {
    let c = 1 - (r / 255);
    let m = 1 - (g / 255);
    let y = 1 - (b / 255);
    let k = Math.min(c, m, y);
    
    if (k === 1) return 'cmyk(0%, 0%, 0%, 100%)';
    
    c = ((c - k) / (1 - k) * 100).toFixed(0);
    m = ((m - k) / (1 - k) * 100).toFixed(0);
    y = ((y - k) / (1 - k) * 100).toFixed(0);
    k = (k * 100).toFixed(0);
    
    return `cmyk(${c}%, ${m}%, ${y}%, ${k}%)`;
}

// Regex
function testRegex() {
    const pattern = document.getElementById('regex-pattern').value;
    const text = document.getElementById('regex-text').value;
    const results = document.getElementById('regex-results');
    
    if (!pattern || !text) {
        results.innerHTML = '<p>Enter both pattern and text to test</p>';
        return;
    }
    
    try {
        const regex = new RegExp(pattern, 'g');
        const matches = text.match(regex);
        
        if (matches) {
            let highlighted = text;
            matches.forEach(match => {
                highlighted = highlighted.replace(match, `<mark>${match}</mark>`);
            });
            results.innerHTML = `
                <p><strong>${matches.length} match(es) found:</strong></p>
                <div style="background: var(--bg-secondary); padding: 12px; border-radius: 4px; margin-top: 8px;">${highlighted}</div>
            `;
        } else {
            results.innerHTML = '<p>No matches found</p>';
        }
    } catch (e) {
        results.innerHTML = `<p style="color: var(--error)">Invalid regex: ${e.message}</p>`;
    }
}

function showCommonPatterns() {
    const patterns = [
        { name: 'Email', pattern: '^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$' },
        { name: 'URL', pattern: 'https?://(?:[-\\w.])+(?:[:\\d]+)?(?:/(?:[\\w/_.])*)?' },
        { name: 'IPv4', pattern: '^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$' },
        { name: 'Date (YYYY-MM-DD)', pattern: '^\\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\\d|3[01])$' }
    ];
    
    const results = document.getElementById('regex-results');
    results.innerHTML = '<p><strong>Common Patterns:</strong></p>' +
        patterns.map(p => `
            <div style="margin: 8px 0; padding: 8px; background: var(--bg-secondary); border-radius: 4px;">
                <strong>${p.name}:</strong> <code>${p.pattern}</code>
                <button class="btn btn-small" onclick="document.getElementById('regex-pattern').value='${p.pattern}'">Use</button>
            </div>
        `).join('');
}

// Text Tools
function convertCase(targetCase) {
    const input = document.getElementById('text-input').value;
    let output = input;
    
    switch (targetCase) {
        case 'upper':
            output = input.toUpperCase();
            break;
        case 'lower':
            output = input.toLowerCase();
            break;
        case 'title':
            output = input.replace(/\w\S*/g, txt => txt.charAt(0).toUpperCase() + txt.substr(1).toLowerCase());
            break;
        case 'camel':
            output = input.replace(/(?:^\w|[A-Z]|\b\w)/g, (word, index) => 
                index === 0 ? word.toLowerCase() : word.toUpperCase()
            ).replace(/\s+/g, '');
            break;
    }
    
    document.getElementById('text-output').value = output;
}

function escapeText(format) {
    const input = document.getElementById('text-input').value;
    let output = input;
    
    switch (format) {
        case 'json':
            output = JSON.stringify(input);
            break;
        case 'html':
            output = input.replace(/&/g, '&amp;')
                         .replace(/</g, '&lt;')
                         .replace(/>/g, '&gt;')
                         .replace(/"/g, '&quot;');
            break;
        case 'url':
            output = encodeURIComponent(input);
            break;
    }
    
    document.getElementById('text-output').value = output;
}

function countText() {
    const input = document.getElementById('text-input').value;
    const stats = {
        characters: input.length,
        charactersNoSpaces: input.replace(/\s/g, '').length,
        words: input.trim() ? input.trim().split(/\s+/).length : 0,
        lines: input.split('\n').length,
        bytes: new Blob([input]).size
    };
    
    document.getElementById('text-stats').innerHTML = `
        <div class="stat-item"><div class="stat-value">${stats.characters}</div><div class="stat-label">Characters</div></div>
        <div class="stat-item"><div class="stat-value">${stats.charactersNoSpaces}</div><div class="stat-label">No Spaces</div></div>
        <div class="stat-item"><div class="stat-value">${stats.words}</div><div class="stat-label">Words</div></div>
        <div class="stat-item"><div class="stat-value">${stats.lines}</div><div class="stat-label">Lines</div></div>
        <div class="stat-item"><div class="stat-value">${stats.bytes}</div><div class="stat-label">Bytes</div></div>
    `;
}

function reverseText() {
    const input = document.getElementById('text-input').value;
    document.getElementById('text-output').value = input.split('').reverse().join('');
}

function removeDuplicates() {
    const input = document.getElementById('text-input').value;
    const lines = input.split('\n');
    const unique = [...new Set(lines)];
    document.getElementById('text-output').value = unique.join('\n');
}

// Number Base
function convertBase() {
    const input = document.getElementById('number-input').value;
    const fromBase = parseInt(document.getElementById('from-base').value);
    const toBase = parseInt(document.getElementById('to-base').value);
    
    try {
        const decimal = parseInt(input, fromBase);
        if (isNaN(decimal)) throw new Error('Invalid number');
        
        let result;
        if (toBase === 10) {
            result = decimal.toString();
        } else {
            result = decimal.toString(toBase).toUpperCase();
        }
        
        document.getElementById('base-result').innerHTML = `
            <strong>Result:</strong> ${result}<br>
            <small>Base ${fromBase} → Base ${toBase}</small>
        `;
    } catch (e) {
        document.getElementById('base-result').textContent = `Error: ${e.message}`;
    }
}

// AI Tools
function explainCode() {
    const code = document.getElementById('ai-code-input').value;
    const language = document.getElementById('ai-language').value;
    
    if (!code) {
        document.getElementById('ai-explain-output').textContent = 'Enter code to explain';
        return;
    }
    
    // Simple rule-based explanation
    let explanation = `## Code Analysis (${language === 'auto' ? 'Auto-detected' : language})\n\n`;
    
    const lines = code.split('\n');
    explanation += `**Statistics:**\n`;
    explanation += `- Lines: ${lines.length}\n`;
    explanation += `- Characters: ${code.length}\n\n`;
    
    // Detect patterns
    const patterns = [];
    if (code.includes('function') || code.includes('fn ') || code.includes('def ')) patterns.push('Functions');
    if (code.includes('if ') || code.includes('else')) patterns.push('Conditionals');
    if (code.includes('for ') || code.includes('while ')) patterns.push('Loops');
    if (code.includes('class ') || code.includes('struct ')) patterns.push('Classes/Structs');
    if (code.includes('import ') || code.includes('use ') || code.includes('require')) patterns.push('Imports');
    
    if (patterns.length > 0) {
        explanation += `**Detected Patterns:** ${patterns.join(', ')}\n\n`;
    }
    
    explanation += `**Note:** This is a local offline analysis. For detailed AI-powered explanations with line-by-line breakdown, consider integrating with an LLM API like OpenAI or Anthropic.`;
    
    document.getElementById('ai-explain-output').textContent = explanation;
}

function generateJSONSchema() {
    const description = document.getElementById('ai-json-input').value;
    
    const schema = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Generated Schema",
        "description": description || "No description provided",
        "type": "object",
        "properties": {
            "id": { "type": "string", "description": "Unique identifier" },
            "name": { "type": "string", "description": "Name field" },
            "createdAt": { "type": "string", "format": "date-time" },
            "metadata": { "type": "object" }
        },
        "required": ["id", "name"]
    };
    
    document.getElementById('ai-json-output').textContent = JSON.stringify(schema, null, 2);
}

function formatSQL() {
    const sql = document.getElementById('ai-sql-input').value;
    
    if (!sql) {
        document.getElementById('ai-sql-output').textContent = 'Enter SQL to format';
        return;
    }
    
    // Simple SQL formatting
    const keywords = ['SELECT', 'FROM', 'WHERE', 'AND', 'OR', 'INSERT', 'UPDATE', 'DELETE', 'JOIN', 'LEFT', 'RIGHT', 'INNER', 'OUTER', 'ON', 'GROUP', 'BY', 'ORDER', 'HAVING', 'LIMIT'];
    
    let formatted = sql;
    keywords.forEach(keyword => {
        const regex = new RegExp(`\\b${keyword}\\b`, 'gi');
        formatted = formatted.replace(regex, match => `\n${match.toUpperCase()}`);
    });
    
    document.getElementById('ai-sql-output').textContent = formatted.trim();
}

// Utilities
function copyResult(elementId) {
    const element = document.getElementById(elementId);
    if (element && element.value) {
        copyToClipboard(element.value);
    }
}

function copyToClipboard(text) {
    navigator.clipboard.writeText(text).then(() => {
        // Show toast notification
        showToast('Copied to clipboard!');
    });
}

function showToast(message) {
    const toast = document.createElement('div');
    toast.style.cssText = `
        position: fixed;
        bottom: 20px;
        right: 20px;
        background: var(--success);
        color: white;
        padding: 12px 20px;
        border-radius: 8px;
        z-index: 1000;
        animation: slideIn 0.3s ease;
    `;
    toast.textContent = message;
    document.body.appendChild(toast);
    
    setTimeout(() => {
        toast.remove();
    }, 2000);
}

// Initialize
document.addEventListener('DOMContentLoaded', () => {
    refreshTimestamp();
    generateUUID();
    generatePassword();
    updateColorFromPicker();
});

// Add animation styles
const style = document.createElement('style');
style.textContent = `
    @keyframes slideIn {
        from { transform: translateX(100%); opacity: 0; }
        to { transform: translateX(0); opacity: 1; }
    }
`;
document.head.appendChild(style);
