<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme-header-dark.svg">
    <img src="docs/assets/readme-header-light.svg" alt="pearl-chat — one prompt in, one answer out" width="640">
  </picture>
</p>

<p align="center">
  <a href="https://crates.io/crates/pearl-chat"><img alt="crates.io" src="https://img.shields.io/crates/v/pearl-chat?style=for-the-badge&logo=rust&labelColor=0B0B0C&color=0E9FD8"></a>
  <a href="https://github.com/OverbearingPearl/pearl-chat/releases"><img alt="release" src="https://img.shields.io/github/v/release/OverbearingPearl/pearl-chat?style=for-the-badge&label=release&labelColor=0B0B0C&color=FF8A2A"></a>
  <a href="https://github.com/OverbearingPearl/pearl-agent"><img alt="PEARL family" src="https://img.shields.io/badge/family-PEARL-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="Cargo.toml"><img alt="Rust 1.101+" src="https://img.shields.io/badge/rust-1.101%2B-D43DD0?style=for-the-badge&logo=rust&logoColor=white&labelColor=0B0B0C"></a>
</p>

<p align="center"><b>English</b> · <a href="README.zh-CN.md">简体中文</a></p>

# pearl-chat

Non-interactive communication with a model over a provider protocol.

`pearl-chat` is the CLI sibling of [`pearl-agent`](https://github.com/OverbearingPearl/pearl-agent):
one prompt in, one answer out. It sends a single request and prints the answer,
reading the prompt from arguments or standard input. It uses the shared PEARL
provider contract and protocol crates, so credentials, endpoint resolution and
request semantics match the agent. It opens no queue, no tools and no terminal
surface.

## Role, dependency, communication

**Role.** `pearl-agent` is the interactive workbench: a queue, a surface, tools
and a sandbox. `pearl-chat` is the one-shot pipe: useful in scripts, git hooks,
shell prompts and batch jobs, where nothing should be remembered between calls.
The two share credentials, endpoints and request semantics, not state.

**Dependency.** It depends on `pearl-provider` (the contract),
`pearl-protocols` (wire selection) and `pearl-price` (optional cost estimate).
It does not depend on the agent, the queue, the log or the tools.

**Communication.** One HTTPS request to the model endpoint through
`pearl-protocols`; the answer goes to stdout, reasoning and cost to stderr, and
`--json` writes one JSON object to stdout. There is no session, no log and no
shared daemon.

```mermaid
%%{init: {"flowchart": {"curve": "linear", "htmlLabels": false, "nodeSpacing": 40, "rankSpacing": 60, "padding": 12}}}%%
flowchart LR
    classDef crate fill:transparent,stroke-width:1.2px;
    classDef external fill:transparent,stroke-width:1.2px,stroke-dasharray:5 4;

    caller("argv · stdin")
    chat("pearl-chat")
    protocols("pearl-protocols")
    provider("pearl-provider")
    price("pearl-price snapshot")
    model("model endpoint")

    caller --> chat
    chat --> protocols
    protocols --> provider
    provider -->|"HTTPS"| model
    chat -. "--show-cost / --json" .-> price

    class chat crate;
    class protocols,provider,price,model,caller external;
```

## Install

```sh
cargo install pearl-chat
```

## Usage

```sh
pearl-chat "summarize this error in one sentence"
echo "explain this diff" | pearl-chat
pearl-chat --model deepseek-reasoner --show-reasoning --show-cost "why does this test fail?"
```

The prompt comes from positional arguments (joined with spaces) or from stdin.
With no prompt and a terminal on stdin, it refuses instead of waiting.

| Flag | Meaning |
|---|---|
| `--model` | Model id sent to the endpoint (default `deepseek-chat`) |
| `--protocol` | `openai-chat-completions` (default), `openai-responses`, `anthropic-messages`, or `gemini-generate-content` |
| `--base-url` | Endpoint base URL; falls back to `PEARL_BASE_URL`, then DeepSeek's public endpoint |
| `--system` | Optional system instruction placed before the user's message |
| `--effort` | Reasoning effort: `off`, `minimal`, `low`, `medium`, `high`, `xhigh`, or `max` |
| `--dialect` | Thinking dialect: `openai`, `silent`, `qwen`, `glm`, or `anthropic` |
| `--window` | Token window believed for the endpoint (default 128000) |
| `--show-reasoning` | Print the model's reasoning on stderr when it sends any |
| `--show-cost` | Print an estimated cost on stderr when a matching price card exists |
| `--json` | Print one JSON object: `model`, `content`, `reasoning`, `usage`, `estimate`, `tool_calls` |

Credentials use PEARL's usual resolution (environment or `~/.authinfo`).
`--show-cost` reads the shared price snapshot managed by
`pearl-agent price --allow-network`; when no matching card exists it prints
`cost: unavailable` instead of guessing.

## In the family

- **Built on:** [`pearl-provider`](https://github.com/OverbearingPearl/pearl-provider),
  [`pearl-protocols`](https://github.com/OverbearingPearl/pearl-provider), and
  [`pearl-price`](https://github.com/OverbearingPearl/pearl-money).
- **Sibling:** [`pearl-agent`](https://github.com/OverbearingPearl/pearl-agent),
  the interactive queue surface. Scenario hosts such as
  [`pearl-jira`](https://github.com/OverbearingPearl/pearl-jira) call the model
  through PEARL's runner instead of this CLI.

See [the family map](https://github.com/OverbearingPearl/pearl-agent#the-family)
for the whole set.

## License

MIT
