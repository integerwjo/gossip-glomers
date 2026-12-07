use serde_json::json;
use std::io::BufRead;
use std::io::stdin;

use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Node {
    node_id: Option<String>,
    next_msg_id: u64,
}

impl Node {
    fn new() -> Self {
        Self {
            node_id: None,
            next_msg_id: 0,
        }
    }

    fn get_next_id(&mut self) -> u64 {
        self.next_msg_id += 1;
        self.next_msg_id
    }

    fn handle_line(&mut self, line: &str) -> Option<String> {
        let message: Message = match serde_json::from_str(line) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Bad Message: {}", e);
                return None;
            }
        };

        self.process(message).map(|v| v.to_string())
    }

    fn process(&mut self, message: Message) -> Option<serde_json::Value> {
        match message.body {
            Body::Init {
                msg_id,
                node_id,
                node_ids: _,
            } => {
                self.node_id = Some(node_id);
                let body = Reply::InitOk {
                    msg_id: self.get_next_id(),
                    in_reply_to: msg_id,
                };
                let reply = json!({
                        "src": self.node_id.as_ref().clone(),
                        "dest": message.src.clone(),
                        "body":body
                });

                Some(reply)
            }
            Body::Echo { msg_id, echo } => {
                let body = Reply::EchoOk {
                    msg_id: self.get_next_id(),
                    in_reply_to: msg_id,
                    echo: echo.clone(),
                };
                let reply = json!({
                    "src": self.node_id.as_ref().clone(),
                    "dest": message.src.clone(),
                    "body": body
                });

                Some(reply)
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
    Echo {
        msg_id: u64,
        echo: String,
    },
}
// in_reply_to -> message id which caused this error
#[derive(Serialize, Debug)]
#[serde(rename_all = "snake_case", tag = "type")]
enum Reply {
    InitOk {
        msg_id: u64,
        in_reply_to: u64,
    },
    EchoOk {
        msg_id: u64,
        in_reply_to: u64,
        echo: String,
    },
    Error {
        msg_id: u64,
        in_reply_to: u64,
        code: u64,
        text: String,
    },
}
fn main() {
    let mut node = Node::new();

    for line in stdin().lock().lines().map_while(Result::ok) {
        if let Some(out) = node.handle_line(&line) {
            println!("{}", out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_id_increment() {
        let mut node = Node::new();

        for i in 0..3 {
            assert_eq!(node.get_next_id(), i + 1);
        }
    }

    #[test]
    fn instantiate_node() {
        let node = Node {
            node_id: None,
            next_msg_id: 0,
        };
        assert_eq!(node, Node::new());
    }
    #[test]
    fn node_replies_with_correct_echo_message() {
        let mut node = Node {
            node_id: Some("n1".to_string()),
            next_msg_id: 0,
        };
        let input =
            r#"{"src": "c1", "dest": "n1", "body": {"type": "echo", "msg_id": 1, "echo": "hi"}}"#;
        let message: Message =
            serde_json::from_str(input).expect("Failed to conver input to Message type");

        let output = node
            .process(message)
            .expect("Node could not process message");
        println!("{}", output);
        assert_eq!(output["src"], "n1");
        assert_eq!(output["dest"], "c1");
        assert_eq!(output["body"]["type"], "echo_ok");
        assert_eq!(output["body"]["echo"], "hi");
        assert_eq!(output["body"]["in_reply_to"], serde_json::json!(1));
    }
}
