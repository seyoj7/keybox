import { apiFetch, readApiResponse } from "./api";

export interface VaultEntry {
  id: number;
  website: string;
  username: string;
  password?: string;
  profile: string;
  color?: string;
  icon?: string | null;
  created_at: string;
  updated_at: string;
}

export interface SeedPhraseEntry {
  id: number;
  name: string;
  profile: string;
  created_at: string;
  updated_at: string;
}

export interface SeedPhraseDetails extends SeedPhraseEntry {
  phrase: string;
}

export interface Profile {
  name: string;
  domain: string;
  color: string;
  icon: string | null;
  accounts: VaultEntry[];
  displayName: string;
  displayIcon: string | null;
}

export interface ProfileMetadata {
  customName?: string;
  customImage?: string;
}

export interface InlineProfileEdit {
  isNew?: boolean;
  originalName: string;
  name: string;
  icon: string | null;
}

function createProfile(name: string): Profile {
  return {
    name,
    domain: "Profile",
    color: "#6366f1",
    icon: null,
    accounts: [],
    displayName: name,
    displayIcon: null,
  };
}

function indexOrder(order: string[]): Map<string, number> {
  const ranks = new Map<string, number>();
  order.forEach((key, index) => {
    if (!ranks.has(key)) ranks.set(key, index);
  });
  return ranks;
}

export function buildProfiles(
  entries: VaultEntry[],
  phrases: SeedPhraseEntry[],
  created: Profile[],
  metadata: Record<string, ProfileMetadata>,
  order: string[],
): Profile[] {
  const groups = Object.create(null) as Record<string, Profile>;
  for (const entry of entries) {
    const name = entry.profile || "Default";
    groups[name] ??= createProfile(name);
    groups[name].accounts.push(entry);
  }
  for (const phrase of phrases) {
    groups[phrase.profile] ??= createProfile(phrase.profile);
  }

  const ranks = indexOrder(order);
  return [
    ...Object.values(groups),
    ...created.filter((profile) => !groups[profile.name]),
  ].map((profile) => ({
    ...profile,
    displayName: metadata[profile.name]?.customName || profile.name,
    displayIcon: metadata[profile.name]?.customImage || profile.icon,
  })).sort((left, right) =>
    (ranks.get(left.name) ?? order.length) -
    (ranks.get(right.name) ?? order.length),
  );
}

export function buildMixedRowOrder(
  entries: VaultEntry[],
  phrases: SeedPhraseEntry[],
  order: string[],
): string[] {
  const keys = [
    ...phrases.map((phrase) => `phrase:${phrase.id}`),
    ...entries.map((entry) => `pass:${entry.id}`),
  ];
  const ranks = indexOrder(order);
  const fallback = indexOrder(keys);
  return keys.sort((left, right) =>
    (ranks.get(left) ?? fallback.get(left)!) -
    (ranks.get(right) ?? fallback.get(right)!),
  );
}

export async function fetchVaultStatus(): Promise<{
  initialized: boolean;
  databaseRecovered: boolean;
} | null> {
  const response = await apiFetch("/api/status");
  if (!response.ok) return null;
  const data = await readApiResponse(response);
  return {
    initialized: data.initialized === true,
    databaseRecovered: data.database_recovered === true,
  };
}

async function submitPassword(path: string, password: string, fallback: string) {
  const response = await apiFetch(path, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ password }),
  });
  const data = await readApiResponse(response);
  if (!response.ok) throw new Error(String(data.detail || fallback));
}

export function initializeVault(password: string): Promise<void> {
  return submitPassword("/api/init", password, "Failed to initialize vault");
}

export function unlockVault(password: string): Promise<void> {
  return submitPassword("/api/unlock", password, "Failed to unlock vault");
}

export async function lockVault(): Promise<void> {
  await apiFetch("/api/lock", { method: "POST" });
}

async function fetchVaultData<T>(
  path: string,
  fallback: string,
  detectLocked = false,
): Promise<T> {
  const response = await apiFetch(path);
  if (detectLocked && response.status === 401) throw new Error("VAULT_LOCKED");
  if (!response.ok) throw new Error(fallback);
  return response.json() as Promise<T>;
}

export function fetchEntries(): Promise<VaultEntry[]> {
  return fetchVaultData("/api/entries", "Failed to fetch entries", true);
}

export function fetchEntryDetails(id: number): Promise<VaultEntry> {
  return fetchVaultData(`/api/entries/${id}`, "Failed to fetch entry");
}

export function fetchSeedPhrases(): Promise<SeedPhraseEntry[]> {
  return fetchVaultData("/api/seed-phrases", "Failed to load seed phrases", true);
}

export function fetchSeedPhraseDetails(id: number): Promise<SeedPhraseDetails> {
  return fetchVaultData(`/api/seed-phrases/${id}`, "Failed to load seed phrase");
}
