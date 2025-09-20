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
        let handle = tokio::runtime::Handle::current();
        handle.block_on(async {
            let store = store_clone.lock().await;
            store.save().await;
        });
        println!("Database saved. Exiting.");
        std::process::exit(0);
    })
    .expect("Error setting Ctrl-C handler");

    server::run(store).await
}
