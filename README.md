<div align="center">

# 🧰 SmartDev Toolbox

**A modern developer toolbox with AI assistance**

[![Version](https://img.shields.io/badge/version-1.0.0-blue.svg)](https://github.com/gitstq/smartdev-toolbox/releases)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Tauri](https://img.shields.io/badge/built%20with-Tauri-FFC131?logo=tauri)](https://tauri.app)
[![Rust](https://img.shields.io/badge/built%20with-Rust-DEA584?logo=rust)](https://www.rust-lang.org)

[English](#english) | [简体中文](#简体中文) | [繁體中文](#繁體中文)

<img src="https://raw.githubusercontent.com/gitstq/smartdev-toolbox/main/screenshot.png" alt="SmartDev Toolbox Screenshot" width="800">

</div>

---

<a name="english"></a>
## 🇺🇸 English

### 🎉 Introduction

SmartDev Toolbox is a **modern, lightweight, and powerful developer utility** built with **Tauri + Rust**. It provides a comprehensive collection of essential tools for developers, all in one place, with a beautiful dark-themed UI and **offline-first** design.

**Key Highlights:**
- ⚡ **Blazing Fast**: Built with Rust for maximum performance
- 🔒 **Privacy First**: All operations happen locally, no data leaves your machine
- 🤖 **AI Assisted**: Smart code explanation and JSON schema generation
- 🎨 **Beautiful UI**: Modern dark theme with intuitive navigation
- 🖥️ **Cross-Platform**: Works on Windows, macOS, and Linux

### ✨ Core Features

#### 🔧 Converters
- **JSON Tools**: Format, minify, validate, and convert to YAML
- **Base64**: Encode/decode with URL-safe support
- **Hash Generator**: MD5, SHA-256, SHA-512

#### 🎲 Generators
- **UUID**: Generate UUID v4 with history tracking
- **Password**: Strong password generator with strength checker
- **QR Code**: Generate QR codes for any text or URL

#### 👨‍💻 Developer Tools
- **JWT Decoder**: Decode and inspect JWT tokens
- **Timestamp**: Convert between Unix timestamps and human-readable dates
- **Color Converter**: Convert between HEX, RGB, HSL, and CMYK

#### 📝 Text & Data Tools
- **Regex Tester**: Test patterns with built-in common patterns library
- **Text Tools**: Case conversion, escaping, statistics
- **Number Base**: Convert between binary, octal, decimal, hex

#### 🤖 AI Assistant
- **Code Explainer**: Get instant explanations for any code snippet
- **JSON Schema Generator**: Generate JSON schemas from descriptions
- **SQL Formatter**: Beautify SQL queries

### 🚀 Quick Start

#### Prerequisites
- **Windows**: Windows 10 or later
- **macOS**: macOS 10.13 or later
- **Linux**: Ubuntu 18.04+, Fedora 30+, or equivalent

#### Installation

**Download from [Releases](https://github.com/gitstq/smartdev-toolbox/releases)**

Or build from source:

```bash
# Clone the repository
git clone https://github.com/gitstq/smartdev-toolbox.git
cd smartdev-toolbox

# Install dependencies
npm install

# Install Tauri CLI
npm install -g @tauri-apps/cli

# Run in development mode
npm run dev

# Build for production
npm run build
```

### 📖 Usage Guide

#### JSON Formatting
1. Open the JSON Tools panel
2. Paste your JSON in the input area
3. Click "Format" to beautify or "Minify" to compress
4. Use "Validate" to check JSON syntax

#### Password Generation
1. Navigate to Password Generator
2. Adjust length and character options
3. Click "Generate Password"
4. Copy the generated password with one click

#### JWT Decoding
1. Open JWT Decoder
2. Paste your JWT token
3. View decoded header, payload, and signature

### 💡 Design Philosophy

SmartDev Toolbox was designed with three core principles:

1. **Developer-First**: Every tool is crafted for real-world development workflows
2. **Performance**: Rust backend ensures instant response times
3. **Privacy**: No network calls, no telemetry, completely offline

### 📦 Building & Deployment

#### Build for Windows
```bash
npm run build:windows
```

#### Build for macOS
```bash
npm run build:macos
```

#### Build for Linux
```bash
npm run build:linux
```

### 🤝 Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'feat: Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

### 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

<a name="简体中文"></a>
## 🇨🇳 简体中文

### 🎉 项目介绍

SmartDev Toolbox 是一款使用 **Tauri + Rust** 构建的**现代化、轻量级、功能强大的开发者工具箱**。它提供了全面的开发者必备工具集合，采用美观的深色主题 UI 和**离线优先**的设计理念。

**核心亮点：**
- ⚡ **极速性能**：使用 Rust 构建，性能极致
- 🔒 **隐私优先**：所有操作本地完成，数据不会离开您的设备
- 🤖 **AI 辅助**：智能代码解释和 JSON 模式生成
- 🎨 **精美界面**：现代化深色主题，直观导航
- 🖥️ **跨平台**：支持 Windows、macOS 和 Linux

### ✨ 核心功能

#### 🔧 转换工具
- **JSON 工具**：格式化、压缩、验证、转换为 YAML
- **Base64**：编码/解码，支持 URL 安全模式
- **哈希生成器**：MD5、SHA-256、SHA-512

#### 🎲 生成器
- **UUID**：生成 UUID v4，支持历史记录
- **密码**：强密码生成器，带强度检测
- **二维码**：为任意文本或 URL 生成二维码

#### 👨‍💻 开发者工具
- **JWT 解码器**：解码和检查 JWT 令牌
- **时间戳**：Unix 时间戳与可读日期之间转换
- **颜色转换器**：HEX、RGB、HSL、CMYK 之间转换

#### 📝 文本与数据工具
- **正则测试器**：测试模式，内置常用模式库
- **文本工具**：大小写转换、转义、统计
- **进制转换**：二进制、八进制、十进制、十六进制之间转换

#### 🤖 AI 助手
- **代码解释器**：即时获取任何代码片段的解释
- **JSON 模式生成器**：根据描述生成 JSON 模式
- **SQL 格式化**：美化 SQL 查询

### 🚀 快速开始

#### 系统要求
- **Windows**：Windows 10 或更高版本
- **macOS**：macOS 10.13 或更高版本
- **Linux**：Ubuntu 18.04+、Fedora 30+ 或同等版本

#### 安装

**从 [Releases](https://github.com/gitstq/smartdev-toolbox/releases) 下载**

或从源码构建：

```bash
# 克隆仓库
git clone https://github.com/gitstq/smartdev-toolbox.git
cd smartdev-toolbox

# 安装依赖
npm install

# 安装 Tauri CLI
npm install -g @tauri-apps/cli

# 开发模式运行
npm run dev

# 生产构建
npm run build
```

### 📖 使用指南

#### JSON 格式化
1. 打开 JSON 工具面板
2. 在输入区域粘贴您的 JSON
3. 点击"格式化"美化或"压缩"压缩
4. 使用"验证"检查 JSON 语法

#### 密码生成
1. 导航到密码生成器
2. 调整长度和字符选项
3. 点击"生成密码"
4. 一键复制生成的密码

#### JWT 解码
1. 打开 JWT 解码器
2. 粘贴您的 JWT 令牌
3. 查看解码后的头部、载荷和签名

### 💡 设计理念

SmartDev Toolbox 遵循三个核心原则设计：

1. **开发者优先**：每个工具都为真实开发工作流程精心打造
2. **性能至上**：Rust 后端确保即时响应
3. **隐私保护**：无网络调用，无遥测，完全离线

### 📦 构建与部署

#### Windows 构建
```bash
npm run build:windows
```

#### macOS 构建
```bash
npm run build:macos
```

#### Linux 构建
```bash
npm run build:linux
```

### 🤝 贡献指南

我们欢迎贡献！详情请参阅我们的 [贡献指南](CONTRIBUTING.md)。

1. Fork 仓库
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'feat: 添加某个 AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 打开 Pull Request

### 📄 开源协议

本项目采用 MIT 协议 - 详情请参阅 [LICENSE](LICENSE) 文件。

---

<a name="繁體中文"></a>
## 🇹🇼 繁體中文

### 🎉 專案介紹

SmartDev Toolbox 是一款使用 **Tauri + Rust** 構建的**現代化、輕量級、功能強大的開發者工具箱**。它提供了全面的開發者必備工具集合，採用美觀的深色主題 UI 和**離線優先**的設計理念。

**核心亮點：**
- ⚡ **極速性能**：使用 Rust 構建，性能極致
- 🔒 **隱私優先**：所有操作本地完成，數據不會離開您的設備
- 🤖 **AI 輔助**：智能代碼解釋和 JSON 模式生成
- 🎨 **精美介面**：現代化深色主題，直觀導航
- 🖥️ **跨平台**：支援 Windows、macOS 和 Linux

### ✨ 核心功能

#### 🔧 轉換工具
- **JSON 工具**：格式化、壓縮、驗證、轉換為 YAML
- **Base64**：編碼/解碼，支援 URL 安全模式
- **雜湊生成器**：MD5、SHA-256、SHA-512

#### 🎲 生成器
- **UUID**：生成 UUID v4，支援歷史記錄
- **密碼**：強密碼生成器，帶強度檢測
- **QR Code**：為任意文字或 URL 生成 QR Code

#### 👨‍💻 開發者工具
- **JWT 解碼器**：解碼和檢查 JWT 令牌
- **時間戳**：Unix 時間戳與可讀日期之間轉換
- **顏色轉換器**：HEX、RGB、HSL、CMYK 之間轉換

#### 📝 文字與數據工具
- **正規表示式測試器**：測試模式，內建常用模式庫
- **文字工具**：大小寫轉換、跳脫、統計
- **進制轉換**：二進制、八進制、十進制、十六進制之間轉換

#### 🤖 AI 助手
- **代碼解釋器**：即時獲取任何代碼片段的解釋
- **JSON 模式生成器**：根據描述生成 JSON 模式
- **SQL 格式化**：美化 SQL 查詢

### 🚀 快速開始

#### 系統要求
- **Windows**：Windows 10 或更高版本
- **macOS**：macOS 10.13 或更高版本
- **Linux**：Ubuntu 18.04+、Fedora 30+ 或同等版本

#### 安裝

**從 [Releases](https://github.com/gitstq/smartdev-toolbox/releases) 下載**

或從原始碼構建：

```bash
# 克隆儲存庫
git clone https://github.com/gitstq/smartdev-toolbox.git
cd smartdev-toolbox

# 安裝相依套件
npm install

# 安裝 Tauri CLI
npm install -g @tauri-apps/cli

# 開發模式執行
npm run dev

# 生產構建
npm run build
```

### 📖 使用指南

#### JSON 格式化
1. 開啟 JSON 工具面板
2. 在輸入區域貼上您的 JSON
3. 點擊"格式化"美化或"壓縮"壓縮
4. 使用"驗證"檢查 JSON 語法

#### 密碼生成
1. 導航到密碼生成器
2. 調整長度和字元選項
3. 點擊"生成密碼"
4. 一鍵複製生成的密碼

#### JWT 解碼
1. 開啟 JWT 解碼器
2. 貼上您的 JWT 令牌
3. 檢視解碼後的頭部、載荷和簽名

### 💡 設計理念

SmartDev Toolbox 遵循三個核心原則設計：

1. **開發者優先**：每個工具都為真實開發工作流程精心打造
2. **性能至上**：Rust 後端確保即時響應
3. **隱私保護**：無網路呼叫，無遙測，完全離線

### 📦 構建與部署

#### Windows 構建
```bash
npm run build:windows
```

#### macOS 構建
```bash
npm run build:macos
```

#### Linux 構建
```bash
npm run build:linux
```

### 🤝 貢獻指南

我們歡迎貢獻！詳情請參閱我們的 [貢獻指南](CONTRIBUTING.md)。

1. Fork 儲存庫
2. 建立功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'feat: 添加某個 AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 開啟 Pull Request

### 📄 開源協議

本專案採用 MIT 協議 - 詳情請參閱 [LICENSE](LICENSE) 檔案。

---

<div align="center">

**⭐ Star this repo if you find it helpful! ⭐**

Made with ❤️ by SmartDev Team

</div>
