use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{BufRead, stdin};

struct Node {
    node_id: String,
    next_msg_id: u64,
}

impl Node {
    fn new() -> Self {
        Node {
            node_id: String::new(),
            next_msg_id: 0,
        }
    }
    fn get_id(&mut self) -> u64 {
        self.next_msg_id += 1;
        self.next_msg_id
    }

    fn process(&mut self, msg: Message) {
        match msg.body {
            Body::Init {
                msg_id,
                node_id,
                node_ids: _,
            } => {
                self.node_id = node_id.clone();
                let reply = json!({
                    "src": self.node_id.clone(),
                    "dest": msg.src.clone(),
                    "body": {
                        "type": "init_ok".to_string(),
                        "in_reply_to": msg_id,

                    }
                });

                println!("{}", reply);
            }
            Body::Generate { msg_id } => {
                let reply = json!({
                    "src": self.node_id.clone(),
                    "dest": msg.src.clone(),
                    "body": {
                        "type": "generate_ok".to_string(),
                        "id": format!("{}-{}", self.get_id(), self.node_id.clone()),
                        "in_reply_to": msg_id,
                    }
                });
                println!("{}", reply);
            }
        }
    }
}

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
    Generate {
        msg_id: u64,
    },
}

fn main() {
    let stdin = stdin().lock();

    let mut node = Node::new();

    for line in stdin.lines() {
        let line = match line {
            Ok(n) => n,
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        };

        let message: Message = match serde_json::from_str(&line) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        };
        node.process(message);
    }
}
