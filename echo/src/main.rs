use serde::{Deserialize, Serialize};
use std::io::BufRead;
use std::io::stdin;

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
                let response = Response {
                    src: self.node_id.clone().unwrap(),
                    dest: message.src.clone(),
                    body: Reply {
                        msg_id: self.get_next_id(),
                        in_reply_to: msg_id,
                        kind: ReplyKind::InitOk,
                    },
                };

                let value = serde_json::to_value(response).unwrap();
                Some(value)
            }
            Body::Echo { msg_id, echo } => {
                let response = Response {
                    src: self.node_id.clone().unwrap(),
                    dest: message.src.clone(),
                    body: Reply {
                        msg_id: self.get_next_id(),
                        in_reply_to: msg_id,
                        kind: ReplyKind::EchoOk { echo },
                    },
                };

                let value = serde_json::to_value(response).unwrap();
                Some(value)
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Message {
    src: String,
    dest: String,
    body: Body,
}

#[derive(Deserialize, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case", tag = "type")]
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
#[derive(Serialize, Deserialize, Debug)]
struct Response {
    src: String,
    dest: String,
    body: Reply,
}
#[derive(Serialize, Deserialize, Debug)]
struct Reply {
    msg_id: u64,
    in_reply_to: u64,
    #[serde(flatten)]
    kind: ReplyKind,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ReplyKind {
    InitOk,
    EchoOk { echo: String },
    Error { code: u64, text: String },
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

    #[test]
    fn node_replies_with_correct_init_message() {
        let mut node = Node {
            node_id: Some("n1".to_string()),
            next_msg_id: 0,
        };
        let input = r#"{"src": "c1", "dest": "n1", "body": {"type": "init", "msg_id": 1, "node_id": "n1", "node_ids": []}}"#;
        let message: Message =
            serde_json::from_str(input).expect("Failed to conver input to Message type");

        let output = node
            .process(message)
            .expect("Node could not process message");
        println!("{}", output);
        assert_eq!(output["src"], "n1");
        assert_eq!(output["dest"], "c1");
        assert_eq!(output["body"]["type"], "init_ok");
        assert_eq!(output["body"]["in_reply_to"], serde_json::json!(1));
    }

    #[test]
    fn test_handle_line_function() {
        let mut node = Node {
            node_id: Some("n1".to_string()),
            next_msg_id: 0,
        };
        let input = r#"{"src": "c1", "dest": "n1", "body": {"type": "init", "msg_id": 1, "node_id": "n1", "node_ids": []}}"#;
    }
}
