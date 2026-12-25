import { useEffect, useState } from "react";
import { Clock, Pin, Star, Trash2, X } from "lucide-react";
import { matchAdapter } from "../adapters/registry";
import { formatRelativeTime, isFavoriteUrl } from "./libraryUtils";
import {
  clearHistory,
  navigateStage,
  pinFavorite,
  removeFavorite,
  removeHistoryItem,
  toggleFavorite,
} from "./tauri";
import type { AppStateSnapshot } from "./types";
import "./library.css";

interface LibraryPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice?: (message: string | null) => void;
}

type LibraryTab = "history" | "favorites";

export function LibraryPanel({
  state,
  onStateChange,
  onNotice,
}: LibraryPanelProps) {
  const [activeTab, setActiveTab] = useState<LibraryTab>(() =>
    state.history.length === 0 && state.favorites.length > 0
      ? "favorites"
      : "history",
  );
  const [confirmClear, setConfirmClear] = useState(false);

  useEffect(() => {
    if (!confirmClear) {
      return;
    }
    const timer = window.setTimeout(() => setConfirmClear(false), 3000);
    return () => window.clearTimeout(timer);
  }, [confirmClear]);

  const items = activeTab === "history" ? state.history : state.favorites;

  function reportError(err: unknown, fallback: string) {
    if (!onNotice) {
      return;
    }
    onNotice(typeof err === "string" ? err : err instanceof Error ? err.message : fallback);
  }

  async function handleClearHistory() {
    if (!confirmClear) {
      setConfirmClear(true);
      return;
    }
    setConfirmClear(false);
    try {
      const next = await clearHistory();
      onStateChange(next);
    } catch (err) {
      reportError(err, "清空观看历史失败，请稍后重试。");
    }
  }

  return (
    <section className="library-panel">
      <div className="library-header">
        <div className="library-tabs">
          <button
            type="button"
            className={`library-tab ${activeTab === "history" ? "active" : ""}`}
            onClick={() => {
              setActiveTab("history");
              setConfirmClear(false);
            }}
          >
            <Clock size={11} />
            最近观看 ({state.history.length})
          </button>
          <button
            type="button"
            className={`library-tab ${activeTab === "favorites" ? "active" : ""}`}
            onClick={() => {
              setActiveTab("favorites");
              setConfirmClear(false);
            }}
          >
            <Star size={11} />
            快捷收藏 ({state.favorites.length})
          </button>
        </div>

        {activeTab === "history" && state.history.length > 0 && (
          <button
            type="button"
            className={`library-clear-btn ${confirmClear ? "confirm" : ""}`}
            onClick={() => void handleClearHistory()}
          >
            <Trash2 size={11} />
            {confirmClear ? "再次点击确认清空" : "清空历史"}
          </button>
        )}
      </div>

      {items.length === 0 ? (
        <div className="library-empty">
          {activeTab === "history"
            ? "暂无观看记录，打开 B站 / YouTube / Twitch 视频后会自动记录。"
            : "暂无收藏，观看视频时点击顶栏星标或历史记录旁的星标即可收藏。"}
        </div>
      ) : (
        <div className="library-list">
          {items.map((item, idx) => {
            const adapter = matchAdapter(item.url);
            const favorited = isFavoriteUrl(state.favorites, item.url);
            const isPinnedTop = activeTab === "favorites" && idx === 0;
            const timeLabel = formatRelativeTime(item.updatedAt);

            return (
              <div className="library-row" key={`${activeTab}:${item.url}`}>
                <button
                  type="button"
                  className="library-open-btn"
                  title={`${item.title}\n${item.url}`}
                  onClick={() =>
                    void navigateStage(item.url)
                      .then(onStateChange)
                      .catch((err) => reportError(err, "打开视频页面失败。"))
                  }
                >
                  <span
                    className="library-dot"
                    style={{ backgroundColor: adapter.accentColor }}
                  />
                  <span className="library-title">{item.title}</span>
                  {timeLabel && <span className="library-time">{timeLabel}</span>}
                </button>

                <div className="library-row-actions">
                  {activeTab === "favorites" ? (
                    <button
                      type="button"
                      className={`library-icon-btn ${isPinnedTop ? "pinned" : ""}`}
                      title={isPinnedTop ? "已置顶" : "置顶到最前"}
                      disabled={isPinnedTop}
                      onClick={() =>
                        void pinFavorite(item.url)
                          .then(onStateChange)
                          .catch((err) => reportError(err, "置顶收藏失败。"))
                      }
                    >
                      <Pin size={11} />
                    </button>
                  ) : (
                    <button
                      type="button"
                      className={`library-icon-btn ${favorited ? "fav-active" : ""}`}
                      title={favorited ? "取消收藏" : "加入快捷收藏"}
                      onClick={() =>
                        void toggleFavorite(item.url, item.title)
                          .then(onStateChange)
                          .catch((err) => reportError(err, "更新收藏失败。"))
                      }
                    >
                      <Star
                        size={11}
                        fill={favorited ? "currentColor" : "none"}
                      />
                    </button>
                  )}

                  <button
                    type="button"
                    className="library-icon-btn danger"
                    title={activeTab === "favorites" ? "移除收藏" : "删除该条记录"}
                    onClick={() =>
                      void (activeTab === "favorites"
                        ? removeFavorite(item.url)
                        : removeHistoryItem(item.url)
                      )
                        .then(onStateChange)
                        .catch((err) => reportError(err, "移除记录失败。"))
                    }
                  >
                    <X size={11} />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
}
