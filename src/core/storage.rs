use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const UI_STATE_PATH: &str = "ui.json";

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct UiState {
    pub window_width: f32,
    pub window_height: f32,
    #[serde(default)]
    pub window_x: Option<f32>,
    #[serde(default)]
    pub window_y: Option<f32>,
    pub sidebar_width: f32,
}

pub fn load_ui_state() -> Option<UiState> {
    let content = fs::read_to_string(UI_STATE_PATH).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn save_ui_state(state: &UiState) {
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(UI_STATE_PATH, json);
    }
}

#[derive(Debug)]
pub enum DbError {
    Corrupt(&'static str),
    InvalidReorder,
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corrupt(msg) => write!(f, "Database is corrupted: {msg}"),
            Self::InvalidReorder => write!(f, "The vault items changed. Refresh and try again."),
            Self::Sqlite(err) => write!(f, "Database error: {err}"),
            Self::Io(err) => write!(f, "File error: {err}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Sqlite(err)
    }
}

impl From<std::io::Error> for DbError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    Passwords,
    SeedPhrases,
}

impl Table {
    fn sql_name(self) -> &'static str {
        match self {
            Self::Passwords => "passwords",
            Self::SeedPhrases => "seed_phrases",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncryptedRow {
    pub id: i64,
    pub encrypted_data: Vec<u8>,
    pub nonce: Vec<u8>,
    pub created_at: String,
    pub updated_at: String,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }

        let existed = path.exists();
        let conn = Connection::open(path)?;

        if existed {
            let check: String = conn
                .query_row("PRAGMA quick_check", [], |row| row.get(0))
                .map_err(|_| DbError::Corrupt("failed integrity check"))?;
            if check != "ok" {
                return Err(DbError::Corrupt("failed integrity check"));
            }
        }

        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), DbError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS metadata (
                key TEXT PRIMARY KEY,
                value BLOB NOT NULL
            );
            CREATE TABLE IF NOT EXISTS passwords (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                encrypted_data BLOB NOT NULL,
                nonce BLOB NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                order_index INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS seed_phrases (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                encrypted_data BLOB NOT NULL,
                nonce BLOB NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                order_index INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );",
        )?;
        Ok(())
    }

    pub fn get_metadata(&self, key: &str) -> Result<Option<Vec<u8>>, DbError> {
        let value = self
            .conn
            .query_row(
                "SELECT value FROM metadata WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?;
        Ok(value)
    }

    pub fn save_metadata(&self, key: &str, value: &[u8]) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, DbError> {
        let value = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?;
        Ok(value)
    }

    pub fn save_setting(&self, key: &str, value: &str) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn list_rows(&self, table: Table) -> Result<Vec<EncryptedRow>, DbError> {
        let sql = format!(
            "SELECT id, encrypted_data, nonce, created_at, updated_at FROM {} ORDER BY order_index, id",
            table.sql_name()
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt
            .query_map([], map_encrypted_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_row(&self, table: Table, id: i64) -> Result<Option<EncryptedRow>, DbError> {
        let sql = format!(
            "SELECT id, encrypted_data, nonce, created_at, updated_at FROM {} WHERE id = ?1",
            table.sql_name()
        );
        let row = self
            .conn
            .query_row(&sql, params![id], map_encrypted_row)
            .optional()?;
        Ok(row)
    }

    pub fn add_row(
        &self,
        table: Table,
        encrypted_data: &[u8],
        nonce: &[u8],
    ) -> Result<i64, DbError> {
        let name = table.sql_name();
        let now = now_timestamp();
        let sql = format!(
            "INSERT INTO {name} (encrypted_data, nonce, created_at, updated_at, order_index)
             VALUES (?1, ?2, ?3, ?4, COALESCE((SELECT MAX(order_index) + 1 FROM {name}), 0))"
        );
        self.conn
            .execute(&sql, params![encrypted_data, nonce, now, now])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_row(
        &self,
        table: Table,
        id: i64,
        encrypted_data: &[u8],
        nonce: &[u8],
    ) -> Result<(), DbError> {
        let sql = format!(
            "UPDATE {} SET encrypted_data = ?1, nonce = ?2, updated_at = ?3 WHERE id = ?4",
            table.sql_name()
        );
        self.conn
            .execute(&sql, params![encrypted_data, nonce, now_timestamp(), id])?;
        Ok(())
    }

    pub fn delete_row(&self, table: Table, id: i64) -> Result<(), DbError> {
        let sql = format!("DELETE FROM {} WHERE id = ?1", table.sql_name());
        self.conn.execute(&sql, params![id])?;
        Ok(())
    }

    pub fn reorder_rows(&mut self, table: Table, ids: &[i64]) -> Result<(), DbError> {
        let name = table.sql_name();
        let mut stmt = self.conn.prepare(&format!("SELECT id FROM {name}"))?;
        let current: HashSet<i64> = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        drop(stmt);

        let unique: HashSet<i64> = ids.iter().copied().collect();
        if ids.len() != current.len() || unique.len() != current.len() || unique != current {
            return Err(DbError::InvalidReorder);
        }

        let tx = self.conn.transaction()?;
        {
            let mut update =
                tx.prepare(&format!("UPDATE {name} SET order_index = ?1 WHERE id = ?2"))?;
            for (index, id) in ids.iter().enumerate() {
                update.execute(params![index as i64, id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

fn map_encrypted_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<EncryptedRow> {
    Ok(EncryptedRow {
        id: row.get(0)?,
        encrypted_data: row.get(1)?,
        nonce: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

fn now_timestamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_owned())
}
