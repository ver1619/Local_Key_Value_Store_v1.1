use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{
    Arc, RwLock,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::thread;
use std::time::Duration;

mod command;
mod snapshot;
mod store;
mod wal;

use command::{execute_command, parse_command};
use snapshot::load_snapshot;
use store::Store;
use wal::{Wal, replay_wal};

const SNAPSHOT_FILE: &str = "data.json";
const WAL_FILE: &str = "data.wal";
const ADDR: &str = "127.0.0.1:4000";
const MAX_CLIENTS: usize = 4;

//KV server

fn handle_client(
    stream: TcpStream,
    store: Arc<RwLock<Store>>,
    wal: Arc<RwLock<Wal>>,
    running: Arc<AtomicBool>,
    active_clients: Arc<AtomicUsize>,
) {
    let reader = BufReader::new(stream.try_clone().expect("stream clone failed"));
    let mut reader = reader;
    let mut writer = stream;

    while running.load(Ordering::SeqCst) {
        let mut line = String::new();

        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let response = match parse_command(line) {
            Err(e) => format!("{e}\n\n"),
            Ok(cmd) => {
                let mut store = store.write().unwrap();
                let mut wal = wal.write().unwrap();
                execute_command(cmd, &mut store, &mut wal)
            }
        };

        if writer.write_all(response.as_bytes()).is_err() {
            break;
        }
        let _ = writer.flush();
    }

    // Client disconnected → free slot
    active_clients.fetch_sub(1, Ordering::SeqCst);
}

fn main() {
    let running = Arc::new(AtomicBool::new(true));
    let active_clients = Arc::new(AtomicUsize::new(0));

    {
        let running = Arc::clone(&running);
        ctrlc::set_handler(move || {
            eprintln!("Shutting down gracefully...");
            running.store(false, Ordering::SeqCst);
        })
        .expect("error setting Ctrl-C handler");
    }

    let mut store = if Path::new(SNAPSHOT_FILE).exists() {
        load_snapshot(SNAPSHOT_FILE).unwrap()
    } else {
        Store::new()
    };

    if Path::new(WAL_FILE).exists() {
        replay_wal(WAL_FILE, &mut store).unwrap();
    }

    let store = Arc::new(RwLock::new(store));
    let wal = Arc::new(RwLock::new(
        Wal::open(WAL_FILE).expect("failed to open WAL"),
    ));

    let listener = match TcpListener::bind(ADDR) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("KV server already running on {} ({})", ADDR, e);
            return;
        }
    };

    listener.set_nonblocking(true).expect("nonblocking failed");

    println!(
        "KV server listening on {} (max clients = {})",
        ADDR, MAX_CLIENTS
    );

    while running.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let current = active_clients.load(Ordering::SeqCst);

                if current >= MAX_CLIENTS {
                    let _ = stream.write_all(b"SERVER IS BUSY\n\n");
                    let _ = stream.flush();
                    drop(stream); // REJECT connection if max clients are reached(4)
                    continue;
                }

                active_clients.fetch_add(1, Ordering::SeqCst);

                let store = Arc::clone(&store);
                let wal = Arc::clone(&wal);
                let running = Arc::clone(&running);
                let active_clients = Arc::clone(&active_clients);

                thread::spawn(move || {
                    handle_client(stream, store, wal, running, active_clients);
                });
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(_) => break,
        }
    }

    {
        let mut wal = wal.write().unwrap();
        let _ = wal.flush();
    }

    println!("Server stopped cleanly."); //SERVER STOPPED when Ctrl-C is pressed
}
