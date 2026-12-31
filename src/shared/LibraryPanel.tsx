import { useEffect, useState, type FormEvent, type KeyboardEvent } from "react";
import { Check, Clock, Pencil, Pin, Search, Star, Trash2, X } from "lucide-react";
import { matchAdapter } from "../adapters/registry";
import { getMessages } from "./i18n";
import {
  filterLibraryItems,
  formatRelativeTime,
  isFavoriteUrl,
} from "./libraryUtils";
import {
  clearHistory,
  navigateStage,
  pinFavorite,
  removeFavorite,
  removeHistoryItem,
  renameFavorite,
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
  const [searchQuery, setSearchQuery] = useState("");
  const [editingUrl, setEditingUrl] = useState<string | null>(null);
  const [draftTitle, setDraftTitle] = useState("");
  const t = getMessages(state.locale);

  useEffect(() => {
    if (!confirmClear) {
      return;
    }
    const timer = window.setTimeout(() => setConfirmClear(false), 3000);
    return () => window.clearTimeout(timer);
  }, [confirmClear]);

  const tabItems = activeTab === "history" ? state.history : state.favorites;
  const showSearch = tabItems.length >= 4 || searchQuery.trim().length > 0;
  const items = showSearch
    ? filterLibraryItems(tabItems, searchQuery, (url) => {
        const adapter = matchAdapter(url);
        return `${adapter.name} ${adapter.shortLabel}`;
      })
    : tabItems;
  const activeEditingUrl = activeTab === "favorites" ? editingUrl : null;

  function reportError(err: unknown, fallback: string) {
    if (!onNotice) {
      return;
    }
    onNotice(
      typeof err === "string"
        ? err
        : err instanceof Error
          ? err.message
          : fallback,
    );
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
      reportError(err, t.clearHistoryFailed);
    }
  }

  async function handleRenameSubmit(event: FormEvent, url: string) {
    event.preventDefault();
    const trimmed = draftTitle.trim();
    if (!trimmed) {
      onNotice?.(t.renameEmptyError);
      return;
    }
    onNotice?.(null);
    try {
      const next = await renameFavorite(url, trimmed);
      onStateChange(next);
      setEditingUrl(null);
      setDraftTitle("");
    } catch (err) {
      reportError(err, t.renameFailed);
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
              setEditingUrl(null);
            }}
          >
            <Clock size={11} />
            {t.historyTab} ({state.history.length})
          </button>
          <button
            type="button"
            className={`library-tab ${activeTab === "favorites" ? "active" : ""}`}
            onClick={() => {
              setActiveTab("favorites");
              setConfirmClear(false);
              setEditingUrl(null);
            }}
          >
            <Star size={11} />
            {t.favoritesTab} ({state.favorites.length})
          </button>
        </div>

        {activeTab === "history" && state.history.length > 0 && (
          <button
            type="button"
            className={`library-clear-btn ${confirmClear ? "confirm" : ""}`}
            onClick={() => void handleClearHistory()}
          >
            <Trash2 size={11} />
            {confirmClear ? t.confirmClearBtn : t.clearHistoryBtn}
          </button>
        )}
      </div>

      {showSearch && (
        <div className="library-search-box">
          <Search size={11} className="library-search-icon" />
          <input
            type="text"
            className="library-search-input"
            value={searchQuery}
            placeholder={t.librarySearchPlaceholder}
            aria-label={t.librarySearchPlaceholder}
            onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => {
              if (e.key === "Escape" && searchQuery) {
                e.preventDefault();
                e.stopPropagation();
                setSearchQuery("");
              }
            }}
            onChange={(e) => setSearchQuery(e.target.value)}
          />
          {searchQuery && (
            <button
              type="button"
              className="library-icon-btn library-search-clear"
              title={t.librarySearchClearTitle}
              aria-label={t.librarySearchClearTitle}
              onClick={() => setSearchQuery("")}
            >
              <X size={11} />
            </button>
          )}
        </div>
      )}

      {tabItems.length === 0 ? (
        <div className="library-empty">
          {activeTab === "history" ? t.emptyHistory : t.emptyFavorites}
        </div>
      ) : items.length === 0 ? (
        <div className="library-empty">{t.libraryNoMatches}</div>
      ) : (
        <div className="library-list">
          {items.map((item) => {
            const adapter = matchAdapter(item.url);
            const favorited = isFavoriteUrl(state.favorites, item.url);
            const isPinnedTop =
              activeTab === "favorites" &&
              state.favorites[0]?.url === item.url;
            const isEditing = activeEditingUrl === item.url;
            const timeLabel = formatRelativeTime(
              item.updatedAt,
              undefined,
              state.locale,
            );

            return (
              <div className="library-row" key={`${activeTab}:${item.url}`}>
                {isEditing ? (
                  <form
                    className="library-rename-form"
                    onSubmit={(e) => void handleRenameSubmit(e, item.url)}
                  >
                    <span
                      className="library-dot"
                      style={{ backgroundColor: adapter.accentColor }}
                    />
                    <input
                      type="text"
                      className="library-rename-input"
                      value={draftTitle}
                      maxLength={160}
                      autoFocus
                      placeholder={t.renameFavoriteTitle}
                      aria-label={t.renameFavoriteTitle}
                      onFocus={(e) => e.currentTarget.select()}
                      onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => {
                        if (e.key === "Escape") {
                          e.preventDefault();
                          e.stopPropagation();
                          setEditingUrl(null);
                          setDraftTitle("");
                        }
                      }}
                      onChange={(e) => setDraftTitle(e.target.value)}
                    />
                    <button
                      type="submit"
                      className="library-icon-btn rename-confirm"
                      title={t.renameSaveTitle}
                      aria-label={t.renameSaveTitle}
                    >
                      <Check size={12} />
                    </button>
                    <button
                      type="button"
                      className="library-icon-btn"
                      title={t.renameCancelTitle}
                      aria-label={t.renameCancelTitle}
                      onClick={() => {
                        setEditingUrl(null);
                        setDraftTitle("");
                      }}
                    >
                      <X size={11} />
                    </button>
                  </form>
                ) : (
                  <>
                    <button
                      type="button"
                      className="library-open-btn"
                      title={`${item.title}\n${item.url}`}
                      onClick={() =>
                        void navigateStage(item.url)
                          .then(onStateChange)
                          .catch((err) => reportError(err, t.openPageFailed))
                      }
                    >
                      <span
                        className="library-dot"
                        style={{ backgroundColor: adapter.accentColor }}
                      />
                      <span className="library-title">{item.title}</span>
                      {timeLabel && (
                        <span className="library-time">{timeLabel}</span>
                      )}
                    </button>

                    <div className="library-row-actions">
                      {activeTab === "favorites" ? (
                        <>
                          <button
                            type="button"
                            className="library-icon-btn"
                            title={t.renameFavoriteTitle}
                            aria-label={t.renameFavoriteTitle}
                            onClick={() => {
                              onNotice?.(null);
                              setEditingUrl(item.url);
                              setDraftTitle(item.title);
                            }}
                          >
                            <Pencil size={10} />
                          </button>
                          <button
                            type="button"
                            className={`library-icon-btn ${isPinnedTop ? "pinned" : ""}`}
                            title={isPinnedTop ? t.pinnedTitle : t.pinTitle}
                            disabled={isPinnedTop}
                            onClick={() =>
                              void pinFavorite(item.url)
                                .then(onStateChange)
                                .catch((err) => reportError(err, t.pinFailed))
                            }
                          >
                            <Pin size={11} />
                          </button>
                        </>
                      ) : (
                        <button
                          type="button"
                          className={`library-icon-btn ${favorited ? "fav-active" : ""}`}
                          title={
                            favorited ? t.unfavoriteTitle : t.addFavoriteTitle
                          }
                          onClick={() =>
                            void toggleFavorite(item.url, item.title)
                              .then(onStateChange)
                              .catch((err) =>
                                reportError(err, t.favoriteUpdateFailed),
                              )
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
                        title={
                          activeTab === "favorites"
                            ? t.removeFavoriteTitle
                            : t.removeHistoryTitle
                        }
                        onClick={() =>
                          void (activeTab === "favorites"
                            ? removeFavorite(item.url)
                            : removeHistoryItem(item.url)
                          )
                            .then(onStateChange)
                            .catch((err) =>
                              reportError(err, t.removeItemFailed),
                            )
                        }
                      >
                        <X size={11} />
                      </button>
                    </div>
                  </>
                )}
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
}
