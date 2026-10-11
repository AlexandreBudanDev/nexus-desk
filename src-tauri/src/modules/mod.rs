//! One file per feature module. A module owns its tables, its migrations and its
//! Tauri commands, and does not depend on other modules.

use crate::db::Migration;

pub mod calendar;
pub mod memo;
pub mod todo;

pub fn migrations() -> Vec<&'static [Migration]> {
    vec![
        crate::accounts::MIGRATIONS,
        memo::MIGRATIONS,
        todo::MIGRATIONS,
        calendar::MIGRATIONS,
    ]
}
