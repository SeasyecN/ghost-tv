import { useEffect, useState } from "react";
import { ShieldCheck, X } from "lucide-react";
import { getMessages } from "../shared/i18n";
import {
  fetchAppState,
  setDrawerOpen,
  subscribeAppState,
  updateHotkeys,
} from "../shared/tauri";
import { applyDocumentTheme } from "../shared/theme";
import {
  DEFAULT_APP_STATE,
  type AppStateSnapshot,
  type HotkeyField,
} from "../shared/types";
import { LibraryPanel } from "../shared/LibraryPanel";
import { CompanionPanel } from "./components/CompanionPanel";
import {
  HotkeyRecorderPanel,
  formatRecordedHotkey,
  isNumLockOffNumpadEvent,
} from "./components/HotkeyRecorderPanel";
import { OverlaySettingsPanel } from "./components/OverlaySettingsPanel";
import { QuickControlsPanel } from "./components/QuickControlsPanel";
import { QuickGuidePanel } from "./components/QuickGuidePanel";
import { TopBar, type DrawerTab } from "./components/TopBar";
import "./chrome.css";

export function ChromeApp() {
  const [state, setState] = useState<AppStateSnapshot>(DEFAULT_APP_STATE);
  const [nowMs, setNowMs] = useState(() => Date.now());
  const [drawerTab, setDrawerTab] = useState<DrawerTab>("settings");
  const [notice, setNotice] = useState<string | null>(null);
  const [recordingField, setRecordingField] = useState<HotkeyField | null>(
    null,
  );
  const t = getMessages(state.locale);

  const activeRecordingField = state.drawerOpen ? recordingField : null;

  function applySnapshot(snapshot: AppStateSnapshot) {
    setNowMs(Date.now());
    setState(snapshot);
  }

  useEffect(() => {
    applyDocumentTheme(state.themeMode);
  }, [state.themeMode]);

  useEffect(() => {
    if (state.sleepTimerEndsAtMs === null) {
      return;
    }
    const timer = window.setInterval(() => setNowMs(Date.now()), 15_000);
    return () => window.clearInterval(timer);
  }, [state.sleepTimerEndsAtMs]);

  function handleOpenDrawerTab(tab: DrawerTab) {
    setNotice(null);
    if (state.drawerOpen && drawerTab === tab) {
      setRecordingField(null);
      void setDrawerOpen(false).then(applySnapshot);
      return;
    }
    setDrawerTab(tab);
    if (!state.drawerOpen) {
      void setDrawerOpen(true).then(applySnapshot);
    }
  }

  useEffect(() => {
    let active = true;
    void fetchAppState().then((snapshot) => {
      if (active) {
        applySnapshot(snapshot);
      }
    });

    const unlistenPromise = subscribeAppState((snapshot) => {
      if (active) {
        applySnapshot(snapshot);
        if (!snapshot.drawerOpen) {
          setRecordingField(null);
        }
      }
    });

    return () => {
      active = false;
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const onCaptureKeyDown = (event: KeyboardEvent) => {
      if (activeRecordingField === null) {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") {
        setRecordingField(null);
        return;
      }
      if (isNumLockOffNumpadEvent(event)) {
        setNotice(t.numLockOffNotice);
        return;
      }
      const combo = formatRecordedHotkey(event);
      if (!combo) {
        return;
      }
      const targetField = activeRecordingField;
      setRecordingField(null);
      setNotice(null);
      void updateHotkeys({
        ...state.hotkeys,
        [targetField]: combo,
      })
        .then(applySnapshot)
        .catch(() => setNotice(t.saveHotkeyFailed));
    };
    const onBubbleKeyDown = (event: KeyboardEvent) => {
      if (
        event.defaultPrevented ||
        event.key !== "Escape" ||
        !state.drawerOpen ||
        activeRecordingField !== null
      ) {
        return;
      }
      void setDrawerOpen(false).then(applySnapshot);
    };
    window.addEventListener("keydown", onCaptureKeyDown, true);
    window.addEventListener("keydown", onBubbleKeyDown);
    return () => {
      window.removeEventListener("keydown", onCaptureKeyDown, true);
      window.removeEventListener("keydown", onBubbleKeyDown);
    };
  }, [activeRecordingField, state.drawerOpen, state.hotkeys, t]);

  return (
    <div className="chrome-shell">
      <TopBar
        state={state}
        nowMs={nowMs}
        drawerTab={drawerTab}
        onOpenDrawerTab={handleOpenDrawerTab}
        onStateChange={applySnapshot}
        onNotice={setNotice}
      />

      {notice && (
        <div className="error-banner" role="alert">
          <span className="error-banner-text">{notice}</span>
          <button
            type="button"
            className="error-banner-close"
            title={t.dismissNoticeTitle}
            aria-label={t.dismissNoticeTitle}
            onClick={() => setNotice(null)}
          >
            <X size={13} strokeWidth={2.2} />
          </button>
        </div>
      )}

      {state.drawerOpen && (
        <main className="drawer">
          <div className="ambient-bg drawer-ambient" aria-hidden="true">
            <span className="ambient-orb orb-cyan" />
            <span className="ambient-orb orb-violet" />
            <span className="ambient-orb orb-prism" />
            <span className="ambient-sheen" />
          </div>
          <div className="drawer-header">
            <h1 className="drawer-title">
              {t.drawerTitle}
              <span className="anticheat-badge">
                <ShieldCheck size={12} />
                {t.anticheatBadge}
              </span>
            </h1>
            <div className="drawer-header-actions">
              <div className="drawer-tabs" role="tablist">
                <button
                  type="button"
                  role="tab"
                  aria-selected={drawerTab === "settings"}
                  className={`drawer-tab-btn ${drawerTab === "settings" ? "active" : ""}`}
                  onClick={() => setDrawerTab("settings")}
                >
                  {t.drawerTabSettings}
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={drawerTab === "guide"}
                  className={`drawer-tab-btn ${drawerTab === "guide" ? "active" : ""}`}
                  onClick={() => setDrawerTab("guide")}
                >
                  {t.drawerTabGuide}
                </button>
              </div>
              <button
                type="button"
                className="secondary-btn"
                onClick={() => void setDrawerOpen(false).then(applySnapshot)}
              >
                {t.closeDrawer}
              </button>
            </div>
          </div>

          {drawerTab === "guide" ? (
            <QuickGuidePanel
              state={state}
              onOpenControls={() => setDrawerTab("settings")}
            />
          ) : (
            <>
              <QuickControlsPanel
                state={state}
                nowMs={nowMs}
                onStateChange={applySnapshot}
                onNotice={setNotice}
              />

              <div className="drawer-grid">
                <OverlaySettingsPanel
                  state={state}
                  onStateChange={applySnapshot}
                  onNotice={setNotice}
                />
                <HotkeyRecorderPanel
                  locale={state.locale}
                  hotkeys={state.hotkeys}
                  hotkeyWarnings={state.hotkeyWarnings}
                  recordingField={activeRecordingField}
                  onRecordingFieldChange={setRecordingField}
                  onStateChange={applySnapshot}
                  onNotice={setNotice}
                />
              </div>

              <CompanionPanel
                state={state}
                onStateChange={applySnapshot}
                onNotice={setNotice}
              />

              <LibraryPanel
                state={state}
                onStateChange={applySnapshot}
                onNotice={setNotice}
              />
            </>
          )}
        </main>
      )}
    </div>
  );
}
