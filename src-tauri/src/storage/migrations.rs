use redb::Database;

use crate::storage::{
    backend_error, read_meta, write_meta, StorageError, KEY_NEXT_CHANGE, KEY_NEXT_SNAPSHOT,
    KEY_SCHEMA_VERSION,
};

pub const LATEST_SCHEMA_VERSION: u64 = 2;

pub fn migrate(database: &Database) -> Result<(), StorageError> {
    let current = read_meta(database, KEY_SCHEMA_VERSION)?
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);

    if current > LATEST_SCHEMA_VERSION {
        return Err(StorageError::SchemaTooNew {
            found: current,
            supported: LATEST_SCHEMA_VERSION,
        });
    }

    let mut version = current;
    if version < 1 {
        migration_1(database)?;
        version = 1;
    }
    if version < 2 {
        migration_2(database)?;
        version = 2;
    }
    debug_assert_eq!(version, LATEST_SCHEMA_VERSION);
    Ok(())
}

fn migration_1(database: &Database) -> Result<(), StorageError> {
    let txn = database.begin_write().map_err(backend_error)?;
    {
        // Opening a table creates it.
        let _ = txn
            .open_table(crate::storage::SNAPSHOTS)
            .map_err(backend_error)?;
        let _ = txn
            .open_table(crate::storage::CHANGES)
            .map_err(backend_error)?;
        let _ = txn
            .open_table(crate::storage::SETTINGS)
            .map_err(backend_error)?;
        write_meta(&txn, KEY_NEXT_SNAPSHOT, "1")?;
        write_meta(&txn, KEY_NEXT_CHANGE, "1")?;
        write_meta(&txn, KEY_SCHEMA_VERSION, "1")?;
    }
    txn.commit().map_err(backend_error)?;
    Ok(())
}

fn migration_2(database: &Database) -> Result<(), StorageError> {
    let txn = database.begin_write().map_err(backend_error)?;
    {
        let _ = txn
            .open_table(crate::storage::SOURCES)
            .map_err(backend_error)?;
        write_meta(&txn, KEY_SCHEMA_VERSION, "2")?;
    }
    txn.commit().map_err(backend_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use redb::Database;
    use tempfile::tempdir;

    use crate::storage::{
        migrations::migrate, Storage, StorageError, CHANGES, META, SETTINGS, SNAPSHOTS,
    };

    #[test]
    fn upgrades_version_one_database_to_the_latest_schema() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy.redb");
        {
            let database = Database::create(&path).unwrap();
            let txn = database.begin_write().unwrap();
            {
                let mut meta = txn.open_table(META).unwrap();
                meta.insert("schema_version", "1").unwrap();
                meta.insert("next_snapshot_id", "1").unwrap();
                meta.insert("next_change_id", "1").unwrap();
            }
            {
                let _ = txn.open_table(SNAPSHOTS).unwrap();
            }
            {
                let _ = txn.open_table(CHANGES).unwrap();
            }
            {
                let mut settings = txn.open_table(SETTINGS).unwrap();
                settings
                    .insert("app_settings", "{\"refreshIntervalMinutes\":7}")
                    .unwrap();
            }
            txn.commit().unwrap();
        }

        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.schema_version().unwrap(), 2);
        assert_eq!(storage.load_settings().unwrap().refresh_interval_minutes, 7);
    }

    #[test]
    fn refuses_a_database_from_a_newer_application() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("future.redb");
        {
            let database = Database::create(&path).unwrap();
            let txn = database.begin_write().unwrap();
            {
                let mut meta = txn.open_table(META).unwrap();
                meta.insert("schema_version", "99").unwrap();
            }
            txn.commit().unwrap();
        }
        let result = Storage::open(&path);
        assert!(matches!(result, Err(StorageError::SchemaTooNew { .. })));
    }

    #[test]
    fn migration_function_is_idempotent() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("migrate.redb");
        let database = Database::create(&path).unwrap();
        migrate(&database).unwrap();
        migrate(&database).unwrap();
        let txn = database.begin_read().unwrap();
        let meta = txn.open_table(META).unwrap();
        let version = meta.get("schema_version").unwrap().unwrap();
        assert_eq!(version.value(), "2");
    }
}
