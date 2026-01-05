use crate::snapshot::save_snapshot;
use crate::store::Store;
use crate::wal::Wal;

//Logical Validation and Execution Layer for Commands
#[derive(Debug)]
pub enum Command {
    Put { key: String, value: String },
    Get { key: String },
    Delete { key: String },
    Save,
}

pub fn parse_command(line: &str) -> Result<Command, String> {
    let line = line.trim();

    if line.starts_with("PUT ") {
        if !line.contains(" : ") {
            return Err("error: PUT <key> : <value>".to_string());
        }

        let parts: Vec<&str> = line.splitn(2, " : ").collect();
        let left = parts[0].trim();
        let value = parts[1].trim();

        let left_parts: Vec<&str> = left.split_whitespace().collect();
        if left_parts.len() != 2 || value.is_empty() {
            return Err("error: PUT <key> : <value>".to_string());
        }

        return Ok(Command::Put {
            key: left_parts[1].to_string(),
            value: value.to_string(),
        });
    }

    let parts: Vec<&str> = line.split_whitespace().collect();

    match parts.as_slice() {
        ["GET", key] => Ok(Command::Get {
            key: key.to_string(),
        }),

        ["DELETE", key] => Ok(Command::Delete {
            key: key.to_string(),
        }),

        ["SAVE"] => Ok(Command::Save),

        _ => Err("error: unknown command".to_string()),
    }
}

pub fn execute_command(cmd: Command, store: &mut Store, wal: &mut Wal) -> String {
    match cmd {
        Command::Put { key, value } => {
            if wal.append_put(&key, &value).is_err() {
                return "error: WAL failure\n\n".to_string();
            }
            store.put(key, value);
            "OK\n\n".to_string()
        }

        Command::Get { key } => match store.get(&key) {
            Some(v) => format!("{v}\n\n"),
            None => "not found\n\n".to_string(),
        },

        Command::Delete { key } => {
            if wal.append_delete(&key).is_err() {
                return "error: WAL failure\n\n".to_string();
            }
            if store.delete(&key) {
                "OK\n\n".to_string()
            } else {
                "not found\n\n".to_string()
            }
        }

        Command::Save => {
            if save_snapshot(store, "data.json").is_err() {
                return "error: snapshot failed\n\n".to_string();
            }
            if wal.flush().is_err() {
                return "error: WAL flush failed\n\n".to_string();
            }
            "snapshot saved\n\n".to_string()
        }
    }
}
