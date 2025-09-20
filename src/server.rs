use crate::resp::parse_resp;
use crate::store::Store;
use std::sync::Arc; // (Atomic Reference Counted) allows multiple threads to share ownership.
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex; // (Mutual Exclusion) ensures only one thread can modify the store at a time.

pub async fn run(store: Arc<Mutex<Store>>) -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379").await?;
    println!("Listening on 127.0.0.1:6379");

    loop {
        let (mut socket, _) = listener.accept().await?;
        let store = Arc::clone(&store);

        tokio::spawn(async move {
            let mut buffer = [0; 512];
            loop {
                let n = match socket.read(&mut buffer).await {
                    Ok(0) => break, // Connection closed
                    Ok(n) => n,
                    Err(_) => break,
                };
                let input = &buffer[..n];

                if let Some(args) = parse_resp(input) {
                    let mut store = store.lock().await;
                    // You may want to make handle_command async in the future
                    let _ = store.handle_command(&args, &mut socket).await;
                } else {
                    let _ = socket.write_all(b"-ERR invalid input\r\n").await;
                }
            }
        });
    }
}
