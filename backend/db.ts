import "server-only";
import fs from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import type { Database, SqlJsStatic, SqlValue } from "sql.js";

export type AppSettings = {
  theme: "dark" | "light" | "system";
  autoLock: "5" | "15" | "60" | "never";
};
type Config = {
  db_dir?: string;
  theme?: string;
  autoLock?: string;
  [key: string]: unknown;
};
const defaultDataDir =
  process.env.APPDATA && process.platform === "win32"
    ? path.join(process.env.APPDATA, "keybox")
    : process.platform === "darwin"
      ? path.join(os.homedir(), "Library", "Application Support", "keybox")
      : path.join(
          process.env.XDG_CONFIG_HOME || path.join(os.homedir(), ".config"),
          "keybox",
        );
export const CONFIG_FILE =
  process.env.KEYBOX_CONFIG_PATH ||
  path.join(process.cwd(), "backend", "config.json");

function loadConfig(): Config {
  try {
    const value: unknown = JSON.parse(
      fs.readFileSync(/*turbopackIgnore: true*/ CONFIG_FILE, "utf8"),
    );
    return value && typeof value === "object" && !Array.isArray(value)
      ? (value as Config)
      : {};
  } catch {
    return {};
  }
}

function saveConfig(config: Config): void {
  const dir = path.dirname(CONFIG_FILE);
  fs.mkdirSync(dir, { recursive: true });
  const temp = path.join(dir, `keybox-config-${process.pid}-${Date.now()}.tmp`);
  try {
    const fd = fs.openSync(temp, "w");
    try {
      fs.writeFileSync(fd, JSON.stringify(config));
      fs.fsyncSync(fd);
    } finally {
      fs.closeSync(fd);
    }
    fs.renameSync(temp, CONFIG_FILE);
  } finally {
    if (fs.existsSync(temp)) fs.rmSync(temp);
  }
}

let config = loadConfig();
const validThemes = ["dark", "light", "system"] as const;
const validAutoLocks = ["5", "15", "60", "never"] as const;
export function getAppSettings(): AppSettings {
  return {
    theme: validThemes.includes(config.theme as AppSettings["theme"])
      ? (config.theme as AppSettings["theme"])
      : "system",
    autoLock: validAutoLocks.includes(
      config.autoLock as AppSettings["autoLock"],
    )
      ? (config.autoLock as AppSettings["autoLock"])
      : "5",
  };
}
export function saveAppSettings(settings: AppSettings): void {
  config = {
    ...loadConfig(),
    theme: settings.theme,
    autoLock: settings.autoLock,
  };
  saveConfig(config);
}
export let DB_DIR = path.resolve(
  /*turbopackIgnore: true*/
  config.db_dir || process.env.KEYBOX_DATA_DIR || defaultDataDir,
);
export let DB_PATH = path.join(DB_DIR, "keybox.db");
type SqlJsInitializer = (options?: {
  locateFile?: (file: string) => string;
}) => Promise<SqlJsStatic>;
const appRequire = createRequire(path.join(process.cwd(), "package.json"));
const initializeSqlJs = appRequire("sql.js") as SqlJsInitializer;
let SQL: SqlJsStatic | undefined;
let database: Database;
let initialized: Promise<void> | undefined;
let databaseRecoveryPending = false;

class CorruptDatabaseError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "CorruptDatabaseError";
  }
}

function quarantineDatabase(): string {
  const parent = path.dirname(DB_PATH);
  const fileName = path.basename(DB_PATH);
  let index = 0;
  let quarantineDir: string;

  while (true) {
    const folderName =
      index === 0 ? "corrupted-database" : `corrupted-database-${index}`;
    quarantineDir = path.join(parent, folderName);
    try {
      fs.mkdirSync(quarantineDir);
      break;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      index += 1;
    }
  }

  const quarantinedPath = path.join(quarantineDir, fileName);
  try {
    fs.renameSync(DB_PATH, quarantinedPath);
  } catch (error) {
    try {
      fs.rmdirSync(quarantineDir);
    } catch {
      // Keep the original move error; the database itself remains untouched.
    }
    throw error;
  }
  return quarantinedPath;
}

async function openDatabase(): Promise<void> {
  if (database) return;
  SQL ??= await initializeSqlJs({
    locateFile: (file) => appRequire.resolve(`sql.js/dist/${file}`),
  });
  fs.mkdirSync(path.dirname(DB_PATH), { recursive: true });
  if (!fs.existsSync(/*turbopackIgnore: true*/ DB_PATH)) {
    database = new SQL.Database();
    return;
  }

  const contents = fs.readFileSync(/*turbopackIgnore: true*/ DB_PATH);
  let candidate: Database;
  try {
    candidate = new SQL.Database(new Uint8Array(contents));
  } catch {
    throw new CorruptDatabaseError("The database file could not be opened.");
  }

  try {
    const integrity = candidate.exec("PRAGMA quick_check")[0]?.values[0]?.[0];
    if (integrity !== "ok")
      throw new CorruptDatabaseError("The database failed its integrity check.");
  } catch (error) {
    candidate.close();
    if (error instanceof CorruptDatabaseError) throw error;
    throw new CorruptDatabaseError("The database failed its integrity check.");
  }
  database = candidate;
}

export async function ensureDatabase(): Promise<void> {
  initialized ??= (async () => {
    const settings = getAppSettings();
    const normalizedConfig: Config = {
      ...config,
      db_dir: config.db_dir || DB_DIR,
      theme: settings.theme,
      autoLock: settings.autoLock,
    };
    if (
      config.db_dir !== normalizedConfig.db_dir ||
      config.theme !== normalizedConfig.theme ||
      config.autoLock !== normalizedConfig.autoLock
    ) {
      config = normalizedConfig;
      saveConfig(config);
    }
    try {
      await openDatabase();
    } catch (error) {
      if (!(error instanceof CorruptDatabaseError)) throw error;
      const quarantinedPath = quarantineDatabase();
      console.warn(
        `[Keybox] Corrupt database moved to ${quarantinedPath}; creating a fresh database.`,
      );
      database = new SQL!.Database();
      databaseRecoveryPending = true;
    }
    const existingTables = new Set(
      database
        .exec("SELECT name FROM sqlite_master WHERE type = 'table'")[0]
        ?.values.map((row) => row[0]) ?? [],
    );
    let schemaChanged = ["metadata", "passwords", "seed_phrases"].some(
      (table) => !existingTables.has(table),
    );
    database.run(
      "CREATE TABLE IF NOT EXISTS metadata (key TEXT PRIMARY KEY, value BLOB NOT NULL)",
    );
    database.run(
      "CREATE TABLE IF NOT EXISTS passwords (id INTEGER PRIMARY KEY AUTOINCREMENT, encrypted_data BLOB NOT NULL, nonce BLOB NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, order_index INTEGER NOT NULL DEFAULT 0)",
    );
    database.run(
      "CREATE TABLE IF NOT EXISTS seed_phrases (id INTEGER PRIMARY KEY AUTOINCREMENT, encrypted_data BLOB NOT NULL, nonce BLOB NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, order_index INTEGER NOT NULL DEFAULT 0)",
    );
    const columns =
      database.exec("PRAGMA table_info(passwords)")[0]?.values ?? [];
    if (!columns.some((row) => row[1] === "order_index")) {
      database.run(
        "ALTER TABLE passwords ADD COLUMN order_index INTEGER NOT NULL DEFAULT 0",
      );
      database.run("UPDATE passwords SET order_index = id");
      schemaChanged = true;
    }
    // An unchanged vault needs no full export or disk write during startup.
    if (schemaChanged) persist();
  })();
  await initialized;
}

function persist(): void {
  const temp = `${DB_PATH}.${process.pid}.tmp`;
  fs.mkdirSync(path.dirname(DB_PATH), { recursive: true });
  fs.writeFileSync(temp, Buffer.from(database.export()));
  fs.renameSync(temp, DB_PATH);
}

export async function getMetadata(key: string): Promise<Uint8Array | null> {
  await ensureDatabase();
  const stmt = database.prepare("SELECT value FROM metadata WHERE key = ?");
  try {
    stmt.bind([key]);
    return stmt.step() ? (stmt.get()[0] as Uint8Array) : null;
  } finally {
    stmt.free();
  }
}

export async function saveMetadata(
  key: string,
  value: Uint8Array,
): Promise<void> {
  await ensureDatabase();
  database.run("INSERT OR REPLACE INTO metadata (key, value) VALUES (?, ?)", [
    key,
    value,
  ]);
  persist();
}

export type EncryptedRow = {
  id: number;
  encrypted_data: Uint8Array;
  nonce: Uint8Array;
  created_at: string;
  updated_at: string;
};
function rows(sql: string, values: SqlValue[] = []): unknown[][] {
  const result = database.prepare(sql);
  try {
    result.bind(values);
    const output: unknown[][] = [];
    while (result.step()) output.push(result.get());
    return output;
  } finally {
    result.free();
  }
}

function toEncryptedRow([
  id, encrypted_data, nonce, created_at, updated_at,
]: unknown[]): EncryptedRow {
  return {
    id: Number(id),
    encrypted_data: encrypted_data as Uint8Array,
    nonce: nonce as Uint8Array,
    created_at: String(created_at),
    updated_at: String(updated_at),
  };
}

// Table names are fixed here; callers can only supply bound row values.
function createRowStore(table: "passwords" | "seed_phrases", label: string) {
  const columns = "id, encrypted_data, nonce, created_at, updated_at";
  return {
    async list(): Promise<EncryptedRow[]> {
      await ensureDatabase();
      return rows(`SELECT ${columns} FROM ${table} ORDER BY order_index, id`)
        .map(toEncryptedRow);
    },
    async get(id: number): Promise<EncryptedRow | null> {
      await ensureDatabase();
      const row = rows(`SELECT ${columns} FROM ${table} WHERE id = ?`, [id])[0];
      return row ? toEncryptedRow(row) : null;
    },
    async add(encrypted: Uint8Array, nonce: Uint8Array): Promise<number> {
      await ensureDatabase();
      const now = new Date().toISOString().replace(/Z$/, "");
      database.run(
        `INSERT INTO ${table} (encrypted_data, nonce, created_at, updated_at, order_index) VALUES (?, ?, ?, ?, COALESCE((SELECT MAX(order_index) + 1 FROM ${table}), 0))`,
        [encrypted, nonce, now, now],
      );
      const id = Number(database.exec("SELECT last_insert_rowid()")[0].values[0][0]);
      persist();
      return id;
    },
    async update(id: number, encrypted: Uint8Array, nonce: Uint8Array): Promise<void> {
      await ensureDatabase();
      database.run(
        `UPDATE ${table} SET encrypted_data = ?, nonce = ?, updated_at = ? WHERE id = ?`,
        [encrypted, nonce, new Date().toISOString().replace(/Z$/, ""), id],
      );
      persist();
    },
    async delete(id: number): Promise<void> {
      await ensureDatabase();
      database.run(`DELETE FROM ${table} WHERE id = ?`, [id]);
      persist();
    },
    async reorder(ids: number[]): Promise<void> {
      await ensureDatabase();
      const current = new Set(rows(`SELECT id FROM ${table}`).map((row) => Number(row[0])));
      if (
        ids.length !== current.size ||
        new Set(ids).size !== ids.length ||
        ids.some((id) => !current.has(id))
      ) throw new Error(`The vault ${label} changed. Refresh and try again.`);

      database.run("BEGIN");
      try {
        ids.forEach((id, index) =>
          database.run(`UPDATE ${table} SET order_index = ? WHERE id = ?`, [index, id]),
        );
        database.run("COMMIT");
      } catch (error) {
        database.run("ROLLBACK");
        throw error;
      }
      persist();
    },
  };
}

export const {
  list: listPasswordRows,
  get: getPasswordRow,
  add: addPasswordRow,
  update: updatePasswordRow,
  delete: deletePasswordRow,
  reorder: reorderPasswords,
} = createRowStore("passwords", "entries");

export const {
  list: listSeedPhraseRows,
  get: getSeedPhraseRow,
  add: addSeedPhraseRow,
  update: updateSeedPhraseRow,
  delete: deleteSeedPhraseRow,
  reorder: reorderSeedPhrases,
} = createRowStore("seed_phrases", "phrases");

export async function statusDatabaseFound(): Promise<boolean> {
  return fs.existsSync(/*turbopackIgnore: true*/ DB_PATH);
}

export function consumeDatabaseRecoveryStatus(): boolean {
  const recovered = databaseRecoveryPending;
  databaseRecoveryPending = false;
  return recovered;
}

export async function changeDbLocation(newDir: string): Promise<void> {
  const resolved = path.resolve(newDir);
  fs.mkdirSync(resolved, { recursive: true });
  const nextPath = path.join(resolved, "keybox.db");
  if (DB_PATH !== nextPath && fs.existsSync(nextPath))
    throw new Error(
      `A keybox.db already exists in the selected folder: ${resolved}`,
    );
  await ensureDatabase();
  const previousPath = DB_PATH;
  const nextConfig = { ...loadConfig(), db_dir: resolved };
  saveConfig(nextConfig);
  DB_DIR = resolved;
  DB_PATH = nextPath;
  config = nextConfig;
  persist();
  if (
    previousPath !== nextPath &&
    fs.existsSync(/*turbopackIgnore: true*/ previousPath)
  ) {
    fs.rmSync(/*turbopackIgnore: true*/ previousPath);
  }
}

export async function selectDatabaseFile(filePath: string): Promise<void> {
  const selected = path.resolve(filePath);
  if (
    path.basename(selected).toLowerCase() !== "keybox.db" ||
    !fs.existsSync(selected)
  )
    throw new Error("Select an existing Keybox database file named keybox.db.");
  SQL ??= await initializeSqlJs({
    locateFile: (file) => appRequire.resolve(`sql.js/dist/${file}`),
  });
  const candidate = new SQL.Database(new Uint8Array(fs.readFileSync(selected)));
  try {
    const integrity = candidate.exec("PRAGMA quick_check")[0]?.values[0]?.[0];
    const tables =
      candidate
        .exec("SELECT name FROM sqlite_master WHERE type = 'table'")[0]
        ?.values.flat() ?? [];
    if (integrity !== "ok")
      throw new Error("The selected database failed its integrity check.");
    if (!tables.includes("metadata") || !tables.includes("passwords"))
      throw new Error("The selected database is not a Keybox vault.");
  } catch (error) {
    candidate.close();
    if (
      error instanceof Error &&
      error.message.startsWith("The selected database")
    )
      throw error;
    throw new Error("The selected file is not a readable Keybox database.");
  }

  const nextConfig = { ...loadConfig(), db_dir: path.dirname(selected) };
  try {
    saveConfig(nextConfig);
  } catch (error) {
    candidate.close();
    throw error;
  }

  if (initialized) database.close();
  database = candidate;
  config = nextConfig;
  DB_PATH = selected;
  DB_DIR = path.dirname(selected);
  initialized = undefined;
  await ensureDatabase();
}
