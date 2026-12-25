import { useEffect, useState } from "react";
import { ShieldCheck } from "lucide-react";
import {
  fetchAppState,
  setDrawerOpen,
  subscribeAppState,
  updateHotkeys,
} from "../shared/tauri";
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
import { TopBar } from "./components/TopBar";
import "./chrome.css";

export function ChromeApp() {
  const [state, setState] = useState<AppStateSnapshot>(DEFAULT_APP_STATE);
  const [notice, setNotice] = useState<string | null>(null);
  const [recordingField, setRecordingField] = useState<HotkeyField | null>(
    null,
  );

  useEffect(() => {
    let active = true;
    void fetchAppState().then((snapshot) => {
      if (active) {
        setState(snapshot);
      }
    });

    const unlistenPromise = subscribeAppState((snapshot) => {
      if (active) {
        setState(snapshot);
      }
    });

    return () => {
      active = false;
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (recordingField !== null) {
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Escape") {
          setRecordingField(null);
          return;
        }
        if (isNumLockOffNumpadEvent(event)) {
          setNotice("请先开启小键盘 NumLock 后再录制小键盘数字或小数点键。");
          return;
        }
        const combo = formatRecordedHotkey(event);
        if (!combo) {
          return;
        }
        const targetField = recordingField;
        setRecordingField(null);
        setNotice(null);
        void updateHotkeys({
          ...state.hotkeys,
          [targetField]: combo,
        })
          .then(setState)
          .catch(() => setNotice("保存快捷键失败，请稍后重试。"));
        return;
      }
      if (event.key === "Escape" && state.drawerOpen) {
        void setDrawerOpen(false).then(setState);
      }
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [recordingField, state.drawerOpen, state.hotkeys]);

  return (
    <div className="chrome-shell">
      <TopBar state={state} onStateChange={setState} onNotice={setNotice} />

      {notice && <div className="error-banner">{notice}</div>}

      {state.drawerOpen && (
        <main className="drawer">
          <div className="drawer-header">
            <h1 className="drawer-title">
              GhostTV 控制中心
              <span className="anticheat-badge">
                <ShieldCheck size={12} />
                零注入 · 防作弊安全
              </span>
            </h1>
            <button
              type="button"
              className="secondary-btn"
              onClick={() => void setDrawerOpen(false).then(setState)}
            >
              返回画面 (Esc)
            </button>
          </div>

          <div className="drawer-grid">
            <OverlaySettingsPanel
              state={state}
              onStateChange={setState}
              onNotice={setNotice}
            />
            <HotkeyRecorderPanel
              hotkeys={state.hotkeys}
              hotkeyWarnings={state.hotkeyWarnings}
              recordingField={recordingField}
              onRecordingFieldChange={setRecordingField}
              onStateChange={setState}
              onNotice={setNotice}
            />
          </div>

          <CompanionPanel
            state={state}
            onStateChange={setState}
            onNotice={setNotice}
          />

          <LibraryPanel
            state={state}
            onStateChange={setState}
            onNotice={setNotice}
          />
        </main>
      )}
    </div>
  );
}
