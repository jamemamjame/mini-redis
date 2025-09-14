use std::collections::HashMap;
use std::io::Write;
use std::sync::{
    Arc,   // (Atomic Reference Counted) allows multiple threads to share ownership.
    Mutex, // (Mutual Exclusion) ensures only one thread can modify the store at a time.
};
use std::thread;
use std::{io::Read, net::TcpListener};

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379")?;
    println!("Listening on 127.0.0.1:6379");

    // Shared, thread-safe in-memory store
    let store = Arc::new(Mutex::new(HashMap::new()));

    for stream in listener.incoming() {
        let mut stream = stream?;
        let store = Arc::clone(&store);

        thread::spawn(move || {
            let mut buffer = [0; 512];
            loop {
                let n = match stream.read(&mut buffer) {
                    Ok(0) => break, // Connection closed
                    Ok(n) => n,
                    Err(_) => break,
                };
                let input = &buffer[..n];
                
                if let Some(args) = parse_resp(input) {
                    if args.len() > 0 {
                        match args[0].to_uppercase().as_str() {
                            "PING" => {
                                let _ = stream.write_all(b"+PONG\r\n");
                            }
                            "ECHO" => {
                                if args.len() == 2 {
                                    let response = format!("${}\r\n{}\r\n", args[1].len(), args[1]);
                                    let _ = stream.write_all(response.as_bytes());
                                } else {
                                    let _ = stream.write_all(
                                        b"-ERR wrong number of arguments for 'echo' command\r\n",
                                    );
                                }
                            }
                            "SET" => {
                                if args.len() == 3 {
                                    let mut store = store.lock().unwrap();
                                    store.insert(args[1].clone(), args[2].clone());
                                    let _ = stream.write_all(b"+OK\r\n");
                                } else {
                                    let _ = stream.write_all(
                                        b"-ERR wrong number of arguments for 'set' command\r\n",
                                    );
                                }
                            }
                            "GET" => {
                                if args.len() == 2 {
                                    let store = store.lock().unwrap();
                                    if let Some(value) = store.get(&args[1]) {
                                        let response = format!("${}\r\n{}\r\n", value.len(), value);
                                        let _ = stream.write_all(response.as_bytes());
                                    } else {
                                        let _ = stream.write_all(b"$-1\r\n");
                                        // Null bulk string
                                    }
                                } else {
                                    let _ = stream.write_all(
                                        b"-ERR wrong number of arguments for 'get' command\r\n",
                                    );
                                }
                            }
                            _ => {
                                let _ = stream.write_all(b"-ERR unknown command\r\n");
                            }
                        }
                    }
                } else {
                    let _ = stream.write_all(b"-ERR invalid input\r\n");
                }
            }
        });
    }
    Ok(())
}

// Very basic RESP array and bulk string parser
fn parse_resp(input: &[u8]) -> Option<Vec<String>> {
    // Example, client send: *2\r\n$4\r\nECHO\r\n$5\r\nhello\r\n
    let input = std::str::from_utf8(input).ok()?;
    let mut lines = input.split("\r\n").filter(|l| !l.is_empty());

    let first = lines.next()?;
    if !first.starts_with('*') {
        // Not an array
        return None;
    }

    let num_elements: usize = first[1..].parse().ok()?;
    let mut result = Vec::with_capacity(num_elements);

    while let Some(line) = lines.next() {
        if line.starts_with("$") {
            let len: usize = line[1..].parse().ok()?;
            if let Some(data) = lines.next() {
                if data.len() == len {
                    result.push(data.to_string());
                } else {
                    return None; // Length mismatch
                }
            }
        }
    }
    if result.len() == num_elements {
        Some(result)
    } else {
        None
    }
}
