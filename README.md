# *Local Key-Value Store v1.1*

A simple, crash-safe local key-value store built using **Rust** for the server & storage engine and **Go** for the CLI client.
This project demonstrates core storage-engine and database internals such as:
- Write-Ahead Logging (WAL)
- Atomic snapshot persistence
- Crash recovery
- Concurrent client handling

The project is designed as a learning demonstration, inspired by concepts used in systems like Redis and LSM-tree–based databases.

---

### Project Structure

```
kvstore/
├── go-cli/              # Go-based interactive CLI client
│   ├── main.go
│   ├── parser.go
│   ├── response.go
│   ├── help.go
│   └── ui.go
│
├── src/                 # Rust KV server + storage engine
│   ├── main.rs          # TCP server entry point
│   ├── command.rs       # Command parsing & execution
│   ├── store.rs         # In-memory key-value store
│   ├── wal.rs           # Write-Ahead Log (WAL)
│   └── snapshot.rs      # Snapshot persistence
│
├── data.json            # Snapshot file (runtime)
├── data.wal             # WAL file (runtime)
├── run.sh               # Server + CLI launcher
├── Cargo.toml
└── .gitignore
```

---
### Architecture Overview
**GO CLI** 
- Interactive terminal interface
- Validates user-input (command syntax)
- Sends commands to the RUST server over TCP
- Display responses<br>

CLI does not manage data or durability

**RUST Server**
- TCP-based concurrent server
- Handles multiple client connections
- Enforces a maximum number of clients **(4)**
- Owns all storage logic
- Ensures durability and crash safety<br>

All correctness (data, durability) guarantees come from the Rust server

---

### Storage Design
- In-memory store: HashMap<String, String>
- Write-Ahead Log (WAL):
    - Append-only, sequential
    - Written before any in-memory mutation
- Snapshot:
    - Full-state JSON snapshot
    - Used as recovery baseline

 ### Crash Recovery 
 - Load snapshot (JSON)
 - Replay WAL entries after JSON snapshot
 - Snapshot + WAL restores exact state
 - On restart : `Load snapshot -> Replay WAL -> State restored`

---

**NOTE** : WAL appends all write operations and replays on restart for recovery. In this project, the WAL entries are not truncated after `SAVE`, although entries prior to the snapshot are redundant.

**Requirements**
- RUST (stable, edition 2024)
- GO 1.22+
- Linux / macOS / WSL (for `run.sh`)

---

**Operations/Commands:**

- `HELP`                    - For command help
- `PUT < key > : < value >` - Store data<br>
- `GET < key >`             - Fetch data<br>
- `SAVE`                    - Persist/Save data<br>
- `DELETE < key >`          - Delete data<br>
- `EXIT`                    - Exit the program<br>

---
### How to RUN
**1. Start Server and CLI**
```
./run.sh
```
This script:
- Starts the Rust server
- Starts GO CLI when server is ready
- Shuts down cleanly when exit (CTRL+C)<br>

**Terminal Output:**
```rust
Starting KV server...
Waiting for server to be ready...
KV server listening on 127.0.0.1:4000 (max clients = 4)
Server is ready.
Starting CLI...
KVStore CLI
Type HELP for available commands
kvstore (connected) >
```
**2. Server Details**
- Server listens on:
```
127.0.0.1:4000
```
- Maximum concurrent clients: **4**<br>

**Terminal Output**:
```rust
KV server already running on 127.0.0.1:4000
Starting CLI...
KVStore CLI
Type HELP for available commands
kvstore (connected) >  
```
- If more clients try to connect:
```
SERVER IS BUSY
```
**3. Example Session:**
```rust
kvstore (connected) > PUT user1 : Raju
OK
kvstore (connected) > PUT user2 : Donald
OK
kvstore (connected) > GET user1
Raju
kvstore (connected) > DELETE user1
OK
kvstore (connected) > GET user1
not found
kvstore (connected) > HELP
PUT <key> : <value>    store or overwrite a value
GET <key>              retrieve a single value
DELETE <key>           remove a key
SAVE                   persist data to disk
HELP                   show this help
EXIT                   exit the CLI
kvstore (connected) > SAVE
snapshot saved
kvstore (connected) > SHOW
error: unknown command
kvstore (connected) > PUT key :
error: PUT <key> : <value>
kvstore (connected) > EXIT

Shutting down...
```
**4. Starting server through `cargo` command**
```
cargo run
```
**Terminal Output:**
```rust
Finished dev profile [unoptimized + debuginfo] target(s) in 0.06s
     Running target/debug/kvstore
KV server listening on 127.0.0.1:4000 (max clients = 4)
```
**5. Gracefull Shutdown on CTRL + C**
```rust
KV server listening on 127.0.0.1:4000 (max clients = 4)
^CShutting down gracefully...
Server stopped cleanly.
```
---

**Atomic Snapshot (JSON):**
```json
{
  "data": {
    "user2": "Donald"
  }
}
```

**WAL(Append-Only)**:
```json
{"op":"PUT","key":"user1","value":"Raju"}
{"op":"PUT","key":"user2","value":"Donald"}
{"op":"DELETE","key":"user1","value":null}
```

