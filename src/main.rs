use ctrlc;
use std::sync::Arc;
use store::Store;
use tokio::sync::Mutex;

mod resp;
mod server;
mod store;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let store = Arc::new(Mutex::new(Store::new()));
    let store_clone = Arc::clone(&store);

    ctrlc::set_handler(move || {
        let store = futures::executor::block_on(store_clone.lock());
        store.save_sync();
        println!("Database saved. Exiting.");
        std::process::exit(0);
    })
    .expect("Error setting Ctrl-C handler");

    server::run(store).await
}
