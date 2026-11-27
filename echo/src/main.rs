use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{BufRead, stdin};

#[derive(Serialize, Deserialize, Debug)]
struct Message {
    src: String,
    #[serde(default)]
    dest: String,
    body: Body,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
enum Body {
    #[serde(rename = "init")]
    Init {
        msg_id: u64,
        node_id: String,
        node_ids: Vec<String>,
    },
    #[serde(rename = "echo")]
    Echo { msg_id: u64, echo: String },
}

fn main() {
    let stdin = stdin().lock();
    let mut msg_id = 0u64;
    let mut node_id: Option<String> = None;

    for line in stdin.lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        };

        let mut next_msg_id = || {
            msg_id += 1;
            msg_id
        };

        let Message { src, body, .. } = match serde_json::from_str(&line) {
            Ok(message) => message,
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        };

        match body {
            Body::Init {
                msg_id: request_id,
                node_id: id,
                node_ids: _,
            } => {
                node_id = Some(id.clone());
                let reply = json!({
                    "src": id,
                    "dest": src,
                    "body": {
                        "type": "init_ok",
                        "in_reply_to": request_id,
                        "msg_id": next_msg_id(),
                    }
                });
                println!("{}", reply);
            }
            Body::Echo {
                msg_id: request_id,
                echo,
            } => {
                let reply = json!({
                    "src": node_id.as_ref(),
                    "dest": src,
                    "body": {
                        "type": "echo_ok",
                        "in_reply_to": request_id,
                        "msg_id": next_msg_id(),
                        "echo": echo,
                    }
                });
                println!("{}", reply);
            }
        }
    }
}
