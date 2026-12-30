import { useEffect, useState } from "react";
import {
  CornerDownRight,
  FastForward,
  Gauge,
  Ghost,
  Maximize2,
  MessageSquare,
  Play,
  Rewind,
  RotateCcw,
  Tv,
  Volume1,
  Volume2,
  VolumeX,
} from "lucide-react";
import { getMessages } from "../../shared/i18n";
import {
  cycleCorner,
  setClickThrough,
  setDrawerOpen,
  setWindowSizePreset,
  triggerStageAction,
  updateSettings,
} from "../../shared/tauri";
import type { AppStateSnapshot, WindowSizePresetId } from "../../shared/types";

interface QuickControlsPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice?: (message: string | null) => void;
}

const SIZE_PRESETS: ReadonlyArray<{
  id: WindowSizePresetId;
  dims: string;
  width: number;
}> = [
  { id: "small", dims: "416×274", width: 416 },
  { id: "medium", dims: "560×355", width: 560 },
  { id: "large", dims: "720×445", width: 720 },
  { id: "xlarge", dims: "960×580", width: 960 },
];

function matchActiveSizePreset(width: number): WindowSizePresetId | null {
  for (const preset of SIZE_PRESETS) {
    if (Math.abs(width - preset.width) <= 12) {
      return preset.id;
    }
  }
  return null;
}

export function QuickControlsPanel({
  state,
  onStateChange,
  onNotice,
}: QuickControlsPanelProps) {
  const t = getMessages(state.locale);
  const [viewportWidth, setViewportWidth] = useState<number>(() =>
    typeof window !== "undefined" ? window.innerWidth : 560,
  );

  useEffect(() => {
    const onResize = () => setViewportWidth(window.innerWidth);
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  const activeSizePreset = matchActiveSizePreset(viewportWidth);

  const sizeLabel = (id: WindowSizePresetId): string => {
    switch (id) {
      case "small":
        return t.sizePresetSmall;
      case "medium":
        return t.sizePresetMedium;
      case "large":
        return t.sizePresetLarge;
      case "xlarge":
        return t.sizePresetXLarge;
    }
  };

  function handleApplySize(preset: WindowSizePresetId) {
    onNotice?.(null);
    void setWindowSizePreset(preset).catch((err) => {
      onNotice?.(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t.resizeWindowFailed,
      );
    });
  }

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
          <VolumeX size={13} />
          <span>{t.quickBtnMute}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnVolDown} (${state.hotkeys.volumeDown || t.disabledLabel})`}
          onClick={() => void triggerStageAction("volumeDown")}
        >
          <Volume1 size={13} />
          <span>{t.quickBtnVolDown}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnVolUp} (${state.hotkeys.volumeUp || t.disabledLabel})`}
          onClick={() => void triggerStageAction("volumeUp")}
        >
          <Volume2 size={13} />
          <span>{t.quickBtnVolUp}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={`${t.quickBtnSpeed} (${state.hotkeys.cycleSpeed || t.disabledLabel})`}
          onClick={() => void triggerStageAction("cycleSpeed")}
        >
          <Gauge size={13} />
          <span>{t.quickBtnSpeed}</span>
        </button>

        <button
          type="button"
          className="quick-action-btn"
          title={t.quickBtnResetSpeed}
          onClick={() => void triggerStageAction("resetSpeed")}
        >
          <RotateCcw size={13} />
          <span>{t.quickBtnResetSpeed}</span>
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

      <div className="size-preset-row">
        <span className="size-preset-label">
          <Maximize2 size={11} />
          {t.sizePresetLabel}
        </span>
        <div className="size-preset-pills">
          {SIZE_PRESETS.map((preset) => (
            <button
              type="button"
              key={preset.id}
              className={`adapter-pill size-preset-pill ${activeSizePreset === preset.id ? "active" : ""}`}
              title={`${sizeLabel(preset.id)} (${preset.dims})`}
              onClick={() => handleApplySize(preset.id)}
            >
              <span>{sizeLabel(preset.id)}</span>
              <span className="size-dims">{preset.dims}</span>
            </button>
          ))}
        </div>
      </div>

      {state.pureMode && (
        <p className="quick-connect-tip">{t.quickBrowseLoginTip}</p>
      )}
    </section>
  );
}
