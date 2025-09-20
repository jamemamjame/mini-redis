mod resp;
mod server;
mod store;

fn main() -> std::io::Result<()> {
    server::run()
}
