import { useState, type FormEvent, type WheelEvent } from "react";
import {
  ArrowLeft,
  EyeOff,
  Ghost,
  Home,
  RotateCw,
  SlidersHorizontal,
  Star,
  Tv,
  X,
} from "lucide-react";
import { matchAdapter, resolveNavigationInput } from "../../adapters/registry";
import { getMessages } from "../../shared/i18n";
import { isFavoriteUrl } from "../../shared/libraryUtils";
import {
  hideWindow,
  navigateStage,
  quitApp,
  setClickThrough,
  setDrawerOpen,
  startWindowDrag,
  toggleFavorite,
  triggerStageAction,
  updateSettings,
} from "../../shared/tauri";
import type { AppStateSnapshot } from "../../shared/types";

interface TopBarProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice: (message: string | null) => void;
}

export function TopBar({ state, onStateChange, onNotice }: TopBarProps) {
  const [urlInput, setUrlInput] = useState("");
  const [editingUrl, setEditingUrl] = useState(false);
  const t = getMessages(state.locale);

  const displayedUrl = editingUrl
    ? urlInput
    : state.isLocalStage
      ? ""
      : state.currentUrl;

  const activeAdapter = matchAdapter(state.currentUrl);
  const currentFavorited =
    !state.isLocalStage && isFavoriteUrl(state.favorites, state.currentUrl);

  async function handleSubmitUrl(event: FormEvent) {
    event.preventDefault();
    onNotice(null);
    try {
      const resolved = resolveNavigationInput(urlInput);
      const next = await navigateStage(resolved.url);
      onStateChange(next);
      setEditingUrl(false);
    } catch (err) {
      onNotice(err instanceof Error ? err.message : t.openUrlFailed);
    }
  }

  function handleOpacityWheel(event: WheelEvent) {
    event.preventDefault();
    const delta = event.deltaY < 0 ? 0.05 : -0.05;
    const nextOpacity = Math.max(
      0.2,
      Math.min(1, Math.round((state.opacity + delta) * 100) / 100),
    );
    void updateSettings({ opacity: nextOpacity }).then(onStateChange);
  }

  return (
    <header className="topbar" data-tauri-drag-region>
      <div
        className="drag-brand"
        data-tauri-drag-region
        title={t.dragWindow}
        onMouseDown={(e) => {
          if (e.button === 0) {
            void startWindowDrag();
          }
        }}
      >
        <Ghost size={15} />
        <span className="brand-label">GhostTV</span>
      </div>

      <div className="nav-group">
        <button
          type="button"
          className="icon-btn"
          title={t.back}
          onClick={() => void triggerStageAction("back")}
        >
          <ArrowLeft size={14} />
        </button>
        <button
          type="button"
          className="icon-btn"
          title={t.reload}
          onClick={() => void triggerStageAction("reload")}
        >
          <RotateCw size={13} />
        </button>
        <button
          type="button"
          className={`icon-btn ${state.isLocalStage && !state.drawerOpen ? "active" : ""}`}
          title={t.homeLocalVideo}
          onClick={() =>
            void navigateStage("ghosttv://home").then(onStateChange)
          }
        >
          <Home size={14} />
        </button>
      </div>

      <form className="omnibox-form" onSubmit={(e) => void handleSubmitUrl(e)}>
        <span
          className="site-dot"
          style={{ backgroundColor: activeAdapter.accentColor }}
          title={`${t.currentAdapter}${activeAdapter.name}`}
        />
        <input
          className="omnibox-input"
          value={displayedUrl}
          placeholder={t.omniboxPlaceholder}
          onFocus={(e) => {
            setEditingUrl(true);
            setUrlInput(state.isLocalStage ? "" : state.currentUrl);
            e.currentTarget.select();
          }}
          onBlur={() => setEditingUrl(false)}
          onChange={(e) => setUrlInput(e.target.value)}
        />
      </form>

      {!state.isLocalStage && (
        <button
          type="button"
          className={`icon-btn ${currentFavorited ? "fav-active" : ""}`}
          title={currentFavorited ? t.unfavoritePage : t.favoritePage}
          onClick={() =>
            void toggleFavorite(state.currentUrl)
              .then(onStateChange)
              .catch((err) =>
                onNotice(
                  typeof err === "string"
                    ? err
                    : err instanceof Error
                      ? err.message
                      : t.favoriteUpdateFailed,
                ),
              )
          }
        >
          <Star size={13} fill={currentFavorited ? "currentColor" : "none"} />
        </button>
      )}

      <button
        type="button"
        className={`icon-btn ${state.pureMode ? "active" : ""}`}
        title={`${t.pureMode} (${state.hotkeys.togglePureMode})`}
        onClick={() =>
          void updateSettings({ pureMode: !state.pureMode }).then(onStateChange)
        }
      >
        <Tv size={14} />
      </button>

      <button
        type="button"
        className="opacity-chip"
        title={t.opacityChipTitle}
        onWheel={handleOpacityWheel}
        onClick={() =>
          void setDrawerOpen(!state.drawerOpen).then(onStateChange)
        }
      >
        {Math.round(state.opacity * 100)}%
      </button>

      <button
        type="button"
        className="ghost-btn"
        title={`${t.lockClickThroughTitle} (${state.hotkeys.toggleClickThrough})`}
        onClick={() => void setClickThrough(true).then(onStateChange)}
      >
        <Ghost size={13} />
        <span className="ghost-label">{t.ghostLabel}</span>
      </button>

      <button
        type="button"
        className={`icon-btn ${state.drawerOpen ? "active" : ""}`}
        title={t.settingsAndHotkeys}
        onClick={() =>
          void setDrawerOpen(!state.drawerOpen).then(onStateChange)
        }
      >
        <SlidersHorizontal size={14} />
      </button>

      <button
        type="button"
        className="icon-btn"
        title={`${t.hideToTrayTitle} (${state.hotkeys.bossKey})`}
        onClick={() => void hideWindow()}
      >
        <EyeOff size={14} />
      </button>

      <button
        type="button"
        className="icon-btn danger"
        title={state.minimizeToTray ? t.hideWindowTitle : t.quitAppTitle}
        onClick={() => void (state.minimizeToTray ? hideWindow() : quitApp())}
      >
        <X size={14} />
      </button>
    </header>
  );
}
