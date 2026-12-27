import { useEffect, useState } from "react";
import { RefreshCw } from "lucide-react";
import { getMessages, type AppLocale } from "../../shared/i18n";
import {
  fetchMonitors,
  moveToMonitor,
  setAutostart,
  updateSettings,
} from "../../shared/tauri";
import type { AppStateSnapshot, MonitorInfo } from "../../shared/types";

interface OverlaySettingsPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice?: (message: string | null) => void;
}

const LOCALE_OPTIONS: ReadonlyArray<{ value: AppLocale; label: string }> = [
  { value: "zh-CN", label: "中文" },
  { value: "en-US", label: "English" },
];

export function OverlaySettingsPanel({
  state,
  onStateChange,
  onNotice,
}: OverlaySettingsPanelProps) {
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [movingMonitor, setMovingMonitor] = useState<number | null>(null);
  const t = getMessages(state.locale);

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
    <section className="panel">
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

      <div className="slider-row">
        <div className="slider-top">
          <span>{t.windowOpacity}</span>
          <div className="opacity-stepper">
            <button
              type="button"
              className="stepper-btn"
              onClick={() =>
                void updateSettings({
                  opacity: Math.max(
                    0.2,
                    Math.round((state.opacity - 0.1) * 100) / 100,
                  ),
                }).then(onStateChange)
              }
            >
              {t.opacityDownBtn}
            </button>
            <span className="slider-val">
              {Math.round(state.opacity * 100)}%
            </span>
            <button
              type="button"
              className="stepper-btn"
              onClick={() =>
                void updateSettings({
                  opacity: Math.min(
                    1,
                    Math.round((state.opacity + 0.1) * 100) / 100,
                  ),
                }).then(onStateChange)
              }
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
          value={Math.round(state.opacity * 100)}
          onChange={(e) =>
            void updateSettings({
              opacity: Number(e.target.value) / 100,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.cursorDodgeLabel}</span>
          <span className="control-sub">{t.cursorDodgeSub}</span>
        </div>
        <button
          type="button"
          aria-label={t.cursorDodgeAria}
          className={`switch ${state.cursorDodge ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              cursorDodge: !state.cursorDodge,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="slider-row">
        <div className="slider-top">
          <span>{t.dodgeOpacityLabel}</span>
          <span className="slider-val">
            {Math.round(state.dodgeOpacity * 100)}%
          </span>
        </div>
        <input
          type="range"
          min={4}
          max={50}
          step={1}
          value={Math.round(state.dodgeOpacity * 100)}
          onChange={(e) =>
            void updateSettings({
              dodgeOpacity: Number(e.target.value) / 100,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>{t.restoreFocusLabel}</span>
          <span className="control-sub">{t.restoreFocusSub}</span>
        </div>
        <button
          type="button"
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
