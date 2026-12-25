import { useEffect, useRef, useState } from "react";
import {
  Bookmark,
  Check,
  ClipboardPaste,
  FolderOpen,
  KeyRound,
  Puzzle,
  RefreshCw,
} from "lucide-react";
import { buildOneClickBookmarklet } from "../../adapters/bookmarklet";
import { SITE_ADAPTERS } from "../../adapters/registry";
import { getMessages } from "../../shared/i18n";
import {
  fetchPairingInfo,
  formatClipboardError,
  formatExtensionInstallError,
  installBrowserExtension,
  navigateStage,
  playFromClipboard,
  quitApp,
  regeneratePairingToken,
  resetWindowPosition,
} from "../../shared/tauri";
import type {
  AppStateSnapshot,
  BrowserExtensionTarget,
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

  return (
    <>
      {state.handoffPortConflict && (
        <div className="warning-box">{t.portConflictWarning}</div>
      )}

      <section className="panel">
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

      <section className="panel">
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
      </section>
    </>
  );
}
