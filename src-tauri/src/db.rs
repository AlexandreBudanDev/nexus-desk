use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

use crate::error::AppResult;

/// One schema change, applied once and recorded by `id` (convention: `<module>/<nnnn>_<name>`).
pub struct Migration {
    pub id: &'static str,
    pub sql: &'static str,
}

/// Local SQLite database shared by all modules through Tauri state.
pub struct Db(Mutex<Connection>);

impl Db {
    pub fn open(path: &Path, migrations: &[&[Migration]]) -> AppResult<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Self::init(conn, migrations)
    }

    #[cfg(test)]
    pub fn in_memory(migrations: &[&[Migration]]) -> AppResult<Self> {
        Self::init(Connection::open_in_memory()?, migrations)
    }

    fn init(mut conn: Connection, migrations: &[&[Migration]]) -> AppResult<Self> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                id TEXT PRIMARY KEY,
                applied_at INTEGER NOT NULL
            );",
        )?;

        let tx = conn.transaction()?;
        for migration in migrations.iter().flat_map(|module| module.iter()) {
            let applied: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE id = ?1)",
                [migration.id],
                |row| row.get(0),
            )?;
            if !applied {
                tx.execute_batch(migration.sql)?;
                tx.execute(
                    "INSERT INTO schema_migrations (id, applied_at) VALUES (?1, ?2)",
                    (migration.id, now_ms()),
                )?;
            }
        }
        tx.commit()?;

        Ok(Self(Mutex::new(conn)))
    }

    pub fn conn(&self) -> MutexGuard<'_, Connection> {
        // A panic while holding the lock leaves the connection usable
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Milliseconds since the Unix epoch, used for every `*_at` column.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIGRATIONS: &[Migration] = &[Migration {
        id: "test/0001_init",
        sql: "CREATE TABLE things (id TEXT PRIMARY KEY);",
    }];

    #[test]
    fn migrations_are_applied_once() {
        let dir = std::env::temp_dir().join(format!("nexus-desk-test-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");

        Db::open(&path, &[MIGRATIONS]).unwrap();
        // Re-opening would fail on CREATE TABLE if the migration ran twice
        let db = Db::open(&path, &[MIGRATIONS]).unwrap();
        let count: i64 = db
            .conn()
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);

        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
