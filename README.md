# Keybox

Keybox is a local desktop password manager built with Rust and `eframe`/`egui`. Everything runs natively in a single process with an encrypted SQLite database.

## Features

- Store password entries (website, username, password) and seed phrases (wallet address, phrase) encrypted in SQLite.
- Derive vault keys from the master password with Argon2id (64 MiB memory, 3 iterations, parallelism 4) and encrypt entry data with AES-256-GCM.
- Group items by profile, search within the active profile, and drag to reorder profiles and rows.
- Auto-lock after inactivity (`5 minutes`, `15 minutes`, `1 hour`, or `Never`).
- Auto-hide revealed passwords and seed phrases after 15 seconds.
- Clear copied secrets from the clipboard after 30 seconds, on lock, and on exit (only if the clipboard still holds the copied value).
- Hold for 2.5 seconds to delete entries, seed phrases, or non-default profiles.
- Change the master password (requires at least 12 characters; verifies every row decrypts before re-encrypting everything in one transaction).
- Keep the database in the default per-user data folder or move it to another directory.
- Choose a `Dark`, `Light`, or `System` theme.

Currently Windows Hello biometric unlock is unavailable. Use the master password to unlock the vault.

## Requirements

- Rust stable toolchain (edition 2024)
- Windows: Visual Studio Build Tools with the C++ (`x64`) workload (MSVC linker)
- Ubuntu/Debian: native GUI/windowing development libraries:

```bash
sudo apt update
sudo apt install -y build-essential pkg-config \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libwayland-dev libgtk-3-dev libssl-dev
```

`rusqlite` uses the `bundled` feature, so SQLite is compiled automatically.

## Run locally

From the project root:

```bash
cargo run
```

Run the test suite:

```bash
cargo test
```

Run static checks:

```bash
cargo clippy --all-targets
```

## Build

From the project root:

```bash
cargo build --release
```

- **Windows**: `target\release\keybox.exe`
- **Ubuntu/Linux**: `target/release/keybox`

On Windows, the app loads Segoe UI from `C:\Windows\Fonts\`. On other platforms, it falls back to `egui`'s default font.

## Database and configuration

Keybox stores its files in the per-user config/data directory:

- **Windows**: `%APPDATA%\keybox`
- **macOS**: `~/Library/Application Support/keybox`
- **Linux**: `$XDG_CONFIG_HOME/keybox` (or `~/.config/keybox`)

Files stored there:

- `keybox.db` — default encrypted SQLite vault database
- `config.json` — `auto_lock`, `db_path`, and `theme` preferences (defaults are used only when the file does not exist)
- `ui.json` — saved window size, position, and sidebar width (non-finite numbers fall back to defaults)

Use **Settings -> Database Location -> Change Location** to move the database. Before closing and copying, Keybox refuses to overwrite an existing file or move onto the same canonical path, and runs a SQLite WAL checkpoint (`PRAGMA wal_checkpoint(TRUNCATE)`). Old `-wal` and `-shm` files are removed only after the moved database opens successfully.

On startup, if `config.json` exists but cannot be read or parsed, or if `keybox.db` fails to open or fails SQLite's `quick_check`, Keybox displays an error screen instead of falling back to defaults or setup mode.

On Unix systems, `keybox.db` and `config.json` are set to mode `0600` when created or moved.

## Security notes

- Entry and seed phrase payloads are encrypted in SQLite with AES-256-GCM using a fresh random 12-byte nonce per write. Key derivation uses Argon2id with a random 16-byte salt.
- Master passwords must be at least 12 characters when setting up a new vault or changing the password. Existing shorter passwords are still accepted when unlocking.
- `setup_vault` refuses to initialize a vault if `master_salt` is already present or if `passwords` or `seed_phrases` already contains any rows.
- `change_master_password` and list queries report decryption or deserialization failures by table and row ID instead of silently skipping rows, and password change aborts before updating metadata if any row fails.
- The derived key stays in process memory while unlocked and is wrapped in `Zeroizing` so it is wiped on lock or drop.
- On lock and exit, `App` and `VaultState` zeroize tracked password buffers, revealed secrets, and open form/modal fields, and clear the clipboard if it still matches the last copied secret.
- Profile names are stored as plaintext JSON in the SQLite `metadata` table.
- Database backups and synchronization are the user's responsibility if the database is moved into a synced folder.
