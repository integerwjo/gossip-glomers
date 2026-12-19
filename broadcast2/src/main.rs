use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::HashMap,
    io::{BufRead, stdin},
};

#[derive(Serialize, Deserialize, Debug)]
struct Node {
    node_id: String,
    node_ids: Vec<String>,
    received_messages: Vec<u64>,
}

impl Node {
    fn new() -> Self {
        Self {
            node_id: String::new(),
            node_ids: Vec::new(),
            received_messages: Vec::new(),
        }
    }
    fn process(&mut self, message: Message) {
        let message_source = message.src.clone();
        match message.body {
            Body::Init {
                msg_id,
                node_id,
                node_ids,
            } => {
                self.node_id = node_id;
                self.node_ids = node_ids;
                let reply = json!({
                    "src": self.node_id.clone(),
                    "dest":message_source.clone(),
                    "body": {
                        "type": "init_ok",
                        "in_reply_to": msg_id,
                    }
                });

                println!("{}", reply);
            }
            Body::Broadcast { message, msg_id } => {
                self.received_messages.push(message);

                let reply = json!({
                    "src": self.node_id.clone(),
                    "dest": message_source.clone(),
                    "body": {
                        "in_reply_to":msg_id,
                        "type": "broadcast_ok",
                    }
                });
                println!("{}", reply);
            }
            Body::Topology {
                topology: _,
                msg_id,
            } => {
                let reply = json!({
                    "src": self.node_id.clone(),
                    "dest": message_source.clone(),
                    "body": {
                        "in_reply_to": msg_id,
                        "type": "topology_ok",
                    }
                });

                println!("{}", reply);
            }
            Body::Read { msg_id } => {
                let reply = json!({
                    "src": self.node_id.clone(),
                    "dest": message_source.clone(),
                    "body": {
                        "in_reply_to": msg_id,
                        "type": "read_ok",
                        "messages": self.received_messages,
                    }
                });
                println!("{}", reply);
            }
        }
    }
}
struct Response {
    msg_id: u64,
    in_reply_to: String,
    body: Reply,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "snake_case", tag = "type")]
enum Reply {
    InitOk,
    BroadcastOk,
}

#[derive(Serialize, Deserialize, Debug)]
struct Message {
    src: String,
    dest: String,
    body: Body,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "snake_case", tag = "type")]
enum Body {
    Init {
        msg_id: u64,
        node_id: String,
        node_ids: Vec<String>,
    },

    Broadcast {
        message: u64,
        msg_id: u64,
    },
    Topology {
        msg_id: u64,
        topology: HashMap<String, Vec<String>>,
    },
    Read {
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

        let line = match serde_json::from_str(&line) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        };

        node.process(line);
    }
}
