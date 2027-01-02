use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::config::DEFAULT_DB_PATH;

#[cfg(unix)]
pub(crate) fn set_owner_only_permissions(path: &Path) -> Result<(), DbError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn set_owner_only_permissions(_path: &Path) -> Result<(), DbError> {
    Ok(())
}

pub fn resolve_target_db_path(input: &str) -> PathBuf {
    let trimmed = input.trim();
    let path = PathBuf::from(trimmed);
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("db"))
    {
        path
    } else {
        path.join(DEFAULT_DB_PATH)
    }
}

pub fn copy_and_verify_db(src: &Path, dst: &Path) -> Result<(), DbError> {
    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let src_len = fs::metadata(src)?.len();
    fs::copy(src, dst)?;
    set_owner_only_permissions(dst)?;
    let dst_len = fs::metadata(dst)?.len();
    if src_len != dst_len {
        return Err(DbError::Corrupt("copied database size mismatch"));
    }
    let _verified = Database::open(dst)?;
    Ok(())
}

pub fn remove_db_files(path: &Path) -> Vec<String> {
    let mut warnings = Vec::new();
    let base = path.as_os_str();
    let mut wal = base.to_os_string();
    wal.push("-wal");
    let mut shm = base.to_os_string();
    shm.push("-shm");

    for candidate in [path.to_path_buf(), PathBuf::from(wal), PathBuf::from(shm)] {
        if candidate.exists()
            && let Err(err) = fs::remove_file(&candidate)
        {
            warnings.push(format!("{}: {err}", candidate.display()));
        }
    }
    warnings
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
        if !existed {
            set_owner_only_permissions(path)?;
        }

        if existed {
            verify_integrity(&conn)?;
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
            DROP TABLE IF EXISTS settings;",
        )?;
        Ok(())
    }

    pub fn validate_existing_db(path: &Path) -> Result<(), DbError> {
        if !path.is_file() {
            return Err(DbError::Corrupt("selected database file does not exist"));
        }
        let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        verify_integrity(&conn)?;
        let mut stmt = conn.prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name IN ('metadata', 'passwords')",
        )?;
        let count = stmt.query_map([], |row| row.get::<_, String>(0))?.count();
        if count < 2 {
            return Err(DbError::Corrupt("not a Keybox vault database"));
        }
        Ok(())
    }

    pub fn checkpoint(&self) -> Result<(), DbError> {
        let busy: i64 = self
            .conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
        if busy != 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "database checkpoint is busy",
            )
            .into());
        }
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

    pub fn with_transaction<T, E, F>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce() -> Result<T, E>,
        E: From<DbError>,
    {
        self.conn
            .execute_batch("BEGIN IMMEDIATE;")
            .map_err(DbError::from)?;
        match f() {
            Ok(value) => {
                self.conn.execute_batch("COMMIT;").map_err(DbError::from)?;
                Ok(value)
            }
            Err(err) => {
                let _ = self.conn.execute_batch("ROLLBACK;");
                Err(err)
            }
        }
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

fn verify_integrity(conn: &Connection) -> Result<(), DbError> {
    let check: String = conn
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|_| DbError::Corrupt("failed integrity check"))?;
    if check != "ok" {
        return Err(DbError::Corrupt("failed integrity check"));
    }
    Ok(())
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
