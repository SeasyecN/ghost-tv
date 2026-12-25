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
      onNotice(err instanceof Error ? err.message : "无法打开该地址。");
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
        title="拖动移动窗口"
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
          title="返回上一页"
          onClick={() => void triggerStageAction("back")}
        >
          <ArrowLeft size={14} />
        </button>
        <button
          type="button"
          className="icon-btn"
          title="刷新当前页"
          onClick={() => void triggerStageAction("reload")}
        >
          <RotateCw size={13} />
        </button>
        <button
          type="button"
          className={`icon-btn ${state.isLocalStage && !state.drawerOpen ? "active" : ""}`}
          title="首页 / 本地视频"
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
          title={`当前适配器：${activeAdapter.name}`}
        />
        <input
          className="omnibox-input"
          value={displayedUrl}
          placeholder="粘贴链接 / BV号 / 搜 B站..."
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
          title={currentFavorited ? "取消收藏当前页面" : "收藏当前页面"}
          onClick={() =>
            void toggleFavorite(state.currentUrl)
              .then(onStateChange)
              .catch((err) =>
                onNotice(
                  typeof err === "string"
                    ? err
                    : err instanceof Error
                      ? err.message
                      : "更新收藏失败。",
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
        title={`纯净小电视模式 (${state.hotkeys.togglePureMode})`}
        onClick={() =>
          void updateSettings({ pureMode: !state.pureMode }).then(onStateChange)
        }
      >
        <Tv size={14} />
      </button>

      <button
        type="button"
        className="opacity-chip"
        title="滚轮调节透明度，点击打开设置"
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
        title={`锁定鼠标穿透并隐藏顶栏 (${state.hotkeys.toggleClickThrough} 解锁)`}
        onClick={() => void setClickThrough(true).then(onStateChange)}
      >
        <Ghost size={13} />
        <span className="ghost-label">穿透</span>
      </button>

      <button
        type="button"
        className={`icon-btn ${state.drawerOpen ? "active" : ""}`}
        title="设置与快捷键"
        onClick={() =>
          void setDrawerOpen(!state.drawerOpen).then(onStateChange)
        }
      >
        <SlidersHorizontal size={14} />
      </button>

      <button
        type="button"
        className="icon-btn"
        title={`隐身到托盘 (${state.hotkeys.bossKey})`}
        onClick={() => void hideWindow()}
      >
        <EyeOff size={14} />
      </button>

      <button
        type="button"
        className="icon-btn danger"
        title={state.minimizeToTray ? "隐藏到系统托盘" : "退出 GhostTV"}
        onClick={() => void (state.minimizeToTray ? hideWindow() : quitApp())}
      >
        <X size={14} />
      </button>
    </header>
  );
}
