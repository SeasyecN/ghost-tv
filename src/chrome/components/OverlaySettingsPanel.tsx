import { useEffect, useRef, useState, type CSSProperties } from "react";
import { RefreshCw } from "lucide-react";
import { getMessages, type AppLocale } from "../../shared/i18n";
import {
  fetchMonitors,
  moveToMonitor,
  setAutostart,
  updateSettings,
} from "../../shared/tauri";
import { updateSpotlightVars } from "../../shared/theme";
import type {
  AppStateSnapshot,
  MonitorInfo,
  SearchEngineId,
  ThemeMode,
} from "../../shared/types";

interface OverlaySettingsPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice?: (message: string | null) => void;
}

const LOCALE_OPTIONS: ReadonlyArray<{ value: AppLocale; label: string }> = [
  { value: "zh-CN", label: "中文" },
  { value: "en-US", label: "English" },
];

const THEME_OPTIONS: ReadonlyArray<ThemeMode> = ["system", "dark", "light"];

const SEARCH_ENGINE_OPTIONS: ReadonlyArray<SearchEngineId> = [
  "bilibili",
  "youtube",
  "twitch",
];

function rangeStyle(value: number, min: number, max: number): CSSProperties {
  const ratio = max > min ? (value - min) / (max - min) : 0;
  const clamped = Math.max(0, Math.min(100, Math.round(ratio * 100)));
  return { "--range-progress": `${clamped}%` } as CSSProperties;
}

export function OverlaySettingsPanel({
  state,
  onStateChange,
  onNotice,
}: OverlaySettingsPanelProps) {
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [movingMonitor, setMovingMonitor] = useState<number | null>(null);
  const [draftOpacity, setDraftOpacity] = useState<number | null>(null);
  const [draftDodgeOpacity, setDraftDodgeOpacity] = useState<number | null>(
    null,
  );
  const [draftDodgePadding, setDraftDodgePadding] = useState<number | null>(
    null,
  );
  const opacityTimerRef = useRef<number | null>(null);
  const dodgeTimerRef = useRef<number | null>(null);
  const paddingTimerRef = useRef<number | null>(null);
  const pendingOpacityRef = useRef<number | null>(null);
  const pendingDodgeRef = useRef<number | null>(null);
  const pendingPaddingRef = useRef<number | null>(null);
  const t = getMessages(state.locale);

  useEffect(() => {
    return () => {
      if (opacityTimerRef.current !== null) {
        window.clearTimeout(opacityTimerRef.current);
      }
      if (dodgeTimerRef.current !== null) {
        window.clearTimeout(dodgeTimerRef.current);
      }
      if (paddingTimerRef.current !== null) {
        window.clearTimeout(paddingTimerRef.current);
      }
    };
  }, []);

  function flushOpacity(immediate?: number) {
    if (opacityTimerRef.current !== null) {
      window.clearTimeout(opacityTimerRef.current);
      opacityTimerRef.current = null;
    }
    const target = immediate ?? pendingOpacityRef.current;
    pendingOpacityRef.current = null;
    if (target !== null) {
      void updateSettings({ opacity: target }).then(onStateChange);
    }
  }

  function scheduleOpacity(next: number) {
    setDraftOpacity(next);
    pendingOpacityRef.current = next;
    if (opacityTimerRef.current === null) {
      opacityTimerRef.current = window.setTimeout(() => {
        opacityTimerRef.current = null;
        const val = pendingOpacityRef.current;
        pendingOpacityRef.current = null;
        if (val !== null) {
          void updateSettings({ opacity: val }).then(onStateChange);
        }
      }, 45);
    }
  }

  function flushDodgeOpacity(immediate?: number) {
    if (dodgeTimerRef.current !== null) {
      window.clearTimeout(dodgeTimerRef.current);
      dodgeTimerRef.current = null;
    }
    const target = immediate ?? pendingDodgeRef.current;
    pendingDodgeRef.current = null;
    if (target !== null) {
      void updateSettings({ dodgeOpacity: target }).then(onStateChange);
    }
  }

  function scheduleDodgeOpacity(next: number) {
    setDraftDodgeOpacity(next);
    pendingDodgeRef.current = next;
    if (dodgeTimerRef.current === null) {
      dodgeTimerRef.current = window.setTimeout(() => {
        dodgeTimerRef.current = null;
        const val = pendingDodgeRef.current;
        pendingDodgeRef.current = null;
        if (val !== null) {
          void updateSettings({ dodgeOpacity: val }).then(onStateChange);
        }
      }, 45);
    }
  }

  function flushDodgePadding(immediate?: number) {
    if (paddingTimerRef.current !== null) {
      window.clearTimeout(paddingTimerRef.current);
      paddingTimerRef.current = null;
    }
    const target = immediate ?? pendingPaddingRef.current;
    pendingPaddingRef.current = null;
    if (target !== null) {
      void updateSettings({ dodgePaddingPx: target }).then(onStateChange);
    }
  }

  function scheduleDodgePadding(next: number) {
    setDraftDodgePadding(next);
    pendingPaddingRef.current = next;
    if (paddingTimerRef.current === null) {
      paddingTimerRef.current = window.setTimeout(() => {
        paddingTimerRef.current = null;
        const val = pendingPaddingRef.current;
        pendingPaddingRef.current = null;
        if (val !== null) {
          void updateSettings({ dodgePaddingPx: val }).then(onStateChange);
        }
      }, 45);
    }
  }

  const displayedOpacity = draftOpacity ?? state.opacity;
  const displayedDodgeOpacity = draftDodgeOpacity ?? state.dodgeOpacity;
  const displayedDodgePadding = draftDodgePadding ?? state.dodgePaddingPx;

  const themeLabel = (mode: ThemeMode): string => {
    switch (mode) {
      case "dark":
        return t.themeDark;
      case "light":
        return t.themeLight;
      case "system":
      default:
        return t.themeSystem;
    }
  };

  const searchEngineLabel = (engine: SearchEngineId): string => {
    switch (engine) {
      case "youtube":
        return t.searchEngineYouTube;
      case "twitch":
        return t.searchEngineTwitch;
      case "bilibili":
      default:
        return t.searchEngineBilibili;
    }
  };

  useEffect(() => {
    let active = true;
    void fetchMonitors()
      .then((list) => {
        if (active) {
          setMonitors(list);
        }
      })
      .catch(() => {
        if (active) {
          setMonitors([]);
        }
      });
    return () => {
      active = false;
    };
  }, [state.locale]);

  function refreshMonitors() {
    onNotice?.(null);
    void fetchMonitors()
      .then(setMonitors)
      .catch(() => onNotice?.(t.listMonitorsFailed));
  }

  function handleMoveMonitor(index: number) {
    onNotice?.(null);
    setMovingMonitor(index);
    void moveToMonitor(index)
      .then(setMonitors)
      .catch((err) => {
        onNotice?.(
          typeof err === "string"
            ? err
            : err instanceof Error
              ? err.message
              : t.moveMonitorFailed,
        );
      })
      .finally(() => setMovingMonitor(null));
  }

  return (
    <section
      className="panel spotlight-card"
      onPointerMove={updateSpotlightVars}
    >
      <div className="panel-heading">{t.overlaySection}</div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.languageLabel}</span>
          <span className="control-sub">{t.languageSub}</span>
        </div>
        <div
          className="locale-switch"
          role="group"
          aria-label={t.languageLabel}
        >
          {LOCALE_OPTIONS.map((option) => (
            <button
              type="button"
              key={option.value}
              className={`adapter-pill ${state.locale === option.value ? "active" : ""}`}
              onClick={() => {
                if (state.locale !== option.value) {
                  void updateSettings({ locale: option.value }).then(
                    onStateChange,
                  );
                }
              }}
            >
              {option.label}
            </button>
          ))}
        </div>
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.themeLabel}</span>
          <span className="control-sub">{t.themeSub}</span>
        </div>
        <div
          className="locale-switch"
          role="group"
          aria-label={t.themeLabel}
        >
          {THEME_OPTIONS.map((mode) => (
            <button
              type="button"
              key={mode}
              className={`adapter-pill ${state.themeMode === mode ? "active" : ""}`}
              onClick={() => {
                if (state.themeMode !== mode) {
                  void updateSettings({ themeMode: mode }).then(
                    onStateChange,
                  );
                }
              }}
            >
              {themeLabel(mode)}
            </button>
          ))}
        </div>
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.searchEngineLabel}</span>
          <span className="control-sub">{t.searchEngineSub}</span>
        </div>
        <div
          className="locale-switch"
          role="group"
          aria-label={t.searchEngineLabel}
        >
          {SEARCH_ENGINE_OPTIONS.map((engine) => (
            <button
              type="button"
              key={engine}
              className={`adapter-pill ${state.searchEngine === engine ? "active" : ""}`}
              onClick={() => {
                if (state.searchEngine !== engine) {
                  void updateSettings({ searchEngine: engine }).then(
                    onStateChange,
                  );
                }
              }}
            >
              {searchEngineLabel(engine)}
            </button>
          ))}
        </div>
      </div>

      <div className="panel-sub-divider" />

      <div className="slider-row">
        <div className="slider-top">
          <span>{t.windowOpacity}</span>
          <div className="opacity-stepper">
            <button
              type="button"
              className="stepper-btn"
              onClick={() => {
                setDraftOpacity(null);
                flushOpacity(
                  Math.max(
                    0.2,
                    Math.round((state.opacity - 0.1) * 100) / 100,
                  ),
                );
              }}
            >
              {t.opacityDownBtn}
            </button>
            <span className="slider-val">
              {Math.round(displayedOpacity * 100)}%
            </span>
            <button
              type="button"
              className="stepper-btn"
              onClick={() => {
                setDraftOpacity(null);
                flushOpacity(
                  Math.min(1, Math.round((state.opacity + 0.1) * 100) / 100),
                );
              }}
            >
              {t.opacityUpBtn}
            </button>
          </div>
        </div>
        <input
          type="range"
          min={20}
          max={100}
          step={1}
          style={rangeStyle(Math.round(displayedOpacity * 100), 20, 100)}
          value={Math.round(displayedOpacity * 100)}
          onChange={(e) => scheduleOpacity(Number(e.target.value) / 100)}
          onPointerUp={() => {
            flushOpacity();
            setDraftOpacity(null);
          }}
          onBlur={() => {
            flushOpacity();
            setDraftOpacity(null);
          }}
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.cursorDodgeLabel}</span>
          <span className="control-sub">{t.cursorDodgeSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.cursorDodge}
          aria-label={t.cursorDodgeAria}
          className={`switch ${state.cursorDodge ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              cursorDodge: !state.cursorDodge,
            }).then(onStateChange)
          }
        />
      </div>

      <div className={`slider-row ${!state.cursorDodge ? "dimmed" : ""}`}>
        <div className="slider-top">
          <span>{t.dodgeOpacityLabel}</span>
          <span className="slider-val">
            {Math.round(displayedDodgeOpacity * 100)}%
          </span>
        </div>
        <input
          type="range"
          min={4}
          max={50}
          step={1}
          style={rangeStyle(Math.round(displayedDodgeOpacity * 100), 4, 50)}
          value={Math.round(displayedDodgeOpacity * 100)}
          onChange={(e) => scheduleDodgeOpacity(Number(e.target.value) / 100)}
          onPointerUp={() => {
            flushDodgeOpacity();
            setDraftDodgeOpacity(null);
          }}
          onBlur={() => {
            flushDodgeOpacity();
            setDraftDodgeOpacity(null);
          }}
        />
      </div>

      <div className={`slider-row ${!state.cursorDodge ? "dimmed" : ""}`}>
        <div className="slider-top">
          <span>{t.dodgePaddingLabel}</span>
          <span className="slider-val">{displayedDodgePadding} px</span>
        </div>
        <input
          type="range"
          min={0}
          max={64}
          step={2}
          style={rangeStyle(displayedDodgePadding, 0, 64)}
          value={displayedDodgePadding}
          onChange={(e) => scheduleDodgePadding(Number(e.target.value))}
          onPointerUp={() => {
            flushDodgePadding();
            setDraftDodgePadding(null);
          }}
          onBlur={() => {
            flushDodgePadding();
            setDraftDodgePadding(null);
          }}
        />
      </div>

      <div className="panel-sub-divider" />

      <div className="control-row">
        <div className="control-label">
          <span>{t.restoreFocusLabel}</span>
          <span className="control-sub">{t.restoreFocusSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.restoreGameFocus}
          aria-label={t.restoreFocusAria}
          className={`switch ${state.restoreGameFocus ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              restoreGameFocus: !state.restoreGameFocus,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.pureModeLabel}</span>
          <span className="control-sub">{t.pureModeSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.pureMode}
          aria-label={t.pureModeAria}
          className={`switch ${state.pureMode ? "on" : ""}`}
          onClick={() =>
            void updateSettings({ pureMode: !state.pureMode }).then(
              onStateChange,
            )
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.memorySaverLabel}</span>
          <span className="control-sub">{t.memorySaverSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.memorySaver}
          aria-label={t.memorySaverAria}
          className={`switch ${state.memorySaver ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              memorySaver: !state.memorySaver,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.edgeSnapLabel}</span>
          <span className="control-sub">{t.edgeSnapSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.edgeSnap}
          aria-label={t.edgeSnapAria}
          className={`switch ${state.edgeSnap ? "on" : ""}`}
          onClick={() =>
            void updateSettings({ edgeSnap: !state.edgeSnap }).then(
              onStateChange,
            )
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.minimizeToTrayLabel}</span>
          <span className="control-sub">{t.minimizeToTraySub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.minimizeToTray}
          aria-label={t.minimizeToTrayAria}
          className={`switch ${state.minimizeToTray ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              minimizeToTray: !state.minimizeToTray,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.bossPauseLabel}</span>
          <span className="control-sub">{t.bossPauseSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.bossPauseMedia}
          aria-label={t.bossPauseAria}
          className={`switch ${state.bossPauseMedia ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              bossPauseMedia: !state.bossPauseMedia,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.autostartLabel}</span>
          <span className="control-sub">{t.autostartSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.autostart}
          aria-label={t.autostartAria}
          className={`switch ${state.autostart ? "on" : ""}`}
          onClick={() => {
            onNotice?.(null);
            void setAutostart(!state.autostart)
              .then(onStateChange)
              .catch((err) => {
                onNotice?.(
                  typeof err === "string"
                    ? err
                    : err instanceof Error
                      ? err.message
                      : t.autostartFailed,
                );
              });
          }}
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.rememberLockLabel}</span>
          <span className="control-sub">{t.rememberLockSub}</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={state.rememberClickThrough}
          aria-label={t.rememberLockAria}
          className={`switch ${state.rememberClickThrough ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              rememberClickThrough: !state.rememberClickThrough,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="monitor-switcher">
        <div className="monitor-switcher-header">
          <span>{t.targetDisplayLabel}</span>
          <button
            type="button"
            className="inline-link-btn"
            onClick={refreshMonitors}
          >
            <RefreshCw size={11} />
            {t.refresh}
          </button>
        </div>
        <div className="adapter-pills">
          {monitors.map((mon) => (
            <button
              type="button"
              key={`${mon.index}-${mon.width}x${mon.height}`}
              className={`adapter-pill ${mon.isCurrent ? "active" : ""}`}
              disabled={movingMonitor !== null}
              title={`${t.moveMonitorTitlePrefix}${mon.label}`}
              onClick={() => handleMoveMonitor(mon.index)}
            >
              <span
                className="site-dot"
                style={{
                  backgroundColor: mon.isCurrent ? "#38bdf8" : "#64748b",
                }}
              />
              {mon.label}
            </button>
          ))}
        </div>
        {monitors.length <= 1 && (
          <span className="control-sub">{t.singleMonitorHint}</span>
        )}
      </div>
    </section>
  );
}
