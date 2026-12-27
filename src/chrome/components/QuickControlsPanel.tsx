import {
  CornerDownRight,
  FastForward,
  Ghost,
  MessageSquare,
  Play,
  Rewind,
  Tv,
  Volume2,
} from "lucide-react";
import { getMessages } from "../../shared/i18n";
import {
  cycleCorner,
  setClickThrough,
  setDrawerOpen,
  triggerStageAction,
  updateSettings,
} from "../../shared/tauri";
import type { AppStateSnapshot } from "../../shared/types";

interface QuickControlsPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
}

export function QuickControlsPanel({
  state,
  onStateChange,
}: QuickControlsPanelProps) {
  const t = getMessages(state.locale);

  return (
    <section className="panel quick-controls-panel">
      <div className="panel-heading">{t.quickControlsHeading}</div>
      <div className="quick-controls-grid">
        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnPlayPause} (${state.hotkeys.playPause || t.disabledLabel})`}
          onClick={() => void triggerStageAction("playPause")}
        >
          <Play size={13} />
          <span>{t.quickBtnPlayPause}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnSeekBack} (${state.hotkeys.seekBackward || t.disabledLabel})`}
          onClick={() => void triggerStageAction("seekBack")}
        >
          <Rewind size={13} />
          <span>{t.quickBtnSeekBack}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnSeekForward} (${state.hotkeys.seekForward || t.disabledLabel})`}
          onClick={() => void triggerStageAction("seekForward")}
        >
          <FastForward size={13} />
          <span>{t.quickBtnSeekForward}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnMute} (${state.hotkeys.toggleMute || t.disabledLabel})`}
          onClick={() => void triggerStageAction("toggleMute")}
        >
          <Volume2 size={13} />
          <span>{t.quickBtnMute}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnDanmaku} (${state.hotkeys.toggleDanmaku || t.disabledLabel})`}
          onClick={() => void triggerStageAction("toggleDanmaku")}
        >
          <MessageSquare size={13} />
          <span>{t.quickBtnDanmaku}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnCorner} (${state.hotkeys.cycleCorner || t.disabledLabel})`}
          onClick={() => void cycleCorner()}
        >
          <CornerDownRight size={13} />
          <span>{t.quickBtnCorner}</span>
        </button>

        <button
          type="button"
          className={`quick-action-btn ${!state.pureMode ? "active" : ""}`}
          title={`${t.pureModeHintTitle} (${state.hotkeys.togglePureMode || t.disabledLabel})`}
          onClick={() =>
            void updateSettings({ pureMode: !state.pureMode })
              .then(onStateChange)
              .then(() => setDrawerOpen(false).then(onStateChange))
          }
        >
          <Tv size={13} />
          <span>
            {state.pureMode ? t.quickBtnBrowseMode : t.quickBtnPureMode}
          </span>
        </button>

        <button
          type="button"
          className="quick-action-btn accent"
          title={`${t.lockClickThroughTitle} (${state.hotkeys.toggleClickThrough || t.disabledLabel})`}
          onClick={() => void setClickThrough(true).then(onStateChange)}
        >
          <Ghost size={13} />
          <span>{t.quickBtnLock}</span>
        </button>
      </div>

      {state.pureMode && (
        <p className="quick-connect-tip">{t.quickBrowseLoginTip}</p>
      )}
    </section>
  );
}
