use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{BufRead, stdin};

#[derive(Deserialize)]
struct Message {
    src: String,
    #[serde(default, rename = "dest")]
    _dest: String,
    body: Value,
}

fn main() {
    let stdin = stdin().lock();
    let mut msg_id = 0u64;
    let mut node_id: Option<String> = None;
    let mut next_msg_id = || {
        msg_id += 1;
        msg_id
    };

    for line in stdin.lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("{e}");
                continue;
            }
        };

        let Message { src, body, .. } = match serde_json::from_str::<Message>(&line) {
            Ok(message) => message,
            Err(e) => {
                eprintln!("{e}");
                continue;
            }
        };

        let Some(kind) = body.get("type").and_then(Value::as_str) else {
            eprintln!("missing or invalid body.type: {body}");
            continue;
        };

        let Some(request_id) = body.get("msg_id").and_then(Value::as_u64) else {
            eprintln!("missing or invalid body.msg_id: {body}");
            continue;
        };

        let reply_body = match kind {
            "init" => {
                let Some(id) = body.get("node_id").and_then(Value::as_str) else {
                    eprintln!("missing or invalid body.node_id: {body}");
                    continue;
                };
                node_id = Some(id.to_owned());
                json!({
                    "type": "init_ok",
                    "in_reply_to": request_id,
                    "msg_id": next_msg_id(),
                })
            }
            "echo" => {
                let Some(echo) = body.get("echo").and_then(Value::as_str) else {
                    eprintln!("missing or invalid body.echo: {body}");
                    continue;
                };
                json!({
                    "type": "echo_ok",
                    "in_reply_to": request_id,
                    "msg_id": next_msg_id(),
                    "echo": echo,
                })
            }
            other => {
                eprintln!("unhandled message type: {other}");
                continue;
            }
        };

        let reply = json!({
            "src": node_id.as_ref(),
            "dest": src,
            "body": reply_body,
        });
        println!("{reply}");
    }
}
