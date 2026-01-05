use std::fs;
use std::io::Write;

use crate::store::Store;

//Snapshot persistence layer

const TMP_FILE: &str = "data.json.tmp";

pub fn save_snapshot(store: &Store, path: &str) -> std::io::Result<()> {
    let json = serde_json::to_vec_pretty(store).unwrap();

    let mut tmp = fs::File::create(TMP_FILE)?;
    tmp.write_all(&json)?;
    tmp.flush()?;
    tmp.sync_all()?;

    fs::rename(TMP_FILE, path)?;
    Ok(())
}

pub fn load_snapshot(path: &str) -> std::io::Result<Store> {
    let data = fs::read(path)?;
    let store: Store = serde_json::from_slice(&data).unwrap();
    Ok(store)
}
