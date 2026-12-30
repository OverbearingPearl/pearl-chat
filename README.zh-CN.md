<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme-header-dark.svg">
    <img src="docs/assets/readme-header-light.svg" alt="pearl-chat：一次输入，一次回答" width="640">
  </picture>
</p>

<p align="center">
  <a href="https://crates.io/crates/pearl-chat"><img alt="crates.io" src="https://img.shields.io/crates/v/pearl-chat?style=for-the-badge&logo=rust&labelColor=0B0B0C&color=0E9FD8"></a>
  <a href="https://github.com/OverbearingPearl/pearl-chat/releases"><img alt="release" src="https://img.shields.io/github/v/release/OverbearingPearl/pearl-chat?style=for-the-badge&label=release&labelColor=0B0B0C&color=FF8A2A"></a>
  <a href="https://github.com/OverbearingPearl/pearl-agent"><img alt="PEARL family" src="https://img.shields.io/badge/family-PEARL-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="Cargo.toml"><img alt="Rust 1.101+" src="https://img.shields.io/badge/rust-1.101%2B-D43DD0?style=for-the-badge&logo=rust&logoColor=white&labelColor=0B0B0C"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>简体中文</b></p>

<p align="center"><sub>本文为译文；如与英文版 README 不一致，以英文版为准。</sub></p>

# pearl-chat

通过任意受支持协议与模型做单次、非交互的问答。

`pearl-chat` 是 [`pearl-agent`](https://github.com/OverbearingPearl/pearl-agent)
的 CLI 兄弟：一次输入，一次回答。提示词从命令行参数或标准输入读入，发一个请求，把回答打印出来。它复用 PEARL 的 provider 契约和协议 crates，因此凭据、端点解析和请求语义与 agent 完全一致；它不带队列、不带工具，也不打开终端界面。

## 角色、依赖与通信

**角色：** `pearl-agent` 是交互式工作台：队列、界面、工具、沙箱一应俱全。`pearl-chat` 是一条一次性的管道：适合脚本、git hook、shell 提示和批处理，这些场景不需要在两次调用之间记住任何东西。两者共享凭据、端点和请求语义，但不共享状态。

**依赖：** 依赖 `pearl-provider`（契约）、`pearl-protocols`（协议选择）和 `pearl-price`（可选费用估算）。它不依赖 agent、队列、日志或工具。

**通信：** 通过 `pearl-protocols` 向模型端点发一次 HTTPS 请求；回答写 stdout，推理和费用写 stderr，`--json` 时 stdout 只输出一个 JSON 对象。没有会话、没有日志、也没有共享守护进程。

```mermaid
%%{init: {"flowchart": {"curve": "linear", "htmlLabels": false, "nodeSpacing": 40, "rankSpacing": 60, "padding": 12}}}%%
flowchart LR
    classDef crate fill:transparent,stroke-width:1.2px;
    classDef external fill:transparent,stroke-width:1.2px,stroke-dasharray:5 4;

    caller("argv · stdin")
    chat("pearl-chat")
    protocols("pearl-protocols")
    provider("pearl-provider")
    price("pearl-price 价格快照")
    model("模型端点")

    caller --> chat
    chat --> protocols
    protocols --> provider
    provider -->|"HTTPS"| model
    chat -. "--show-cost / --json" .-> price

    class chat crate;
    class protocols,provider,price,model,caller external;
```

## 安装

```sh
cargo install pearl-chat
```

## 用法

```sh
pearl-chat "用一句话总结这个报错"
echo "解释一下这段 diff" | pearl-chat
pearl-chat --model deepseek-reasoner --show-reasoning --show-cost "这个测试为什么失败？"
```

提示词来自位置参数（用空格拼接）或标准输入。没有提示词且 stdin 是终端时，它会直接报错，不会干等。

| 参数 | 含义 |
|---|---|
| `--model` | 发给端点的模型 id（默认 `deepseek-chat`） |
| `--protocol` | `openai-chat-completions`（默认）、`openai-responses`、`anthropic-messages` 或 `gemini-generate-content` |
| `--base-url` | 端点 base URL；未指定时依次读 `PEARL_BASE_URL`、DeepSeek 公开端点 |
| `--system` | 可选，放在用户消息之前的 system 指令 |
| `--effort` | 推理投入：`off`、`minimal`、`low`、`medium`、`high`、`xhigh`、`max` |
| `--dialect` | 思考方言：`openai`、`silent`、`qwen`、`glm`、`anthropic` |
| `--window` | 该端点认定的上下文窗口（默认 128000） |
| `--show-reasoning` | 模型返回推理内容时打印到 stderr |
| `--show-cost` | 有匹配价格卡时把估算费用打印到 stderr |
| `--json` | 输出一个 JSON 对象：`model`、`content`、`reasoning`、`usage`、`estimate`、`tool_calls` |

凭据沿用 PEARL 的解析方式（环境变量或 `~/.authinfo`）。`--show-cost` 读取由
`pearl-agent price --allow-network` 维护的共享价格快照；没有匹配的价格卡时打印
`cost: unavailable`，不会瞎猜。

## 在家族里的位置

- **基于：** [`pearl-provider`](https://github.com/OverbearingPearl/pearl-provider)、
  [`pearl-protocols`](https://github.com/OverbearingPearl/pearl-provider)、
  [`pearl-price`](https://github.com/OverbearingPearl/pearl-money)。
- **平级：** [`pearl-agent`](https://github.com/OverbearingPearl/pearl-agent)，
  交互式队列界面。像 [`pearl-jira`](https://github.com/OverbearingPearl/pearl-jira)
  这类场景宿主不走这个 CLI，而是通过 PEARL 的 runner 调用模型。

完整依赖关系见 [家族依赖图](https://github.com/OverbearingPearl/pearl-agent#the-family)。

## 许可证

MIT
