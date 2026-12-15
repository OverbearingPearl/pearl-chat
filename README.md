# pearl-chat

Non-interactive communication with a model over a provider protocol.

`pearl-chat` is the CLI sibling of `pearl-agent`: it sends one request and
prints the answer, reading the prompt from arguments or standard input. It
uses the shared PEARL provider contract and protocol crates, so credentials,
endpoint resolution, and request semantics match the agent.

Supported protocols: `openai-chat-completions` (default), `openai-responses`,
`anthropic-messages`, and `gemini-generate-content`.

Part of the [PEARL](https://github.com/OverbearingPearl/pearl-agent) family.
