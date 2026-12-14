use std::cmp::Reverse;

use redb::ReadableTable;
use serde::{Deserialize, Serialize};

use crate::models::{
    settings::AppSettings, ChangeRecord, ModelRecord, SourceHealth, Summary, SyncInfo,
};
use crate::storage::{
    backend_error, Storage, StorageError, CHANGES, KEY_APP_SETTINGS, KEY_LAST_SYNC,
    KEY_LATEST_SNAPSHOT, KEY_NEXT_CHANGE, KEY_NEXT_SNAPSHOT, KEY_SCHEMA_VERSION, META, SETTINGS,
    SNAPSHOTS, SOURCES,
};

const MAX_SNAPSHOTS: usize = 200;
const MAX_CHANGES_RETURNED: usize = 2_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotRecord {
    pub id: u64,
    pub captured_at: String,
    pub models: Vec<ModelRecord>,
    pub summary: Summary,
    pub source_health: Vec<SourceHealth>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedSource {
    pub source: String,
    pub fetched_at: String,
    pub payload: String,
    pub item_count: Option<usize>,
    pub note: Option<String>,
}

impl Storage {
    pub fn schema_version(&self) -> Result<u64, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(META).map_err(backend_error)?;
        Ok(table
            .get(KEY_SCHEMA_VERSION)
            .map_err(backend_error)?
            .and_then(|value| value.value().parse::<u64>().ok())
            .unwrap_or(0))
    }

    pub fn load_settings(&self) -> Result<AppSettings, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(SETTINGS).map_err(backend_error)?;
        let value = table
            .get(KEY_APP_SETTINGS)
            .map_err(backend_error)?
            .map(|value| value.value().to_string());
        Ok(value
            .and_then(|value| serde_json::from_str::<AppSettings>(&value).ok())
            .unwrap_or_default()
            .sanitized())
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), StorageError> {
        let payload = serde_json::to_string(settings)
            .map_err(|error| StorageError::InvalidData(error.to_string()))?;
        let txn = self.database().begin_write().map_err(backend_error)?;
        {
            let mut table = txn.open_table(SETTINGS).map_err(backend_error)?;
            table
                .insert(KEY_APP_SETTINGS, payload.as_str())
                .map_err(backend_error)?;
        }
        txn.commit().map_err(backend_error)?;
        Ok(())
    }

    pub fn load_source(&self, source: &str) -> Result<Option<CachedSource>, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(SOURCES).map_err(backend_error)?;
        let value = table
            .get(source)
            .map_err(backend_error)?
            .map(|value| value.value().to_string());
        match value {
            Some(value) => serde_json::from_str::<CachedSource>(&value)
                .map(Some)
                .map_err(|error| StorageError::InvalidData(error.to_string())),
            None => Ok(None),
        }
    }

    pub fn save_source(&self, cached: &CachedSource) -> Result<(), StorageError> {
        let payload = serde_json::to_string(cached)
            .map_err(|error| StorageError::InvalidData(error.to_string()))?;
        let txn = self.database().begin_write().map_err(backend_error)?;
        {
            let mut table = txn.open_table(SOURCES).map_err(backend_error)?;
            table
                .insert(cached.source.as_str(), payload.as_str())
                .map_err(backend_error)?;
        }
        txn.commit().map_err(backend_error)?;
        Ok(())
    }

    pub fn load_last_sync_info(&self) -> Result<Option<SyncInfo>, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(META).map_err(backend_error)?;
        let value = table
            .get(KEY_LAST_SYNC)
            .map_err(backend_error)?
            .map(|value| value.value().to_string());
        match value {
            Some(value) => serde_json::from_str::<SyncInfo>(&value)
                .map(Some)
                .map_err(|error| StorageError::InvalidData(error.to_string())),
            None => Ok(None),
        }
    }

    pub fn save_last_sync_info(&self, info: &SyncInfo) -> Result<(), StorageError> {
        let payload = serde_json::to_string(info)
            .map_err(|error| StorageError::InvalidData(error.to_string()))?;
        let txn = self.database().begin_write().map_err(backend_error)?;
        {
            let mut meta = txn.open_table(META).map_err(backend_error)?;
            meta.insert(KEY_LAST_SYNC, payload.as_str())
                .map_err(backend_error)?;
        }
        txn.commit().map_err(backend_error)?;
        Ok(())
    }

    pub fn load_source_health(&self) -> Result<Option<Vec<SourceHealth>>, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(META).map_err(backend_error)?;
        let value = table
            .get(crate::storage::KEY_SOURCE_HEALTH)
            .map_err(backend_error)?
            .map(|value| value.value().to_string());
        match value {
            Some(value) => serde_json::from_str::<Vec<SourceHealth>>(&value)
                .map(Some)
                .map_err(|error| StorageError::InvalidData(error.to_string())),
            None => Ok(None),
        }
    }

    pub fn save_source_health(&self, health: &[SourceHealth]) -> Result<(), StorageError> {
        let payload = serde_json::to_string(health)
            .map_err(|error| StorageError::InvalidData(error.to_string()))?;
        let txn = self.database().begin_write().map_err(backend_error)?;
        {
            let mut meta = txn.open_table(META).map_err(backend_error)?;
            meta.insert(crate::storage::KEY_SOURCE_HEALTH, payload.as_str())
                .map_err(backend_error)?;
        }
        txn.commit().map_err(backend_error)?;
        Ok(())
    }

    pub fn load_latest_snapshot(&self) -> Result<Option<SnapshotRecord>, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let meta = txn.open_table(META).map_err(backend_error)?;
        let Some(id) = meta
            .get(KEY_LATEST_SNAPSHOT)
            .map_err(backend_error)?
            .and_then(|value| value.value().parse::<u64>().ok())
        else {
            return Ok(None);
        };
        drop(meta);
        let snapshots = txn.open_table(SNAPSHOTS).map_err(backend_error)?;
        let Some(value) = snapshots.get(id).map_err(backend_error)? else {
            return Ok(None);
        };
        let mut snapshot: SnapshotRecord = serde_json::from_str(value.value())
            .map_err(|error| StorageError::InvalidData(error.to_string()))?;
        snapshot.id = id;
        Ok(Some(snapshot))
    }

    /// Atomically persist a snapshot, its changes and the sync metadata.
    pub fn save_sync(
        &self,
        snapshot: &SnapshotRecord,
        changes: &[ChangeRecord],
        sync_info: &SyncInfo,
    ) -> Result<(u64, Vec<ChangeRecord>), StorageError> {
        let sync_payload = serde_json::to_string(sync_info)
            .map_err(|error| StorageError::InvalidData(error.to_string()))?;
        let txn = self.database().begin_write().map_err(backend_error)?;
        let (snapshot_id, assigned_changes) = {
            let mut meta = txn.open_table(META).map_err(backend_error)?;
            let snapshot_id = meta
                .get(KEY_NEXT_SNAPSHOT)
                .map_err(backend_error)?
                .and_then(|value| value.value().parse::<u64>().ok())
                .unwrap_or(1);
            let mut change_id = meta
                .get(KEY_NEXT_CHANGE)
                .map_err(backend_error)?
                .and_then(|value| value.value().parse::<u64>().ok())
                .unwrap_or(1);

            let mut stored_snapshot = snapshot.clone();
            stored_snapshot.id = snapshot_id;
            let snapshot_payload = serde_json::to_string(&stored_snapshot)
                .map_err(|error| StorageError::InvalidData(error.to_string()))?;

            {
                let mut snapshots = txn.open_table(SNAPSHOTS).map_err(backend_error)?;
                snapshots
                    .insert(snapshot_id, snapshot_payload.as_str())
                    .map_err(backend_error)?;
            }

            let mut assigned_changes = Vec::with_capacity(changes.len());
            {
                let mut change_table = txn.open_table(CHANGES).map_err(backend_error)?;
                for change in changes {
                    let mut stored = change.clone();
                    stored.id = change_id;
                    stored.snapshot_id = snapshot_id;
                    let payload = serde_json::to_string(&stored)
                        .map_err(|error| StorageError::InvalidData(error.to_string()))?;
                    change_table
                        .insert(change_id, payload.as_str())
                        .map_err(backend_error)?;
                    assigned_changes.push(stored);
                    change_id += 1;
                }
            }

            meta.insert(KEY_LATEST_SNAPSHOT, snapshot_id.to_string().as_str())
                .map_err(backend_error)?;
            meta.insert(KEY_NEXT_SNAPSHOT, (snapshot_id + 1).to_string().as_str())
                .map_err(backend_error)?;
            meta.insert(KEY_NEXT_CHANGE, change_id.to_string().as_str())
                .map_err(backend_error)?;
            meta.insert(KEY_LAST_SYNC, sync_payload.as_str())
                .map_err(backend_error)?;

            (snapshot_id, assigned_changes)
        };

        self.prune_snapshots(&txn)?;
        txn.commit().map_err(backend_error)?;
        Ok((snapshot_id, assigned_changes))
    }

    fn prune_snapshots(&self, txn: &redb::WriteTransaction) -> Result<(), StorageError> {
        let mut table = txn.open_table(SNAPSHOTS).map_err(backend_error)?;
        let mut ids = Vec::new();
        {
            let iter = table.iter().map_err(backend_error)?;
            for item in iter {
                let (key, _) = item.map_err(backend_error)?;
                ids.push(key.value());
            }
        }
        if ids.len() > MAX_SNAPSHOTS {
            let remove_count = ids.len() - MAX_SNAPSHOTS;
            for id in ids.into_iter().take(remove_count) {
                table.remove(id).map_err(backend_error)?;
            }
        }
        Ok(())
    }

    pub fn load_recent_changes(&self, limit: usize) -> Result<Vec<ChangeRecord>, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(CHANGES).map_err(backend_error)?;
        let mut changes = Vec::new();
        for item in table.iter().map_err(backend_error)? {
            let (_, value) = item.map_err(backend_error)?;
            if let Ok(change) = serde_json::from_str::<ChangeRecord>(value.value()) {
                changes.push(change);
            }
        }
        changes.sort_by_key(|change| Reverse(change.id));
        changes.truncate(limit.min(MAX_CHANGES_RETURNED));
        Ok(changes)
    }

    pub fn load_changes_for_model(
        &self,
        model_id: &str,
        limit: usize,
    ) -> Result<Vec<ChangeRecord>, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(CHANGES).map_err(backend_error)?;
        let mut changes = Vec::new();
        for item in table.iter().map_err(backend_error)? {
            let (_, value) = item.map_err(backend_error)?;
            if let Ok(change) = serde_json::from_str::<ChangeRecord>(value.value()) {
                if change.model_id == model_id {
                    changes.push(change);
                }
            }
        }
        changes.sort_by_key(|change| Reverse(change.id));
        changes.truncate(limit);
        Ok(changes)
    }

    pub fn snapshot_ids(&self) -> Result<Vec<u64>, StorageError> {
        let txn = self.database().begin_read().map_err(backend_error)?;
        let table = txn.open_table(SNAPSHOTS).map_err(backend_error)?;
        let mut ids = Vec::new();
        for item in table.iter().map_err(backend_error)? {
            let (key, _) = item.map_err(backend_error)?;
            ids.push(key.value());
        }
        Ok(ids)
    }
}
