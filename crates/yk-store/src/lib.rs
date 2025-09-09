//! yk-store: stockage clé/valeur + content-addressed (BLAKE3)

use blake3::Hasher;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[cfg(feature = "rocksdb")]
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("RocksDB not enabled")] 
    RocksDisabled,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Key(pub Vec<u8>);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cid(pub [u8; 32]);

pub enum Backend {
    Memory,
    #[cfg(feature = "rocksdb")]
    Rocks,
}

pub struct Store {
    backend: Backend,
    mem: std::sync::Mutex<HashMap<Vec<u8>, Vec<u8>>>,
    #[cfg(feature = "rocksdb")]
    db: Option<rocksdb::DB>,
}

impl Store {
    pub fn open_in_memory() -> Self {
        Self { backend: Backend::Memory, mem: Default::default(), #[cfg(feature = "rocksdb")] db: None }
    }

    #[cfg(feature = "rocksdb")]
    pub fn open_rocksdb<P: AsRef<Path>>(path: P) -> Result<Self, StoreError> {
        let db = rocksdb::DB::open_default(path).map_err(|_e| StoreError::RocksDisabled)?;
        Ok(Self { backend: Backend::Rocks, mem: Default::default(), db: Some(db) })
    }

    pub fn put(&self, key: &[u8], val: &[u8]) {
        match self.backend {
            Backend::Memory => {
                self.mem.lock().unwrap().insert(key.to_vec(), val.to_vec());
            }
            #[cfg(feature = "rocksdb")]
            Backend::Rocks => {
                if let Some(db) = &self.db {
                    let _ = db.put(key, val);
                }
            }
        }
    }

    pub fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        match self.backend {
            Backend::Memory => self.mem.lock().unwrap().get(key).cloned(),
            #[cfg(feature = "rocksdb")]
            Backend::Rocks => self.db.as_ref().and_then(|db| db.get(key).ok().flatten()),
        }
    }

    pub fn put_blob(&self, bytes: &[u8]) -> Cid {
        let mut hasher = Hasher::new();
        hasher.update(bytes);
        let hash = hasher.finalize();
        let cid = Cid(*hash.as_bytes());
        self.put(&cid.0, bytes);
        cid
    }

    pub fn get_blob(&self, cid: &Cid) -> Option<Vec<u8>> {
        self.get(&cid.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kv_roundtrip() {
        let s = Store::open_in_memory();
        s.put(b"k", b"v");
        assert_eq!(s.get(b"k").unwrap(), b"v");
    }

    #[test]
    fn blob_roundtrip() {
        let s = Store::open_in_memory();
        let cid = s.put_blob(b"blob");
        assert_eq!(s.get_blob(&cid).unwrap(), b"blob");
    }
}
