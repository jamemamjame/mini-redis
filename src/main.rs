use ctrlc;
use std::sync::{Arc, Mutex};
use store::Store;

mod resp;
mod server;
mod store;

fn main() -> std::io::Result<()> {
    let store = Arc::new(Mutex::new(Store::new()));
    let store_clone = Arc::clone(&store);

    ctrlc::set_handler(move || {
        let store = store_clone.lock().unwrap();
        store.save();
        println!("Database saved. Exiting.");
        std::process::exit(0);
    })
    .expect("Error setting Ctrl-C handler");

    server::run(store)
}
