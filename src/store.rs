use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::time::{Duration, SystemTime};

#[derive(Serialize, Deserialize)]
pub struct Store {
    data: HashMap<String, (String, Option<SystemTime>)>,
}

impl Store {
    pub fn new() -> Self {
        if let Ok(mut file) = File::open("db.bin") {
            let mut contents = Vec::new();
            if file.read_to_end(&mut contents).is_ok() {
                if let Ok(data) = bincode::deserialize(&contents) {
                    return Store { data };
                }
            }
        }
        Store { data: HashMap::new() }
    }

    pub fn handle_command(&mut self, args: &[String], stream: &mut impl Write) -> std::io::Result<()> {
        if args.is_empty() {
            stream.write_all(b"-ERR empty command\r\n")?;
            return Ok(());
        }
        match args[0].to_uppercase().as_str() {
            "PING" => {
                stream.write_all(b"+PONG\r\n");
            }
            "ECHO" => {
                if args.len() == 2 {
                    let response = format!("${}\r\n{}\r\n", args[1].len(), args[1]);
                    stream.write_all(response.as_bytes());
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'echo' command\r\n");
                }
            }
            "SET" => {
                if args.len() == 3 {
                    self.data.insert(args[1].clone(), (args[2].clone(), None));
                    self.save();
                    stream.write_all(b"+OK\r\n");
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'set' command\r\n");
                }
            }
            "GET" => {
                if args.len() == 2 {
                    if let Some((value, expiry)) = self.data.get(&args[1]) {
                        // Check if expired
                        if let Some(expiry_time) = expiry {
                            if SystemTime::now() > *expiry_time {
                                self.data.remove(&args[1]);
                                stream.write_all(b"$-1\r\n");
                                return Ok(());
                            }
                        }
                        let response = format!("${}\r\n{}\r\n", value.len(), value);
                        stream.write_all(response.as_bytes());
                    } else {
                        stream.write_all(b"$-1\r\n"); // Null bulk string
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'get' command\r\n");
                }
            }
            "EXPIRE" => {
                if args.len() == 3 {
                    if let Some((value, _)) = self.data.get_mut(&args[1]) {
                        if let Ok(seconds) = args[2].parse::<u64>() {
                            let expiry = SystemTime::now() + Duration::from_secs(seconds);
                            *self.data.get_mut(&args[1]).unwrap() = (value.clone(), Some(expiry));
                            self.save();
                            stream.write_all(b":1\r\n");
                        }
                    } else {
                        stream.write_all(b":0\r\n"); // 0 means key not found
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'expire' command\r\n");
                }
            }
            "DEL" => {
                if args.len() == 2 {
                    if self.data.remove(&args[1]).is_some() {
                        self.save();
                        stream.write_all(b":1\r\n"); // 1 means key was deleted
                    } else {
                        stream.write_all(b":0\r\n"); // 0 means key did not exist
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'del' command\r\n");
                }
            }
            "INCR" => {
                if args.len() == 2 {
                    let entry = self.data.entry(args[1].clone()).or_insert(("0".to_string(), None));
                    let value_ref = &mut entry.0;
                    match value_ref.parse::<i64>() {
                        Ok(num) => {
                            let new_num = num + 1;
                            *value_ref = new_num.to_string();
                            self.save();
                            let response = format!(":{}\r\n", new_num);
                            stream.write_all(response.as_bytes());
                        }
                        Err(_) => {
                            stream.write_all(b"-ERR value is not an integer or out of range\r\n");
                        }
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'incr' command\r\n");
                }
            }
            "DECR" => {
                if args.len() == 2 {
                    let entry = self.data.entry(args[1].clone()).or_insert(("0".to_string(), None));
                    let value_ref = &mut entry.0;
                    match value_ref.parse::<i64>() {
                        Ok(num) => {
                            let new_num = num - 1;
                            *value_ref = new_num.to_string();
                            self.save();
                            let response = format!(":{}\r\n", new_num);
                            stream.write_all(response.as_bytes());
                        }
                        Err(_) => {
                            stream.write_all(b"-ERR value is not an integer or out of range\r\n");
                        }
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'decr' command\r\n");
                }
            }
            "SAVE" => {
                self.save();
                stream.write_all(b"+OK\r\n");
            }
            _ => {
                stream.write_all(b"-ERR unknown command\r\n");
            }
        }
        Ok(())
    }

    pub fn save(&self) {
        if let Ok(encoded) = bincode::serialize(&self.data) {
            std::fs::write("db.bin", encoded);
        }
    }
}
