# Turing CLI

> 用 Rust 编写的高性能 AI 命令行工具

[![CI](https://github.com/mason0510/turing-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/mason0510/turing-cli/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

[English](README.md) | 中文

## 为什么选择 Turing CLI？

厌倦了 Python CLI 工具的缓慢启动？Turing CLI 用 Rust 重写，实现 **10 倍启动加速**和 **81% 内存节省**，让 AI 对话如丝般顺滑。

## 演示

```bash
# 简单对话
$ turing -p "什么是 Rust？"
Rust 是一门注重安全、性能和并发的系统编程语言...

# 图片生成
$ turing -d "弹钢琴的可爱猫咪"
🎨 生成中: 弹钢琴的可爱猫咪
https://your-storage.com/images/cat_piano.png
[生成 17.2s + 上传 3.1s = 总计 20.3s]

# 交互模式
$ turing
> 你好！
你好！有什么可以帮助你的吗？
> exit
```

## 特性

- **极速启动** - 50ms 冷启动，Python 版需要 300ms+
- **内存高效** - 仅占用 ~15MB，Python 版需要 ~80MB
- **多后端支持** - OpenAI、Gemini、Claude 及任意兼容 API
- **图片生成** - 文生图 + 自动云端上传
- **自愈循环** - 失败自动重试，上下文感知
- **跨平台** - macOS、Linux、Windows 全支持

## 性能对比

| 指标 | Turing (Rust) | Python 版 |
|------|---------------|-----------|
| 启动时间 | ~50ms | ~300ms |
| 内存占用 | ~15MB | ~80MB |
| 二进制大小 | ~4MB | ~50MB (含依赖) |
| 冷启动 | 即时 | 1-2s |

## 快速开始

### 安装

**一键安装（推荐）**

```bash
curl -fsSL https://raw.githubusercontent.com/mason0510/turing-cli/main/install.sh | sh
```

**从源码编译**

```bash
git clone https://github.com/mason0510/turing-cli.git
cd turing-cli
cargo build --release
cp target/release/turing ~/.local/bin/
```

### 配置

设置环境变量：

```bash
# 必需：API 端点（OpenAI 兼容格式）
export TURING_BASE_URL="https://api.openai.com/v1/chat/completions"

# 必需：API 密钥
export TURING_KEY="your-api-key"

# 可选：默认模型
export TURING_MODEL="gpt-4.5"
```

或创建配置文件 `~/.turing/.env`：

```env
TURING_BASE_URL=https://api.openai.com/v1/chat/completions
TURING_KEY=your-api-key
TURING_MODEL=gpt-4.5
```

## 使用示例

### 基础对话

```bash
# 单次提问
turing -p "用简单的话解释量子计算"

# 指定模型
turing -p "你好" -m gpt-4.5

# 交互模式
turing
```

### 图片生成

```bash
# 生成图片
turing -d "夕阳下的山脉"

# 使用参考图
turing -d "让颜色更鲜艳" -r reference.png

# 查看历史
turing -H
```

### 高级功能

```bash
# 思维链模式（显示推理过程）
turing -p "解方程: x^2 + 5x + 6 = 0" --thinking

# 自愈循环（失败自动重试）
turing --ralph-loop --task-file task.md

# 列出可用模型
turing --list-models

# 显示帮助
turing --help
```

## 支持的后端

- **OpenAI** - GPT-5.2、GPT-4.5、o3、o4-mini
- **Google Gemini** - gemini-2.5-pro、gemini-3-pro
- **Anthropic Claude** - claude-opus-4.5、claude-sonnet-4.5
- **本地模型** - Ollama、LM Studio（OpenAI 兼容）
- **任意 OpenAI 兼容 API**

## 项目结构

```
turing-cli/
├── src/
│   ├── main.rs        # 入口
│   ├── cli.rs         # 命令行参数
│   ├── api.rs         # API 客户端
│   ├── config.rs      # 配置管理
│   ├── image.rs       # 图片生成
│   ├── interactive.rs # 交互模式
│   └── models.rs      # 数据模型
├── Cargo.toml
├── LICENSE
└── README.md
```

## 开发

```bash
# 调试构建
cargo build

# 发布构建（优化）
cargo build --release

# 运行测试
cargo test

# 代码格式化
cargo fmt

# 代码检查
cargo clippy
```

## 贡献

欢迎贡献！请查看 [CONTRIBUTING.md](CONTRIBUTING.md) 了解详情。

## 许可证

[MIT](LICENSE)

## 致谢

- 使用 [Rust](https://www.rust-lang.org) 构建
- CLI 解析：[clap](https://github.com/clap-rs/clap)
- HTTP 客户端：[reqwest](https://github.com/seanmonstar/reqwest)

---

**觉得有用？给个 Star 支持一下！** ⭐
