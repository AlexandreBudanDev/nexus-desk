use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

use crate::db::{new_id, now_ms, Db, Migration};
use crate::error::{AppError, AppResult};

pub const MIGRATIONS: &[Migration] = &[Migration {
    id: "todo/0001_init",
    sql: "CREATE TABLE todos (
        id TEXT PRIMARY KEY,
        text TEXT NOT NULL,
        completed INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL,
        deleted_at INTEGER
    );",
}];

#[derive(Debug, Serialize)]
pub struct Todo {
    pub id: String,
    pub text: String,
    pub completed: bool,
}

fn list(conn: &Connection) -> AppResult<Vec<Todo>> {
    let mut stmt = conn.prepare(
        "SELECT id, text, completed FROM todos
         WHERE deleted_at IS NULL
         ORDER BY created_at, rowid",
    )?;
    let todos = stmt
        .query_map([], |row| {
            Ok(Todo {
                id: row.get(0)?,
                text: row.get(1)?,
                completed: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(todos)
}

fn add(conn: &Connection, text: &str) -> AppResult<Todo> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::Invalid("todo text is empty"));
    }
    let todo = Todo {
        id: new_id(),
        text: text.to_string(),
        completed: false,
    };
    let now = now_ms();
    conn.execute(
        "INSERT INTO todos (id, text, completed, created_at, updated_at) VALUES (?1, ?2, 0, ?3, ?3)",
        (&todo.id, &todo.text, now),
    )?;
    Ok(todo)
}

fn set_completed(conn: &Connection, id: &str, completed: bool) -> AppResult<()> {
    let changed = conn.execute(
        "UPDATE todos SET completed = ?2, updated_at = ?3 WHERE id = ?1 AND deleted_at IS NULL",
        (id, completed, now_ms()),
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

// Soft delete: the row is kept so a future sync can propagate the removal
fn delete(conn: &Connection, id: &str) -> AppResult<()> {
    let now = now_ms();
    let changed = conn.execute(
        "UPDATE todos SET deleted_at = ?2, updated_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
        (id, now),
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn todo_list(db: State<'_, Db>) -> AppResult<Vec<Todo>> {
    list(&db.conn())
}

#[tauri::command(async)]
pub fn todo_add(db: State<'_, Db>, text: String) -> AppResult<Todo> {
    add(&db.conn(), &text)
}

#[tauri::command(async)]
pub fn todo_set_completed(db: State<'_, Db>, id: String, completed: bool) -> AppResult<()> {
    set_completed(&db.conn(), &id, completed)
}

#[tauri::command(async)]
pub fn todo_delete(db: State<'_, Db>, id: String) -> AppResult<()> {
    delete(&db.conn(), &id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_toggle_and_soft_delete() {
        let db = Db::in_memory(&[MIGRATIONS]).unwrap();
        let conn = db.conn();

        let first = add(&conn, "  write tests  ").unwrap();
        let second = add(&conn, "ship").unwrap();
        assert_eq!(first.text, "write tests");

        set_completed(&conn, &first.id, true).unwrap();
        delete(&conn, &second.id).unwrap();

        let todos = list(&conn).unwrap();
        assert_eq!(todos.len(), 1);
        assert!(todos[0].completed);

        // The deleted row is still stored, only flagged
        let stored: i64 = conn
            .query_row("SELECT COUNT(*) FROM todos", [], |row| row.get(0))
            .unwrap();
        assert_eq!(stored, 2);
    }

    #[test]
    fn rejects_empty_text_and_unknown_ids() {
        let db = Db::in_memory(&[MIGRATIONS]).unwrap();
        let conn = db.conn();

        assert!(matches!(add(&conn, "   "), Err(AppError::Invalid(_))));
        assert!(matches!(set_completed(&conn, "missing", true), Err(AppError::NotFound)));
        assert!(matches!(delete(&conn, "missing"), Err(AppError::NotFound)));
    }
}
