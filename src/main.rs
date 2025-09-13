use std::io::Write;
use std::{io::Read, net::TcpListener};

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379")?;
    println!("Listening on 127.0.0.1:6379");

    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut buffer = [0; 512];
        let n = stream.read(&mut buffer)?;
        let input = &buffer[..n];

        // Try to parse RESP for PING
        if is_ping_command(input) {
            stream.write_all(b"+PONG\r\n")?;
        } else {
            stream.write_all(b"-ERR unknown command\r\n")?;
        }
    }
    Ok(())
}

fn is_ping_command(input: &[u8]) -> bool {
    let input_str = String::from_utf8_lossy(input);
    input_str.trim().to_uppercase().ends_with("PING")
}
