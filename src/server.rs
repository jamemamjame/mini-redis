use crate::resp::parse_resp;
use crate::store::Store;
use std::io::Write;
use std::sync::{
    Arc,   // (Atomic Reference Counted) allows multiple threads to share ownership.
    Mutex, // (Mutual Exclusion) ensures only one thread can modify the store at a time.
};
use std::thread;
use std::{io::Read, net::TcpListener};

pub fn run() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379")?;
    println!("Listening on 127.0.0.1:6379");

    let store = Arc::new(Mutex::new(Store::new()));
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
                    let mut store = store.lock().unwrap();
                    store.handle_command(&args, &mut stream);
                } else {
                    stream.write_all(b"-ERR invalid input\r\n");
                }
            }
        });
    }
    Ok(())
}
