use core::borrow;
use serde_json::json;
use std::io::BufRead;
use std::io::stdin;

use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug)]
struct Message {
    src: String,
    dest: String,
    body: Body,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Body {
    Init {
        msg_id: u64,
        node_id: String,
        node_ids: Vec<String>,
    },
    Echo {
        msg_id: u64,
        echo: String,
    },
    InitOk {
        in_reply_to: u64,
    },
    Error {
        in_reply_to: u64,
        code: u64,
        text: String,
    },
}
// in_reply_to -> message id which caused this error

fn main() {
    // To be included as source for all messages that this node sends
    let mut this_node_id: Option<String> = None;
    let mut msg_id = 0;

    let mut get_msg_id = || {
        msg_id += 1;
        msg_id
    };
    let stdin = stdin().lock();
    for line in stdin.lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("{:?}", e);
                continue;
            }
        };

        let message: Message = match serde_json::from_str(&line) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("{:?}", e);
                continue;
            }
        };

        match message.body {
            Body::Init {
                msg_id,
                node_id,
                node_ids,
            } => {
                this_node_id = Some(node_id);
                let reply = json!({
                    "src": this_node_id.as_ref().unwrap().clone(),
                    "dest": message.src.clone(),
                    "body": {
                        "msg_id": get_msg_id(),
                        "in_reply_to": msg_id,
                        "type": "init_ok".to_string(),
                    }
                });
                println!("{}", reply);
            }
            Body::Echo { msg_id, echo } => {
                let reply = json!({
                    "src": &this_node_id.as_ref().unwrap().clone(),
                    "dest": message.src.clone(),
                    "body": {
                        "msg_id": get_msg_id(),
                        "type": "echo_ok",
                        "in_reply_to": msg_id,
                        "echo": echo.clone(),
                    }
                });
                println!("{}", reply);
            }
            _ => {
                eprintln!("Unexpected message structure");
            }
        }
    }
}
