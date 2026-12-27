use rusqlite::{Connection, OptionalExtension};
use tauri::State;

use crate::db::{now_ms, Db, Migration};
use crate::error::AppResult;

pub const MIGRATIONS: &[Migration] = &[Migration {
    id: "memo/0001_init",
    sql: "CREATE TABLE memos (
        id TEXT PRIMARY KEY,
        content TEXT NOT NULL,
        updated_at INTEGER NOT NULL,
        deleted_at INTEGER
    );",
}];

// The quick memo is a single note; a fixed id keeps it the same record on every machine
const QUICK_MEMO_ID: &str = "quick-memo";

fn get(conn: &Connection) -> AppResult<String> {
    let content = conn
        .query_row(
            "SELECT content FROM memos WHERE id = ?1 AND deleted_at IS NULL",
            [QUICK_MEMO_ID],
            |row| row.get(0),
        )
        .optional()?;
    Ok(content.unwrap_or_default())
}

fn save(conn: &Connection, content: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO memos (id, content, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET
            content = excluded.content,
            updated_at = excluded.updated_at,
            deleted_at = NULL",
        (QUICK_MEMO_ID, content, now_ms()),
    )?;
    Ok(())
}

#[tauri::command(async)]
pub fn memo_get(db: State<'_, Db>) -> AppResult<String> {
    get(&db.conn())
}

#[tauri::command(async)]
pub fn memo_save(db: State<'_, Db>, content: String) -> AppResult<()> {
    save(&db.conn(), &content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memo_is_empty_then_keeps_last_saved_content() {
        let db = Db::in_memory(&[MIGRATIONS]).unwrap();
        let conn = db.conn();

        assert_eq!(get(&conn).unwrap(), "");
        save(&conn, "first").unwrap();
        save(&conn, "second").unwrap();
        assert_eq!(get(&conn).unwrap(), "second");
    }
}
