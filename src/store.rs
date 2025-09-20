use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::time::SystemTime;
use tokio::io::AsyncWriteExt;

#[derive(Serialize, Deserialize)]
pub struct Store {
    data: HashMap<String, (String, Option<u64>)>,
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

    pub async fn handle_command<W: AsyncWriteExt + Unpin>(&mut self, args: &[String], stream: &mut W) -> std::io::Result<()> {
        if args.is_empty() {
            stream.write_all(b"-ERR empty command\r\n").await?;
            return Ok(());
        }
        match args[0].to_uppercase().as_str() {
            "PING" => {
                stream.write_all(b"+PONG\r\n").await?;
            }
            "ECHO" => {
                if args.len() == 2 {
                    let response = format!("${}\r\n{}\r\n", args[1].len(), args[1]);
                    stream.write_all(response.as_bytes()).await?;
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'echo' command\r\n").await?;
                }
            }
            "SET" => {
                if args.len() == 3 {
                    self.data.insert(args[1].clone(), (args[2].clone(), None));
                    self.save().await;
                    stream.write_all(b"+OK\r\n").await?;
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'set' command\r\n").await?;
                }
            }
            "GET" => {
                if args.len() == 2 {
                    if let Some((value, expiry)) = self.data.get(&args[1]) {
                        // Check if expired
                        if let Some(expiry_time) = expiry {
                            let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
                            if now > *expiry_time {
                                self.data.remove(&args[1]);
                                stream.write_all(b"$-1\r\n").await?;
                                return Ok(());
                            }
                        }
                        let response = format!("${}\r\n{}\r\n", value.len(), value);
                        stream.write_all(response.as_bytes()).await?;
                    } else {
                        stream.write_all(b"$-1\r\n").await?; // Null bulk string
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'get' command\r\n").await?;
                }
            }
            "EXPIRE" => {
                if args.len() == 3 {
                    if let Some((value, _)) = self.data.get_mut(&args[1]) {
                        if let Ok(seconds) = args[2].parse::<u64>() {
                            let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
                            let expiry = now + seconds;
                            *self.data.get_mut(&args[1]).unwrap() = (value.clone(), Some(expiry));
                            self.save().await;
                            stream.write_all(b":1\r\n").await?;
                        }
                    } else {
                        stream.write_all(b":0\r\n").await?; // 0 means key not found
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'expire' command\r\n").await?;
                }
            }
            "DEL" => {
                if args.len() == 2 {
                    if self.data.remove(&args[1]).is_some() {
                        self.save().await;
                        stream.write_all(b":1\r\n").await?; // 1 means key was deleted
                    } else {
                        stream.write_all(b":0\r\n").await?; // 0 means key did not exist
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'del' command\r\n").await?;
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
                            self.save().await;
                            let response = format!(":{}\r\n", new_num);
                            stream.write_all(response.as_bytes()).await?;
                        }
                        Err(_) => {
                            stream.write_all(b"-ERR value is not an integer or out of range\r\n").await?;
                        }
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'incr' command\r\n").await?;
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
                            self.save().await;
                            let response = format!(":{}\r\n", new_num);
                            stream.write_all(response.as_bytes()).await?;
                        }
                        Err(_) => {
                            stream.write_all(b"-ERR value is not an integer or out of range\r\n").await?;
                        }
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'decr' command\r\n").await?;
                }
            }
            "SAVE" => {
                self.save().await;
                stream.write_all(b"+OK\r\n").await?;
            }
            "TTL" => {
                /*
                -1 if the key exists but has no expiry
                -2 if the key does not exist
                 */
                if args.len() == 2 {
                    if let Some((_, expiry)) = self.data.get(&args[1]) {
                        if let Some(expiry_time) = expiry {
                            let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
                            if now > *expiry_time {
                                self.data.remove(&args[1]);
                                let _ = stream.write_all(b":-2\r\n").await;
                            } else {
                                let ttl = (*expiry_time - now).max(0);
                                let response = format!(":{}\r\n", ttl);
                                stream.write_all(response.as_bytes()).await?
                            }
                        } else {
                            stream.write_all(b":-1\r\n").await?;
                        }
                    } else {
                        stream.write_all(b":-2\r\n").await?;
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'ttl' command\r\n").await?;
                }
            }
            "SETEX" => {
                if args.len() == 4 {
                    if let Ok(seconds) = args[2].parse::<u64>() {
                        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
                        let expiry = now + seconds;
                        self.data.insert(args[1].clone(), (args[3].clone(), Some(expiry)));
                        self.save().await;
                        stream.write_all(b"+OK\r\n").await?;
                    } else {
                        stream.write_all(b"-ERR invalid expire time\r\n").await?;
                    }
                } else {
                    stream.write_all(b"-ERR wrong number of arguments for 'setex' command\r\n").await?;
                }
            }
            _ => {
                stream.write_all(b"-ERR unknown command\r\n").await?;
            }
        }
        Ok(())
    }

    pub async fn save(&self) {
        if let Ok(encoded) = bincode::serialize(&self.data) {
            let _ = tokio::fs::write("db.bin", encoded).await;
        }
    }

    pub fn save_sync(&self) {
        if let Ok(encoded) = bincode::serialize(&self.data) {
            let _ = std::fs::write("db.bin", encoded);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_set_and_get() {
        let mut store = Store {
            data: std::collections::HashMap::new(),
        };
        let mut buf = Vec::new();
        store.handle_command(&vec!["SET".into(), "foo".into(), "bar".into()], &mut buf).await.unwrap();
        buf.clear();
        store.handle_command(&vec!["GET".into(), "foo".into()], &mut buf).await.unwrap();
        let response = String::from_utf8_lossy(&buf);
        assert!(response.contains("bar"));
    }
}
