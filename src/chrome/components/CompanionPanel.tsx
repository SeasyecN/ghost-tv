import { useEffect, useRef, useState, type ChangeEvent } from "react";
import {
  Bookmark,
  Check,
  ClipboardPaste,
  Download,
  ExternalLink,
  FolderOpen,
  KeyRound,
  Puzzle,
  RefreshCw,
  RotateCcw,
  Upload,
} from "lucide-react";
import { buildOneClickBookmarklet } from "../../adapters/bookmarklet";
import { SITE_ADAPTERS } from "../../adapters/registry";
import { getMessages } from "../../shared/i18n";
import {
  checkForUpdates,
  exportConfigBackup,
  fetchPairingInfo,
  formatClipboardError,
  formatExtensionInstallError,
  importConfigBackup,
  installBrowserExtension,
  navigateStage,
  openReleasePage,
  playFromClipboard,
  quitApp,
  regeneratePairingToken,
  resetWindowPosition,
} from "../../shared/tauri";
import { updateSpotlightVars } from "../../shared/theme";
import type {
  AppStateSnapshot,
  BackupImportMode,
  BrowserExtensionTarget,
  UpdateCheckInfo,
} from "../../shared/types";

async function copyTextToClipboard(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // Fall back to execCommand below.
  }

  try {
    const textarea = document.createElement("textarea");
    textarea.value = text;
    textarea.setAttribute("readonly", "");
    textarea.style.position = "fixed";
    textarea.style.opacity = "0";
    document.body.appendChild(textarea);
    textarea.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(textarea);
    return ok;
  } catch {
    return false;
  }
}

interface CompanionPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice: (message: string | null) => void;
}

export function CompanionPanel({
  state,
  onStateChange,
  onNotice,
}: CompanionPanelProps) {
  const [bookmarkletCopied, setBookmarkletCopied] = useState(false);
  const [pairingCopied, setPairingCopied] = useState(false);
  const [pairingStatus, setPairingStatus] = useState<string | null>(null);
  const [extensionStatus, setExtensionStatus] = useState<string | null>(null);
  const [installingBrowser, setInstallingBrowser] =
    useState<BrowserExtensionTarget | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckInfo | null>(null);
  const [backupStatus, setBackupStatus] = useState<string | null>(null);
  const [backupBusy, setBackupBusy] = useState(false);
  const backupInputRef = useRef<HTMLInputElement | null>(null);
  const importModeRef = useRef<BackupImportMode>("merge");
  const copiedTimerRef = useRef<number | null>(null);
  const pairingTimerRef = useRef<number | null>(null);
  const mountedRef = useRef(true);
  const t = getMessages(state.locale);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      if (copiedTimerRef.current !== null) {
        window.clearTimeout(copiedTimerRef.current);
        copiedTimerRef.current = null;
      }
      if (pairingTimerRef.current !== null) {
        window.clearTimeout(pairingTimerRef.current);
        pairingTimerRef.current = null;
      }
    };
  }, []);

  async function handleCopyBookmarklet() {
    onNotice(null);
    const code = buildOneClickBookmarklet({ autoGhost: true });
    const copied = await copyTextToClipboard(code);

    if (!copied) {
      onNotice(t.copyBookmarkletFailed);
      return;
    }

    if (!mountedRef.current) {
      return;
    }
    setBookmarkletCopied(true);
    if (copiedTimerRef.current !== null) {
      window.clearTimeout(copiedTimerRef.current);
    }
    copiedTimerRef.current = window.setTimeout(() => {
      setBookmarkletCopied(false);
      copiedTimerRef.current = null;
    }, 2000);
  }

  async function handleCopyPairingToken() {
    onNotice(null);
    setPairingStatus(null);
    try {
      const info = await fetchPairingInfo();
      if (!info.paired || !info.token) {
        onNotice(t.pairingMissingNotice);
        return;
      }
      const copied = await copyTextToClipboard(info.token);
      if (!copied) {
        onNotice(t.copyPairingFailed);
        return;
      }
      if (!mountedRef.current) {
        return;
      }
      setPairingCopied(true);
      setPairingStatus(t.pairingCopiedNotice);
      if (pairingTimerRef.current !== null) {
        window.clearTimeout(pairingTimerRef.current);
      }
      pairingTimerRef.current = window.setTimeout(() => {
        setPairingCopied(false);
        pairingTimerRef.current = null;
      }, 2200);
    } catch {
      onNotice(t.readPairingFailed);
    }
  }

  async function handleRegeneratePairingToken() {
    onNotice(null);
    setPairingStatus(null);
    try {
      const info = await regeneratePairingToken();
      const copied = info.token ? await copyTextToClipboard(info.token) : false;
      if (!mountedRef.current) {
        return;
      }
      setPairingStatus(
        copied ? t.regenPairingCopied : t.regenPairingNoCopy,
      );
    } catch {
      onNotice(t.regenPairingFailed);
    }
  }

  async function handlePlayClipboard() {
    onNotice(null);
    try {
      const next = await playFromClipboard();
      onStateChange(next);
    } catch (err) {
      onNotice(formatClipboardError(err, state.locale));
    }
  }

  async function handleInstallExtension(browser: BrowserExtensionTarget) {
    onNotice(null);
    setExtensionStatus(null);
    setInstallingBrowser(browser);
    try {
      const result = await installBrowserExtension(browser);
      if (mountedRef.current) {
        setExtensionStatus(result.message);
      }
    } catch (err) {
      onNotice(formatExtensionInstallError(err, state.locale));
    } finally {
      if (mountedRef.current) {
        setInstallingBrowser(null);
      }
    }
  }

  async function handleCheckUpdates() {
    onNotice(null);
    setCheckingUpdate(true);
    try {
      const info = await checkForUpdates();
      if (mountedRef.current) {
        setUpdateInfo(info);
      }
    } catch (err) {
      onNotice(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t.checkUpdatesFailed,
      );
    } finally {
      if (mountedRef.current) {
        setCheckingUpdate(false);
      }
    }
  }

  async function handleOpenRelease(url?: string) {
    onNotice(null);
    try {
      await openReleasePage(url);
    } catch (err) {
      onNotice(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t.openReleaseFailed,
      );
    }
  }

  async function handleExportBackup() {
    onNotice(null);
    setBackupStatus(null);
    setBackupBusy(true);
    try {
      const json = await exportConfigBackup();
      const now = new Date();
      const pad = (n: number) => String(n).padStart(2, "0");
      const stamp = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}`;
      const filename = `ghosttv-backup-${stamp}.json`;
      const blob = new Blob([json], { type: "application/json;charset=utf-8" });
      const blobUrl = URL.createObjectURL(blob);
      const anchor = document.createElement("a");
      anchor.href = blobUrl;
      anchor.download = filename;
      document.body.appendChild(anchor);
      anchor.click();
      document.body.removeChild(anchor);
      window.setTimeout(() => URL.revokeObjectURL(blobUrl), 1000);
      if (mountedRef.current) {
        setBackupStatus(t.backupExportedNotice(filename));
      }
    } catch (err) {
      onNotice(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t.exportBackupFailed,
      );
    } finally {
      if (mountedRef.current) {
        setBackupBusy(false);
      }
    }
  }

  function triggerBackupImport(mode: BackupImportMode) {
    onNotice(null);
    setBackupStatus(null);
    importModeRef.current = mode;
    backupInputRef.current?.click();
  }

  async function handleBackupFileChange(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) {
      return;
    }
    onNotice(null);
    setBackupStatus(null);
    setBackupBusy(true);
    try {
      const rawJson = await file.text();
      const result = await importConfigBackup(rawJson, importModeRef.current);
      if (mountedRef.current) {
        onStateChange(result.snapshot);
        setBackupStatus(
          t.importBackupSuccess(result.favoritesCount, result.historyCount),
        );
      }
    } catch (err) {
      onNotice(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t.importBackupFailed,
      );
    } finally {
      if (mountedRef.current) {
        setBackupBusy(false);
      }
    }
  }

  return (
    <>
      {state.handoffPortConflict && (
        <div className="warning-box">{t.portConflictWarning}</div>
      )}

      <section className="panel spotlight-card" onPointerMove={updateSpotlightVars}>
        <div className="panel-heading">{t.companionHeading}</div>
        <div className="drawer-actions">
          <button
            type="button"
            className="primary-action-btn"
            disabled={installingBrowser !== null}
            onClick={() => void handleInstallExtension("edge")}
          >
            <Puzzle size={13} />
            {installingBrowser === "edge" ? t.preparing : t.installEdgeBtn}
          </button>
          <button
            type="button"
            className="secondary-btn"
            disabled={installingBrowser !== null}
            onClick={() => void handleInstallExtension("chrome")}
          >
            <Puzzle size={13} />
            {installingBrowser === "chrome" ? t.preparing : t.installChromeBtn}
          </button>
          <button
            type="button"
            className="secondary-btn"
            disabled={installingBrowser !== null}
            onClick={() => void handleInstallExtension("open_folder")}
          >
            <FolderOpen size={13} />
            {t.openFolderBtn}
          </button>
        </div>
        {extensionStatus && (
          <div className="install-status-box">{extensionStatus}</div>
        )}
        <p className="quick-connect-tip">{t.companionQuickTip}</p>
        <div className="drawer-actions">
          <button
            type="button"
            className={`secondary-btn ${bookmarkletCopied ? "copied" : ""}`}
            onClick={() => void handleCopyBookmarklet()}
          >
            {bookmarkletCopied ? (
              <>
                <Check size={13} />
                {t.copiedBookmarklet}
              </>
            ) : (
              <>
                <Bookmark size={13} />
                {t.bookmarkletBtn}
              </>
            )}
          </button>
          <button
            type="button"
            className="secondary-btn"
            onClick={() => void handlePlayClipboard()}
          >
            <ClipboardPaste size={13} />
            {t.playClipboardPrefix} ({state.hotkeys.playClipboard || t.disabledLabel})
          </button>
        </div>
        <div className="drawer-actions">
          <button
            type="button"
            className={`secondary-btn ${pairingCopied ? "copied" : ""}`}
            onClick={() => void handleCopyPairingToken()}
          >
            {pairingCopied ? (
              <>
                <Check size={13} />
                {t.copiedPairingBtn}
              </>
            ) : (
              <>
                <KeyRound size={13} />
                {t.copyPairingBtn}
              </>
            )}
          </button>
          <button
            type="button"
            className="secondary-btn"
            onClick={() => void handleRegeneratePairingToken()}
          >
            <RefreshCw size={13} />
            {t.regenPairingBtn}
          </button>
        </div>
        {pairingStatus && (
          <div className="install-status-box">{pairingStatus}</div>
        )}
      </section>

      <section className="panel spotlight-card" onPointerMove={updateSpotlightVars}>
        <div className="panel-heading">{t.adaptersHeading}</div>
        <div className="adapter-pills">
          {SITE_ADAPTERS.filter((adapter) => Boolean(adapter.homeUrl)).map(
            (adapter) => (
              <button
                type="button"
                key={adapter.id}
                className="adapter-pill"
                onClick={() =>
                  void navigateStage(adapter.homeUrl).then(onStateChange)
                }
              >
                <span
                  className="site-dot"
                  style={{ backgroundColor: adapter.accentColor }}
                />
                {adapter.name}
              </button>
            ),
          )}
          <button
            type="button"
            className="adapter-pill"
            onClick={() =>
              void navigateStage("ghosttv://home").then(onStateChange)
            }
          >
            <span
              className="site-dot"
              style={{ backgroundColor: "#38bdf8" }}
            />
            {t.localHomePill}
          </button>
        </div>
        <div className="drawer-actions">
          <button
            type="button"
            className="secondary-btn"
            disabled={checkingUpdate}
            onClick={() => void handleCheckUpdates()}
          >
            <Download size={13} />
            {checkingUpdate
              ? t.checkingUpdatesBtn
              : `${t.checkUpdatesBtn} (${t.currentVersionPrefix}${state.appVersion})`}
          </button>
          <button
            type="button"
            className="secondary-btn"
            onClick={() => void resetWindowPosition()}
          >
            {t.resetWindowBtn}
          </button>
          <button
            type="button"
            className="secondary-btn"
            onClick={() => void quitApp()}
          >
            {t.quitGhostTvBtn}
          </button>
        </div>
        {updateInfo && (
          <div
            className={`update-status-box ${updateInfo.hasUpdate ? "has-update" : ""}`}
          >
            <div className="update-status-header">
              <span>
                {updateInfo.hasUpdate
                  ? `${t.updateAvailablePrefix}${updateInfo.latestVersion}`
                  : `${t.updateUpToDatePrefix}${updateInfo.currentVersion}`}
              </span>
              {updateInfo.hasUpdate && (
                <button
                  type="button"
                  className="primary-action-btn"
                  onClick={() => void handleOpenRelease(updateInfo.releaseUrl)}
                >
                  <ExternalLink size={12} />
                  {t.openReleasePageBtn}
                </button>
              )}
            </div>
            {updateInfo.hasUpdate && updateInfo.notes.length > 0 && (
              <ul className="update-notes-list">
                {updateInfo.notes.map((line, idx) => (
                  <li key={`${idx}-${line.slice(0, 16)}`}>{line}</li>
                ))}
              </ul>
            )}
          </div>
        )}

        <div className="panel-sub-divider" />
        <div className="backup-header">
          <span className="panel-heading">{t.backupHeading}</span>
          <span className="control-sub">{t.backupSub}</span>
        </div>
        <input
          ref={backupInputRef}
          type="file"
          accept=".json,application/json"
          hidden
          onChange={(e) => void handleBackupFileChange(e)}
        />
        <div className="drawer-actions">
          <button
            type="button"
            className="secondary-btn"
            disabled={backupBusy}
            onClick={() => void handleExportBackup()}
          >
            <Download size={13} />
            {t.exportBackupBtn}
          </button>
          <button
            type="button"
            className="secondary-btn"
            disabled={backupBusy}
            onClick={() => triggerBackupImport("merge")}
          >
            <Upload size={13} />
            {t.importMergeBtn}
          </button>
          <button
            type="button"
            className="secondary-btn"
            disabled={backupBusy}
            onClick={() => triggerBackupImport("replace")}
          >
            <RotateCcw size={13} />
            {t.importReplaceBtn}
          </button>
        </div>
        {backupStatus && (
          <div className="install-status-box">{backupStatus}</div>
        )}
      </section>
    </>
  );
}
