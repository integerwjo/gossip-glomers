# echo_value

Same echo challenge as `../echo`, but the message body is parsed as a raw
`serde_json::Value` instead of an internally tagged enum.

## How it works

- `Message.body` is a `Value`.
- Dispatch uses `body.get("type").and_then(Value::as_str)`.
- Fields are read with `Value::as_str` / `Value::as_u64`, with `let ... else`
  to skip malformed messages.
- Replies are still built with `json!`.

This trades compile-time exhaustiveness for the ability to accept any message
shape without changing the type definition.
