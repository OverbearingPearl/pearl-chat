# pearl-chat

Non-interactive communication with a model over a provider protocol.

`pearl-chat` is the CLI sibling of `pearl-agent`: it sends one request and
prints the answer, reading the prompt from arguments or standard input. It
uses the shared PEARL provider contract and protocol crates, so credentials,
endpoint resolution, and request semantics match the agent.

Supported protocols: `openai-chat-completions` (default), `openai-responses`,
`anthropic-messages`, and `gemini-generate-content`.

With a shared price snapshot, `--show-cost` prints the estimated cost of the
chat on stderr, and `--json` includes it in the answer object. The snapshot is
the one managed by `pearl-price` and `pearl-agent price --allow-network`.

Part of the [PEARL](https://github.com/OverbearingPearl/pearl-agent) family.
