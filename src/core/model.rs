use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::fmt;
use zeroize::Zeroizing;

use crate::core::crypto::{self, CryptoError, KEY_LEN};
use crate::core::storage::{Database, DbError, EncryptedRow, Table};

const VERIFICATION_TOKEN: &[u8] = b"KeyboxVerification";
const META_SALT: &str = "master_salt";
const META_NONCE: &str = "verification_nonce";
const META_TOKEN: &str = "verification_token";
const META_PROFILES: &str = "profiles";
pub const DEFAULT_PROFILE: &str = "Default";
pub const MIN_MASTER_PASSWORD_LEN: usize = 12;

#[derive(Debug)]
pub enum VaultError {
    InvalidPassword,
    WeakPassword,
    NotInitialized,
    AlreadyInitialized,
    NotFound(i64),
    CorruptRow {
        table: &'static str,
        id: i64,
        source: Box<VaultError>,
    },
    Crypto(CryptoError),
    Db(DbError),
    Serialization,
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPassword => write!(f, "Invalid master password."),
            Self::WeakPassword => write!(
                f,
                "Master password must be at least {MIN_MASTER_PASSWORD_LEN} characters."
            ),
            Self::NotInitialized => write!(f, "Vault is not initialized."),
            Self::AlreadyInitialized => write!(f, "Vault is already initialized."),
            Self::NotFound(id) => write!(f, "Entry {id} not found."),
            Self::CorruptRow { table, id, source } => {
                write!(f, "Failed to decrypt {table} row {id}: {source}")
            }
            Self::Crypto(err) => write!(f, "{err}"),
            Self::Db(err) => write!(f, "{err}"),
            Self::Serialization => write!(f, "Failed to process vault entry data."),
        }
    }
}

impl std::error::Error for VaultError {}

impl From<CryptoError> for VaultError {
    fn from(err: CryptoError) -> Self {
        Self::Crypto(err)
    }
}

impl From<DbError> for VaultError {
    fn from(err: DbError) -> Self {
        Self::Db(err)
    }
}

fn default_profile() -> String {
    DEFAULT_PROFILE.to_owned()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryData {
    pub website: String,
    pub username: String,
    pub password: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntrySummary {
    pub id: i64,
    pub website: String,
    pub username: String,
    pub profile: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultEntry {
    pub id: i64,
    pub website: String,
    pub username: String,
    pub password: String,
    pub profile: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedPhraseData {
    pub name: String,
    pub phrase: String,
    #[serde(default = "default_profile")]
    pub profile: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultSeedPhrase {
    pub id: i64,
    pub name: String,
    pub profile: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedPhraseEntry {
    pub id: i64,
    pub name: String,
    pub phrase: String,
    pub profile: String,
    pub created_at: String,
    pub updated_at: String,
}

pub fn is_vault_initialized(db: &Database) -> Result<bool, VaultError> {
    Ok(db.get_metadata(META_SALT)?.is_some())
}

pub fn load_profiles(db: &Database) -> Vec<String> {
    db.get_metadata(META_PROFILES)
        .ok()
        .flatten()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save_profiles(db: &Database, profiles: &[String]) {
    if let Ok(json) = serde_json::to_vec(profiles) {
        let _ = db.save_metadata(META_PROFILES, &json);
    }
}

pub fn profile_exists(profiles: &[String], name: &str) -> bool {
    name.eq_ignore_ascii_case(DEFAULT_PROFILE)
        || profiles.iter().any(|p| p.eq_ignore_ascii_case(name))
}

fn validate_master_password(password: &str) -> Result<(), VaultError> {
    if password.chars().count() < MIN_MASTER_PASSWORD_LEN {
        return Err(VaultError::WeakPassword);
    }
    Ok(())
}

pub fn setup_vault(db: &Database, password: &str) -> Result<Zeroizing<[u8; KEY_LEN]>, VaultError> {
    if is_vault_initialized(db)?
        || !db.list_rows(Table::Passwords)?.is_empty()
        || !db.list_rows(Table::SeedPhrases)?.is_empty()
    {
        return Err(VaultError::AlreadyInitialized);
    }
    validate_master_password(password)?;
    let salt = crypto::generate_salt();
    let key = crypto::derive_key(password, &salt)?;
    let (ciphertext, nonce) = crypto::encrypt(&key, VERIFICATION_TOKEN)?;
    db.with_transaction(|| {
        db.save_metadata(META_SALT, &salt)?;
        db.save_metadata(META_NONCE, &nonce)?;
        db.save_metadata(META_TOKEN, &ciphertext)?;
        Ok::<(), VaultError>(())
    })?;
    Ok(key)
}

pub fn unlock_vault(db: &Database, password: &str) -> Result<Zeroizing<[u8; KEY_LEN]>, VaultError> {
    let (Some(salt), Some(nonce), Some(token)) = (
        db.get_metadata(META_SALT)?,
        db.get_metadata(META_NONCE)?,
        db.get_metadata(META_TOKEN)?,
    ) else {
        return Err(VaultError::NotInitialized);
    };

    let key = crypto::derive_key(password, &salt)?;
    let decrypted =
        crypto::decrypt(&key, &nonce, &token).map_err(|_| VaultError::InvalidPassword)?;
    if decrypted.as_slice() != VERIFICATION_TOKEN {
        return Err(VaultError::InvalidPassword);
    }
    Ok(key)
}

pub fn change_master_password(
    db: &Database,
    old_password: &str,
    new_password: &str,
) -> Result<Zeroizing<[u8; KEY_LEN]>, VaultError> {
    validate_master_password(new_password)?;
    let old_key = unlock_vault(db, old_password)?;
    let old_vault = Vault::new(db, old_key);

    let entries = db
        .list_rows(Table::Passwords)?
        .into_iter()
        .map(|row| {
            Ok((
                row.id,
                old_vault.decrypt_row::<EntryData>("passwords", &row)?,
            ))
        })
        .collect::<Result<Vec<_>, VaultError>>()?;
    let phrases = db
        .list_rows(Table::SeedPhrases)?
        .into_iter()
        .map(|row| {
            Ok((
                row.id,
                old_vault.decrypt_row::<SeedPhraseData>("seed_phrases", &row)?,
            ))
        })
        .collect::<Result<Vec<_>, VaultError>>()?;

    let new_salt = crypto::generate_salt();
    let new_key = crypto::derive_key(new_password, &new_salt)?;
    let (token, nonce) = crypto::encrypt(&new_key, VERIFICATION_TOKEN)?;

    let new_vault = Vault::new(db, new_key);
    let mut updated_entries = Vec::with_capacity(entries.len());
    for (id, data) in entries {
        let (ciphertext, row_nonce) = new_vault.encrypt_json(&data)?;
        updated_entries.push((id, ciphertext, row_nonce));
    }
    let mut updated_phrases = Vec::with_capacity(phrases.len());
    for (id, data) in phrases {
        let (ciphertext, row_nonce) = new_vault.encrypt_json(&data)?;
        updated_phrases.push((id, ciphertext, row_nonce));
    }

    db.with_transaction(|| {
        db.save_metadata(META_SALT, &new_salt)?;
        db.save_metadata(META_NONCE, &nonce)?;
        db.save_metadata(META_TOKEN, &token)?;
        for (id, ciphertext, row_nonce) in &updated_entries {
            db.update_row(Table::Passwords, *id, ciphertext, row_nonce)?;
        }
        for (id, ciphertext, row_nonce) in &updated_phrases {
            db.update_row(Table::SeedPhrases, *id, ciphertext, row_nonce)?;
        }
        Ok::<(), VaultError>(())
    })?;

    Ok(new_vault.into_key())
}

pub struct Vault<'a> {
    db: &'a Database,
    key: Zeroizing<[u8; KEY_LEN]>,
}

impl<'a> Vault<'a> {
    pub fn new(db: &'a Database, key: Zeroizing<[u8; KEY_LEN]>) -> Self {
        Self { db, key }
    }

    pub fn into_key(self) -> Zeroizing<[u8; KEY_LEN]> {
        self.key
    }

    fn encrypt_json<T: Serialize>(&self, data: &T) -> Result<(Vec<u8>, [u8; 12]), VaultError> {
        let json = Zeroizing::new(serde_json::to_vec(data).map_err(|_| VaultError::Serialization)?);
        Ok(crypto::encrypt(&self.key, &json)?)
    }

    fn decrypt_json<T: DeserializeOwned>(&self, row: &EncryptedRow) -> Result<T, VaultError> {
        let plaintext = crypto::decrypt(&self.key, &row.nonce, &row.encrypted_data)?;
        serde_json::from_slice(&plaintext).map_err(|_| VaultError::Serialization)
    }

    fn decrypt_row<T: DeserializeOwned>(
        &self,
        table: &'static str,
        row: &EncryptedRow,
    ) -> Result<T, VaultError> {
        self.decrypt_json(row)
            .map_err(|err| VaultError::CorruptRow {
                table,
                id: row.id,
                source: Box::new(err),
            })
    }

    pub fn list_entries(&self) -> Result<Vec<EntrySummary>, VaultError> {
        let mut out = Vec::new();
        for row in self.db.list_rows(Table::Passwords)? {
            let data = self.decrypt_row::<EntryData>("passwords", &row)?;
            out.push(EntrySummary {
                id: row.id,
                website: data.website,
                username: data.username,
                profile: data.profile,
                icon: data.icon,
                color: data.color,
                created_at: row.created_at,
                updated_at: row.updated_at,
            });
        }
        Ok(out)
    }

    pub fn get_entry(&self, id: i64) -> Result<VaultEntry, VaultError> {
        let row = self
            .db
            .get_row(Table::Passwords, id)?
            .ok_or(VaultError::NotFound(id))?;
        let data = self.decrypt_json::<EntryData>(&row)?;
        Ok(VaultEntry {
            id,
            website: data.website,
            username: data.username,
            password: data.password,
            profile: data.profile,
            icon: data.icon,
            color: data.color,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }

    pub fn add_entry(&self, data: &EntryData) -> Result<i64, VaultError> {
        let (ciphertext, nonce) = self.encrypt_json(data)?;
        Ok(self.db.add_row(Table::Passwords, &ciphertext, &nonce)?)
    }

    pub fn update_entry(&self, id: i64, data: &EntryData) -> Result<(), VaultError> {
        let _ = self.get_entry(id)?;
        let (ciphertext, nonce) = self.encrypt_json(data)?;
        Ok(self
            .db
            .update_row(Table::Passwords, id, &ciphertext, &nonce)?)
    }

    pub fn delete_entry(&self, id: i64) -> Result<(), VaultError> {
        Ok(self.db.delete_row(Table::Passwords, id)?)
    }

    pub fn list_seed_phrases(&self) -> Result<Vec<VaultSeedPhrase>, VaultError> {
        let mut out = Vec::new();
        for row in self.db.list_rows(Table::SeedPhrases)? {
            let data = self.decrypt_row::<SeedPhraseData>("seed_phrases", &row)?;
            out.push(VaultSeedPhrase {
                id: row.id,
                name: data.name,
                profile: data.profile,
                created_at: row.created_at,
                updated_at: row.updated_at,
            });
        }
        Ok(out)
    }

    pub fn get_seed_phrase(&self, id: i64) -> Result<SeedPhraseEntry, VaultError> {
        let row = self
            .db
            .get_row(Table::SeedPhrases, id)?
            .ok_or(VaultError::NotFound(id))?;
        let data = self.decrypt_json::<SeedPhraseData>(&row)?;
        Ok(SeedPhraseEntry {
            id,
            name: data.name,
            phrase: data.phrase,
            profile: data.profile,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }

    pub fn add_seed_phrase(&self, data: &SeedPhraseData) -> Result<i64, VaultError> {
        let (ciphertext, nonce) = self.encrypt_json(data)?;
        Ok(self.db.add_row(Table::SeedPhrases, &ciphertext, &nonce)?)
    }

    pub fn update_seed_phrase(&self, id: i64, data: &SeedPhraseData) -> Result<(), VaultError> {
        let _ = self.get_seed_phrase(id)?;
        let (ciphertext, nonce) = self.encrypt_json(data)?;
        Ok(self
            .db
            .update_row(Table::SeedPhrases, id, &ciphertext, &nonce)?)
    }

    pub fn delete_seed_phrase(&self, id: i64) -> Result<(), VaultError> {
        Ok(self.db.delete_row(Table::SeedPhrases, id)?)
    }
}
