pub mod migrations;
pub mod repository;

use std::path::{Path, PathBuf};

use redb::{Database, TableDefinition};
use thiserror::Error;

pub use repository::{CachedSource, SnapshotRecord};

pub struct Storage {
    pub(crate) database: Database,
    pub(crate) path: PathBuf,
}

pub const META: TableDefinition<&str, &str> = TableDefinition::new("meta");
pub const SNAPSHOTS: TableDefinition<u64, &str> = TableDefinition::new("snapshots");
pub const CHANGES: TableDefinition<u64, &str> = TableDefinition::new("changes");
pub const SOURCES: TableDefinition<&str, &str> = TableDefinition::new("sources");
pub const SETTINGS: TableDefinition<&str, &str> = TableDefinition::new("settings");

pub const KEY_SCHEMA_VERSION: &str = "schema_version";
pub const KEY_LATEST_SNAPSHOT: &str = "latest_snapshot_id";
pub const KEY_NEXT_SNAPSHOT: &str = "next_snapshot_id";
pub const KEY_NEXT_CHANGE: &str = "next_change_id";
pub const KEY_LAST_SYNC: &str = "last_sync_info";
pub const KEY_SOURCE_HEALTH: &str = "last_source_health";
pub const KEY_APP_SETTINGS: &str = "app_settings";

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage backend error: {0}")]
    Backend(String),
    #[error("stored data is invalid: {0}")]
    InvalidData(String),
    #[error(
        "database schema version {found} is newer than this application supports ({supported})"
    )]
    SchemaTooNew { found: u64, supported: u64 },
}

pub fn backend_error<E: std::fmt::Display>(error: E) -> StorageError {
    StorageError::Backend(error.to_string())
}

impl Storage {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| StorageError::Backend(error.to_string()))?;
        }
        let database = Database::create(&path).map_err(backend_error)?;
        migrations::migrate(&database)?;
        Ok(Self { database, path })
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub(crate) fn database(&self) -> &Database {
        &self.database
    }
}

pub fn read_meta(database: &Database, key: &str) -> Result<Option<String>, StorageError> {
    let txn = database.begin_read().map_err(backend_error)?;
    let table = match txn.open_table(META) {
        Ok(table) => table,
        Err(redb::TableError::TableDoesNotExist(_)) => return Ok(None),
        Err(error) => return Err(backend_error(error)),
    };
    Ok(table
        .get(key)
        .map_err(backend_error)?
        .map(|value| value.value().to_string()))
}

pub fn write_meta(
    txn: &redb::WriteTransaction,
    key: &str,
    value: &str,
) -> Result<(), StorageError> {
    let mut table = txn.open_table(META).map_err(backend_error)?;
    table.insert(key, value).map_err(backend_error)?;
    Ok(())
}
