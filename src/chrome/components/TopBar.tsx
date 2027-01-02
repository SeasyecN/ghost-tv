import {
  useState,
  type CSSProperties,
  type FormEvent,
  type KeyboardEvent,
  type WheelEvent,
} from "react";
import {
  ArrowLeft,
  EyeOff,
  Ghost,
  HelpCircle,
  Home,
  Moon,
  Play,
  RotateCw,
  SlidersHorizontal,
  Star,
  Tv,
  Volume2,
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
  startWindowDrag,
  toggleFavorite,
  triggerStageAction,
  updateSettings,
} from "../../shared/tauri";
import type { AppStateSnapshot } from "../../shared/types";

export type DrawerTab = "settings" | "guide";

export function formatCompactDisplayUrl(rawUrl: string): string {
  const trimmed = rawUrl.trim();
  if (!trimmed || trimmed === "ghosttv://home") {
    return "";
  }
  try {
    const parsed = new URL(trimmed);
    const host = parsed.hostname.replace(/^www\./i, "");
    const port = parsed.port ? `:${parsed.port}` : "";
    const path = parsed.pathname === "/" ? "" : parsed.pathname;
    return `${host}${port}${path}${parsed.search}${parsed.hash}`;
  } catch {
    return trimmed.replace(/^https?:\/\/(?:www\.)?/i, "");
  }
}

interface TopBarProps {
  state: AppStateSnapshot;
  nowMs: number;
  drawerTab: DrawerTab;
  onOpenDrawerTab: (tab: DrawerTab) => void;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice: (message: string | null) => void;
}

export function computeRemainingMinutes(
  endsAtMs: number | null,
  nowMs: number = Date.now(),
): number | null {
  if (endsAtMs === null || !Number.isFinite(endsAtMs)) {
    return null;
  }
  const diff = endsAtMs - nowMs;
  if (diff <= 0) {
    return null;
  }
  return Math.max(1, Math.ceil(diff / 60_000));
}

export function TopBar({
  state,
  nowMs,
  drawerTab,
  onOpenDrawerTab,
  onStateChange,
  onNotice,
}: TopBarProps) {
  const [urlInput, setUrlInput] = useState("");
  const [editingUrl, setEditingUrl] = useState(false);
  const t = getMessages(state.locale);

  const sleepRemainingMin = computeRemainingMinutes(
    state.sleepTimerEndsAtMs,
    nowMs,
  );
  const omniboxPlaceholder = t.omniboxPlaceholderFor(state.searchEngine);

  const displayedUrl = editingUrl
    ? urlInput
    : state.isLocalStage
      ? ""
      : formatCompactDisplayUrl(state.currentUrl);

  const activeAdapter = matchAdapter(state.currentUrl);
  const currentFavorited =
    !state.isLocalStage && isFavoriteUrl(state.favorites, state.currentUrl);

  async function handleSubmitUrl(event: FormEvent) {
    event.preventDefault();
    onNotice(null);
    try {
      const resolved = resolveNavigationInput(urlInput, state.searchEngine);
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

  const topbarStyle = {
    "--site-accent": state.isLocalStage
      ? "var(--accent-cyan)"
      : activeAdapter.accentColor,
  } as CSSProperties;

  return (
    <header className="topbar" data-tauri-drag-region style={topbarStyle}>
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
          title={state.isLocalStage ? omniboxPlaceholder : state.currentUrl}
          placeholder={omniboxPlaceholder}
          onFocus={(e) => {
            setEditingUrl(true);
            setUrlInput(state.isLocalStage ? "" : state.currentUrl);
            e.currentTarget.select();
          }}
          onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => {
            if (e.key === "Escape") {
              e.preventDefault();
              e.stopPropagation();
              setEditingUrl(false);
              e.currentTarget.blur();
            }
          }}
          onBlur={() => setEditingUrl(false)}
          onChange={(e) => setUrlInput(e.target.value)}
        />
      </form>

      {!state.isLocalStage && (
        <>
          <button
            type="button"
            className="icon-btn topbar-media-btn"
            title={`${t.playPauseTitle} (${state.hotkeys.playPause || t.disabledLabel})`}
            onClick={() => void triggerStageAction("playPause")}
          >
            <Play size={13} />
          </button>
          <button
            type="button"
            className="icon-btn topbar-media-btn"
            title={`${t.toggleMuteTitle} (${state.hotkeys.toggleMute || t.disabledLabel})`}
            onClick={() => void triggerStageAction("toggleMute")}
          >
            <Volume2 size={13} />
          </button>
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
        </>
      )}

      <button
        type="button"
        className={`icon-btn ${state.pureMode ? "active" : ""}`}
        title={`${t.pureModeHintTitle} (${state.hotkeys.togglePureMode || t.disabledLabel})`}
        onClick={() =>
          void updateSettings({ pureMode: !state.pureMode }).then(onStateChange)
        }
      >
        <Tv size={14} />
      </button>

      {sleepRemainingMin !== null && (
        <button
          type="button"
          className="sleep-chip"
          title={t.sleepTimerChipTitle(sleepRemainingMin)}
          onClick={() => onOpenDrawerTab("settings")}
        >
          <Moon size={11} />
          <span>{sleepRemainingMin}m</span>
        </button>
      )}

      <button
        type="button"
        className="opacity-chip"
        title={t.opacityChipTitle}
        onWheel={handleOpacityWheel}
        onClick={() => onOpenDrawerTab("settings")}
      >
        {Math.round(state.opacity * 100)}%
      </button>

      <button
        type="button"
        className="ghost-btn"
        title={`${t.lockClickThroughTitle} (${state.hotkeys.toggleClickThrough || t.disabledLabel})`}
        onClick={() => void setClickThrough(true).then(onStateChange)}
      >
        <Ghost size={13} />
        <span className="ghost-label">{t.ghostLabel}</span>
      </button>

      <button
        type="button"
        className={`icon-btn topbar-help-btn ${state.drawerOpen && drawerTab === "guide" ? "active" : ""}`}
        title={t.quickGuideBtnTitle}
        onClick={() => onOpenDrawerTab("guide")}
      >
        <HelpCircle size={14} />
      </button>

      <button
        type="button"
        className={`icon-btn ${state.drawerOpen && drawerTab === "settings" ? "active" : ""}`}
        title={t.settingsAndHotkeys}
        onClick={() => onOpenDrawerTab("settings")}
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
