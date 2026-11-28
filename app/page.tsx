"use client";

import React, { useState, useEffect, useCallback } from "react";
import dynamic from "next/dynamic";
import { Lock, Eye, EyeOff, ArrowRight, Fingerprint } from "lucide-react";
import { Navbar } from "./components/Navbar";
import { Footer } from "./components/Footer";

import SpecularButton from "./components/SpecularButton";
import { apiFetch, readApiResponse } from "./lib/api";
import { getElectronAPI } from "./lib/electron";
import {
  fetchVaultStatus,
  initializeVault,
  lockVault,
  unlockVault,
} from "./lib/vault";
import { scheduleIdleWork } from "./lib/browser";
import styles from "./page.module.css";

const SideRays = dynamic(() => import("./components/SideRays"), { ssr: false });
const VaultDashboard = dynamic(
  () => import("./vault/VaultDashboard").then((module) => module.VaultDashboard),
  { loading: () => <p role="status">Opening vault...</p> },
);

// ── Component ───────────────────────────────────────────────

export default function Home() {
  const [isUnlocked, setIsUnlocked] = useState(false);
  const [ambientReady, setAmbientReady] = useState(false);
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [showConfirmPassword, setShowConfirmPassword] = useState(false);
  const [isVaultInitialized, setIsVaultInitialized] = useState<boolean | null>(
    null,
  );
  const [databaseRecoveryNotice, setDatabaseRecoveryNotice] = useState(false);
  const [isImportingDatabase, setIsImportingDatabase] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const electronAPI = getElectronAPI();

  useEffect(() => {
    fetchVaultStatus()
      .then((initialized) => {
        if (initialized !== null) {
          setIsVaultInitialized(initialized.initialized);
          setDatabaseRecoveryNotice(initialized.databaseRecovered);
        }
      })
      .catch((err) => console.error("Failed to check vault status:", err));
  }, []);

  useEffect(() => {
    if (isVaultInitialized === null || isUnlocked || ambientReady) return;
    return scheduleIdleWork(() => setAmbientReady(true));
  }, [isVaultInitialized, isUnlocked, ambientReady]);

  const handleLocateDatabase = useCallback(async () => {
    setIsImportingDatabase(true);
    setError(null);
    try {
      const selectedPath = await electronAPI?.locateDatabase?.();
      if (electronAPI?.locateDatabase && !selectedPath) return;
      const res = await apiFetch("/api/db-location/locate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(selectedPath ? { path: selectedPath } : {}),
      });
      const data = await readApiResponse(res);
      if (!res.ok)
        throw new Error(String(data.detail || "Failed to locate the database"));

      const status = await fetchVaultStatus();
      if (!status)
        throw new Error(
          "Database was imported, but its status could not be read.",
        );
      setIsVaultInitialized(status.initialized);
      setDatabaseRecoveryNotice(false);
    } catch (err: unknown) {
      setError(
        err instanceof Error ? err.message : "Failed to locate the database",
      );
    } finally {
      setIsImportingDatabase(false);
    }
  }, [electronAPI]);

  const handleUnlock = useCallback(
    async (e: React.FormEvent) => {
      e.preventDefault();
      if (!password) return;

      if (isVaultInitialized === false && password !== confirmPassword) {
        setError("Passwords do not match");
        return;
      }

      setError(null);
      try {
        if (isVaultInitialized === false) {
          await initializeVault(password);
          setIsVaultInitialized(true);
        } else {
          await unlockVault(password);
        }
        setIsUnlocked(true);
      } catch (err: unknown) {
        const message =
          err instanceof Error ? err.message : "An error occurred";
        setError(message);
      }
    },
    [password, confirmPassword, isVaultInitialized],
  );

  const handleLockVault = useCallback(async () => {
    try {
      await lockVault();
    } finally {
      setIsUnlocked(false);
      setPassword("");
      setConfirmPassword("");
    }
  }, []);

  useEffect(() => {
    if (!isUnlocked) return;

    let timer: ReturnType<typeof setTimeout> | undefined;
    let expired = false;
    let timeoutMs: number | null = null;

    const resetTimer = () => {
      if (timer) clearTimeout(timer);
      if (timeoutMs === null || expired) return;
      timer = setTimeout(() => {
        expired = true;
        void handleLockVault().catch((err) =>
          console.error("Failed to notify backend of auto-lock:", err),
        );
      }, timeoutMs);
    };

    const loadTimeout = async () => {
      try {
        const res = await apiFetch("/api/settings");
        if (!res.ok) return;
        const settings = await res.json();
        timeoutMs =
          settings.autoLock === "never"
            ? null
            : ["5", "15", "60"].includes(settings.autoLock)
              ? Number(settings.autoLock) * 60_000
              : 5 * 60_000;
        resetTimer();
      } catch (err) {
        console.error("Failed to load auto-lock setting:", err);
      }
    };

    const onActivity = () => resetTimer();
    const onSettingChanged = () => void loadTimeout();
    window.addEventListener("keybox-api-activity", onActivity);
    window.addEventListener("keybox-auto-lock-changed", onSettingChanged);
    window.addEventListener("pointerdown", onActivity);
    window.addEventListener("keydown", onActivity);
    window.addEventListener("touchstart", onActivity);
    void loadTimeout();

    return () => {
      if (timer) clearTimeout(timer);
      window.removeEventListener("keybox-api-activity", onActivity);
      window.removeEventListener("keybox-auto-lock-changed", onSettingChanged);
      window.removeEventListener("pointerdown", onActivity);
      window.removeEventListener("keydown", onActivity);
      window.removeEventListener("touchstart", onActivity);
    };
  }, [isUnlocked, handleLockVault]);

  // ── Unlocked state: Vault dashboard ───────────────────────

  if (isUnlocked) {
    return (
      <div className={styles.pageContainer}>
        <main className={styles.mainFrame}>
          <VaultDashboard onLockVault={handleLockVault} />
        </main>
      </div>
    );
  }

  // ── Locked state: Login screen ────────────────────────────

  const isSetupMode = isVaultInitialized === false;

  return (
    <div className={styles.pageContainer}>
      <main className={styles.mainFrame}>
        {/* Background Ambient Glowing Ribbon Wave */}
        <div className={styles.backgroundAura}>
          <div className={styles.baseDarkCanvas} />
          <div style={{ position: "absolute", inset: 0, opacity: 0.6 }}>
            {ambientReady && (
              <SideRays
                speed={2.5}
                rayColor1="#EAB308"
                rayColor2="#96c8ff"
                intensity={2}
                spread={2}
                origin="top-right"
                tilt={0}
                saturation={1.5}
                blend={0.75}
                falloff={1.6}
                opacity={1.0}
              />
            )}
          </div>
        </div>

        {/* Window Top Titlebar */}
        <Navbar />

        {/* Center Content */}
        <div className={styles.centerContent}>
          <h1 className={styles.mainTitle}>
            Keep your passwords
            <br />
            <span className={styles.titleHighlight}>Encrypted.</span>
          </h1>

          <p className={styles.subtitle}>
            {isSetupMode
              ? "Set up your vault with a strong master password."
              : "Everything stays encrypted on this device."}
          </p>

          {/* Master Password Form */}
          <form onSubmit={handleUnlock} className={styles.masterPasswordForm}>
            <div className={styles.inputContainer}>
              <Lock className={styles.lockIcon} />
              <input
                type={showPassword ? "text" : "password"}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder={
                  isSetupMode ? "Create Master Password" : "Master Password"
                }
                className={styles.passwordInput}
              />
              <button
                type="button"
                onClick={() => setShowPassword(!showPassword)}
                title={showPassword ? "Hide password" : "Show password"}
                className={styles.eyeButton}
              >
                {showPassword ? (
                  <Eye className={styles.eyeIcon} />
                ) : (
                  <EyeOff className={styles.eyeIcon} />
                )}
              </button>
            </div>

            {isSetupMode && (
              <div className={styles.inputContainer}>
                <Lock className={styles.lockIcon} />
                <input
                  type={showConfirmPassword ? "text" : "password"}
                  value={confirmPassword}
                  onChange={(e) => setConfirmPassword(e.target.value)}
                  placeholder="Confirm Master Password"
                  className={styles.passwordInput}
                />
                <button
                  type="button"
                  onClick={() => setShowConfirmPassword(!showConfirmPassword)}
                  title={
                    showConfirmPassword ? "Hide password" : "Show password"
                  }
                  className={styles.eyeButton}
                >
                  {showConfirmPassword ? (
                    <Eye className={styles.eyeIcon} />
                  ) : (
                    <EyeOff className={styles.eyeIcon} />
                  )}
                </button>
              </div>
            )}

          {databaseRecoveryNotice && (
            <div className={styles.databaseRecoveryNotice} role="status">
              The damaged database was moved to a <code>corrupted-database</code>
              folder (numbered if needed), and a fresh database is ready. Locate
              a backup or create a new vault.
            </div>
          )}

          {error && <div className={styles.errorMessage}>{error}</div>}

            {/* Unlock Vault Button */}
            <SpecularButton
              type="submit"
              size="lg"
              radius={14}
              tint="var(--accent-primary)"
              tintOpacity={1}
              textColor="var(--accent-btn-text)"
              lineColor="#ffffff"
              baseColor="#6366f1"
              intensity={1}
              shineSize={15}
              shineFade={30}
              thickness={1.5}
              speed={0.35}
              followMouse={true}
              proximity={0}
              animateOnlyOnHover={true}
              className={styles.unlockButton}
            >
              <span>{isSetupMode ? "Create Vault" : "Unlock Vault"}</span>
              <ArrowRight className={styles.arrowIcon} />
            </SpecularButton>
          </form>

          {isVaultInitialized === false && (
            <div className={styles.locateDatabase}>
              <span>Already have a Keybox vault?</span>
              <button
                type="button"
                onClick={handleLocateDatabase}
                disabled={isImportingDatabase}
                className={styles.locateDatabaseButton}
              >
                {isImportingDatabase
                  ? "Locating database…"
                  : "Locate existing database"}
              </button>
            </div>
          )}

          {isVaultInitialized !== false && (
            <>
              <div className={styles.dividerContainer}>
                <div className={styles.dividerLine} />
                <span className={styles.dividerText}>or</span>
                <div className={styles.dividerLine} />
              </div>
              <SpecularButton
                type="button"
                disabled
                size="lg"
                radius={16}
                tint="var(--bg-surface)"
                tintOpacity={0.8}
                blur={14}
                textColor="var(--text-main)"
                lineColor="#818cf8"
                baseColor="#263147"
                intensity={1.1}
                shineSize={20}
                shineFade={35}
                thickness={1.3}
                speed={0.3}
                followMouse={true}
                proximity={0}
                animateOnlyOnHover={true}
                className={styles.helloCard}
              >
                <div className={styles.helloContent}>
                  <div className={styles.helloIconContainer}>
                    <Fingerprint className={styles.helloFingerprint} />
                  </div>
                  <div className={styles.helloTextContainer}>
                    <div className={styles.helloTitle}>Use Windows Hello</div>
                    <div className={styles.helloSubtitle}>
                      Unavailable for now
                    </div>
                  </div>
                </div>
              </SpecularButton>
            </>
          )}
        </div>

        {/* Footer */}
        <Footer />
      </main>
    </div>
  );
}
