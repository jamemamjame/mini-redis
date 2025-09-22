# mini-redis

A simple, async, in-memory Redis-like server written in Rust for learning and experimentation.

## ✨ Features

- Basic Redis commands: `SET`, `GET`, `DEL`, `INCR`, `DECR`, `EXPIRE`, `TTL`, `SETEX`, `PING`, `ECHO`
- Key expiration support
- Data persistence using Bincode (saves to `db.bin`)
- Async server using [Tokio](https://tokio.rs/)
- Multiple clients supported

## 🛠️ Getting Started

### 📦 Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)

### ▶️ Running the Server

```sh
cargo run
```
The server listens on 127.0.0.1:6379 by default.

### 💬 Using the Server

You can use [redis-cli](https://redis.io/docs/cli/) or `telnet` to connect to the server.:

```sh
redis-cli -p 6379
```
or
```sh
telnet 127.0.0.1 6379
```

Try commands like:
```
SET foo bar
GET foo
INCR counter
EXPIRE foo 10
TTL foo
SETEX temp 5 value
DEL foo
```
