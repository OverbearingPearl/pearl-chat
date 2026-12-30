//! pearl-chat --- non-interactive communication with a model.
//!
//! One request, one answer. The prompt comes from arguments or stdin; the
//! endpoint, credential, and model come from flags and the environment that
//! the rest of PEARL already uses. Protocol details live in the provider
//! crates, so this binary only decides what to ask and how to print it.

use std::io::{IsTerminal, Read};

use anyhow::{Context, Result, anyhow, bail};
use clap::Parser;
use pearl_protocols::{Client, Protocol};
use pearl_provider::auth;
use pearl_provider::{ChatMessage, Completion, CompletionRequest, Dialect, Effort, Provider, Role};

#[derive(Debug, Parser)]
#[command(
    name = "pearl-chat",
    version,
    about = "Send one prompt to a model and print the answer."
)]
struct Cli {
    /// Prompt words. When omitted, the prompt is read from stdin.
    #[arg(value_name = "PROMPT")]
    prompt: Vec<String>,

    /// Model id sent to the endpoint.
    #[arg(long, default_value = "deepseek-chat")]
    model: String,

    /// Protocol spoken to the endpoint: openai-chat-completions,
    /// openai-responses, anthropic-messages, or gemini-generate-content.
    #[arg(long, default_value = "openai-chat-completions")]
    protocol: String,

    /// Base URL of the endpoint. `PEARL_BASE_URL` is used when omitted.
    #[arg(long)]
    base_url: Option<String>,

    /// Optional system instruction placed before the user's message.
    #[arg(long)]
    system: Option<String>,

    /// Reasoning effort: off, minimal, low, medium, high, xhigh, or max.
    #[arg(long)]
    effort: Option<String>,

    /// Endpoint thinking dialect: openai, silent, deepseek, qwen, glm, or
    /// anthropic.
    #[arg(long)]
    dialect: Option<String>,

    /// Token window believed for the endpoint.
    #[arg(long, default_value_t = 128_000)]
    window: u32,

    /// Print the model's reasoning on stderr when it sends any.
    #[arg(long)]
    show_reasoning: bool,

    /// Print the estimated cost of this chat on stderr when a card matches.
    #[arg(long)]
    show_cost: bool,

    /// Print a JSON object with the answer, reasoning, model, usage, and
    /// estimate.
    #[arg(long)]
    json: bool,
}

fn base_url(cli: &Cli) -> String {
    cli.base_url
        .clone()
        .or_else(|| {
            std::env::var("PEARL_BASE_URL")
                .ok()
                .filter(|url| !url.trim().is_empty())
        })
        .unwrap_or_else(|| String::from("https://api.deepseek.com"))
}

fn prompt(cli: &Cli) -> Result<String> {
    if !cli.prompt.is_empty() {
        return Ok(cli.prompt.join(" "));
    }
    let mut stdin = std::io::stdin();
    if stdin.is_terminal() {
        bail!("give a prompt as an argument or pipe one on stdin");
    }
    let mut text = String::new();
    stdin
        .read_to_string(&mut text)
        .context("reading the prompt from stdin")?;
    if text.trim().is_empty() {
        bail!("the prompt from stdin was empty");
    }
    Ok(text)
}

fn protocol(cli: &Cli) -> Result<Protocol> {
    cli.protocol.parse::<Protocol>().map_err(anyhow::Error::msg)
}

fn effort(cli: &Cli) -> Result<Option<Effort>> {
    cli.effort
        .as_deref()
        .map(|word| {
            Effort::parse(word.trim()).ok_or_else(|| {
                anyhow!(
                    "unknown effort {word:?}; use off, minimal, low, medium, high, xhigh, or max"
                )
            })
        })
        .transpose()
}

fn dialect(cli: &Cli, endpoint: &str) -> Result<Dialect> {
    match cli.dialect.as_deref() {
        Some(word) => Dialect::parse(word.trim()).ok_or_else(|| {
            anyhow!(
                "unknown dialect {word:?}; use openai, silent, deepseek, qwen, glm, or anthropic"
            )
        }),
        None => {
            let house = auth::provider_name(&auth::host_of(endpoint));
            Ok(Dialect::for_house(&house))
        }
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn price_usage(usage: &pearl_provider::Usage) -> pearl_price::Usage {
    pearl_price::Usage {
        prompt_tokens: usage.prompt_tokens,
        completion_tokens: usage.completion_tokens,
        cached_tokens: usage.cached_tokens,
        image_parts: 0,
        rounds: 1,
        actual_usd_nano: usage.cost_nano_usd,
    }
}

fn estimate_cost(cli: &Cli, endpoint: &str, completion: &Completion) -> Option<String> {
    let text = std::fs::read_to_string(pearl_price::snapshot_path()).ok()?;
    let house = auth::provider_name(&auth::host_of(endpoint));
    let card = pearl_price::load_card(&text, &house, &cli.model)?;
    pearl_price::estimate(&card, &price_usage(&completion.usage), now_ms())
}

fn print_answer(cli: &Cli, completion: Completion, estimate: Option<&str>) -> Result<()> {
    if cli.show_reasoning {
        if let Some(reasoning) = &completion.reasoning {
            eprintln!("{reasoning}");
        }
    }
    if cli.show_cost {
        match estimate {
            Some(estimate) => eprintln!("cost: {estimate}"),
            None => eprintln!("cost: unavailable"),
        }
    }
    if cli.json {
        let usage = &completion.usage;
        let value = serde_json::json!({
            "model": completion.model,
            "content": completion.content,
            "reasoning": completion.reasoning,
            "usage": {
                "prompt_tokens": usage.prompt_tokens,
                "completion_tokens": usage.completion_tokens,
                "cached_tokens": usage.cached_tokens,
                "cost_nano_usd": usage.cost_nano_usd,
            },
            "estimate": estimate,
            "tool_calls": completion.tool_calls,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&value).context("serializing the answer")?
        );
    } else {
        print!("{}", completion.content);
        if !completion.content.ends_with('\n') {
            println!();
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let endpoint = base_url(&cli);
    let text = prompt(&cli)?;
    let effort = effort(&cli)?;
    let dialect = dialect(&cli, &endpoint)?;
    let protocol = protocol(&cli)?;

    let mut messages = Vec::new();
    if let Some(system) = &cli.system {
        messages.push(ChatMessage::new(Role::System, system.clone()));
    }
    messages.push(ChatMessage::new(Role::User, text));

    let request = CompletionRequest {
        model: cli.model.clone(),
        messages,
        tools: Vec::new(),
        effort,
        summary: None,
        dialect,
        window: cli.window,
    };

    let estimate_endpoint = endpoint.clone();
    let completion = Client::new(protocol, endpoint, String::new)
        .stream(request, &mut |_| {})
        .await
        .context("asking the model")?;
    let estimate = estimate_cost(&cli, &estimate_endpoint, &completion);
    print_answer(&cli, completion, estimate.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_prompt_words_when_the_prompt_is_read_then_they_are_joined() {
        let cli = Cli::try_parse_from(["pearl-chat", "hello", "world"]).unwrap();
        assert_eq!(prompt(&cli).unwrap(), "hello world");
    }

    #[test]
    fn given_each_protocol_name_when_it_is_parsed_then_the_facade_accepts_it() {
        for word in [
            "openai-chat-completions",
            "openai-responses",
            "anthropic-messages",
            "gemini-generate-content",
        ] {
            let cli = Cli::try_parse_from(["pearl-chat", "--protocol", word, "hi"]).unwrap();
            assert!(protocol(&cli).is_ok(), "{word} was refused");
        }
        let cli = Cli::try_parse_from(["pearl-chat", "--protocol", "unknown-proto", "hi"]).unwrap();
        assert!(protocol(&cli).is_err());
    }

    #[test]
    fn given_provider_usage_when_it_is_converted_then_the_price_usage_keeps_the_counts() {
        let usage = pearl_provider::Usage {
            prompt_tokens: 100,
            completion_tokens: 20,
            cost_nano_usd: Some(5000),
            cached_tokens: 40,
        };
        let price = price_usage(&usage);
        assert_eq!(price.prompt_tokens, 100);
        assert_eq!(price.completion_tokens, 20);
        assert_eq!(price.cached_tokens, 40);
        assert_eq!(price.rounds, 1);
        assert_eq!(price.actual_usd_nano, Some(5000));
    }

    #[test]
    fn given_an_unknown_effort_when_it_is_parsed_then_it_is_refused() {
        let cli = Cli::try_parse_from(["pearl-chat", "--effort", "deep", "hi"]).unwrap();
        assert!(effort(&cli).is_err());
    }

    #[test]
    fn given_no_dialect_when_it_is_resolved_then_the_house_decides() {
        let cli = Cli::try_parse_from(["pearl-chat", "hi"]).unwrap();
        assert_eq!(
            dialect(&cli, "https://api.deepseek.com").unwrap(),
            Dialect::DeepSeek
        );
        assert_eq!(
            dialect(&cli, "https://open.bigmodel.cn/api/paas/v4").unwrap(),
            Dialect::Glm
        );
    }

    #[test]
    fn given_an_explicit_dialect_when_it_is_resolved_then_it_wins() {
        let cli = Cli::try_parse_from(["pearl-chat", "--dialect", "qwen", "hi"]).unwrap();
        assert_eq!(
            dialect(&cli, "https://api.deepseek.com").unwrap(),
            Dialect::Qwen
        );
    }
}
