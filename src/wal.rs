use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::time::{Duration, Instant};

use crate::store::Store;

//WAL - Write-Ahead Log

#[derive(Serialize, Deserialize)]
struct WalEntry {
    op: String,
    key: String,
    value: Option<String>,
}

pub struct Wal {
    file: File,
    buffer: Vec<String>,
    last_flush: Instant,
    batch_size: usize,
    flush_interval: Duration,
}

impl Wal {
    //Opens/Creates the WAL file
    pub fn open(path: &str) -> std::io::Result<Self> {
        let file = OpenOptions::new().create(true).append(true).open(path)?;

        Ok(Wal {
            file,
            buffer: Vec::new(),
            last_flush: Instant::now(),
            batch_size: 1,
            flush_interval: Duration::ZERO,
        })
    }

    //APPEND(PUT, DELETE) -> Buffer -> Flush -> Append to WAL -> Sync WAL
    pub fn append_put(&mut self, key: &str, value: &str) -> std::io::Result<()> {
        let entry = WalEntry {
            op: "PUT".to_string(),
            key: key.to_string(),
            value: Some(value.to_string()),
        };
        self.append(entry)
    }

    pub fn append_delete(&mut self, key: &str) -> std::io::Result<()> {
        let entry = WalEntry {
            op: "DELETE".to_string(),
            key: key.to_string(),
            value: None,
        };
        self.append(entry)
    }

    fn append(&mut self, entry: WalEntry) -> std::io::Result<()> {
        let json = serde_json::to_string(&entry).unwrap();
        self.buffer.push(json);

        if self.should_flush() {
            self.flush()?;
        }
        Ok(())
    }

    fn should_flush(&self) -> bool {
        self.buffer.len() >= self.batch_size || self.last_flush.elapsed() >= self.flush_interval
    }

    pub fn flush(&mut self) -> std::io::Result<()> {
        for line in self.buffer.drain(..) {
            self.file.write_all(line.as_bytes())?;
            self.file.write_all(b"\n")?;
        }
        self.file.flush()?;
        self.file.sync_all()?;
        self.last_flush = Instant::now();
        Ok(())
    }
}

//Replays WAL to in-memory store
pub fn replay_wal(path: &str, store: &mut Store) -> std::io::Result<()> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        let entry: WalEntry = serde_json::from_str(&line).unwrap();

        match entry.op.as_str() {
            "PUT" => store.put(entry.key, entry.value.unwrap()),
            "DELETE" => {
                store.delete(&entry.key);
            }
            _ => {}
        }
    }
    Ok(())
}
