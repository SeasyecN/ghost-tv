import {
  useEffect,
  useRef,
  useState,
  type ChangeEvent,
  type DragEvent,
  type FormEvent,
  type PointerEvent,
} from "react";
import {
  ArrowLeft,
  BookOpen,
  ClipboardPaste,
  Film,
  Ghost,
  Play,
  Puzzle,
  Upload,
} from "lucide-react";
import {
  formatPlaybackRate,
  nextPlaybackRate,
} from "../adapters/playbackControls";
import { SITE_ADAPTERS, resolveNavigationInput } from "../adapters/registry";
import { getMessages } from "../shared/i18n";
import { LibraryPanel } from "../shared/LibraryPanel";
import {
  fetchAppState,
  formatClipboardError,
  formatExtensionInstallError,
  installBrowserExtension,
  navigateStage,
  playFromClipboard,
  subscribeAppState,
} from "../shared/tauri";
import {
  DEFAULT_APP_STATE,
  type AppStateSnapshot,
  type BrowserExtensionTarget,
} from "../shared/types";
import {
  buildLocalResumeKey,
  formatResumeTime,
  loadLocalResumeTime,
  saveLocalResumeTime,
} from "./localResume";
import "./player.css";

interface LocalMedia {
  url: string;
  name: string;
  resumeKey: string;
}

const PRIMARY_SITE_IDS = new Set(["bilibili", "youtube", "twitch"]);

export function PlayerApp() {
  const [state, setState] = useState<AppStateSnapshot>(DEFAULT_APP_STATE);
  const [input, setInput] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [extensionStatus, setExtensionStatus] = useState<string | null>(null);
  const [installingBrowser, setInstallingBrowser] =
    useState<BrowserExtensionTarget | null>(null);
  const [dragging, setDragging] = useState(false);
  const [localMedia, setLocalMedia] = useState<LocalMedia | null>(null);
  const [playbackRate, setPlaybackRate] = useState(1);
  const [resumeHint, setResumeHint] = useState<string | null>(null);
  const [showGuide, setShowGuide] = useState(false);

  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const lastSavedAtRef = useRef<number>(0);
  const appliedResumeKeyRef = useRef<string | null>(null);
  const t = getMessages(state.locale);
  const siteDescriptions: Record<string, string> = {
    bilibili: t.siteDescBilibili,
    youtube: t.siteDescYoutube,
    twitch: t.siteDescTwitch,
  };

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
    return () => {
      if (localMedia) {
        URL.revokeObjectURL(localMedia.url);
      }
    };
  }, [localMedia]);

  function openLocalFile(file: File) {
    setError(null);
    if (localMedia) {
      URL.revokeObjectURL(localMedia.url);
    }
    const blobUrl = URL.createObjectURL(file);
    const resumeKey = buildLocalResumeKey(file);
    appliedResumeKeyRef.current = null;
    lastSavedAtRef.current = 0;
    setResumeHint(null);
    setLocalMedia({ url: blobUrl, name: file.name, resumeKey });
    setPlaybackRate(1);
  }

  function handleLocalLoadedMetadata() {
    const video = videoRef.current;
    if (!video || !localMedia || appliedResumeKeyRef.current === localMedia.resumeKey) {
      return;
    }
    appliedResumeKeyRef.current = localMedia.resumeKey;
    const savedTime = loadLocalResumeTime(localMedia.resumeKey);
    if (savedTime === null) {
      return;
    }
    if (Number.isFinite(video.duration) && savedTime < video.duration - 3) {
      video.currentTime = savedTime;
      setResumeHint(`${t.resumePrefix} ${formatResumeTime(savedTime)}`);
      window.setTimeout(() => setResumeHint(null), 2600);
    }
  }

  function persistLocalProgress(force: boolean) {
    const video = videoRef.current;
    if (!video || !localMedia) {
      return;
    }
    const now = Date.now();
    if (!force && now - lastSavedAtRef.current < 2000) {
      return;
    }
    lastSavedAtRef.current = now;
    saveLocalResumeTime(localMedia.resumeKey, video.currentTime, video.duration);
  }

  function handleFileChange(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    if (file) {
      openLocalFile(file);
    }
    event.target.value = "";
  }

  function handleDrop(event: DragEvent) {
    event.preventDefault();
    setDragging(false);
    const file = event.dataTransfer.files?.[0];
    if (file) {
      openLocalFile(file);
    }
  }

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setError(null);
    try {
      const resolved = resolveNavigationInput(input);
      if (resolved.isLocalStage) {
        return;
      }
      await navigateStage(resolved.url);
    } catch (err) {
      setError(err instanceof Error ? err.message : t.invalidUrlFallback);
    }
  }

  async function handlePlayClipboard() {
    setError(null);
    try {
      const next = await playFromClipboard();
      setState(next);
    } catch (err) {
      setError(formatClipboardError(err, state.locale));
    }
  }

  async function handleInstallExtension(browser: BrowserExtensionTarget) {
    setError(null);
    setExtensionStatus(null);
    setInstallingBrowser(browser);
    try {
      const result = await installBrowserExtension(browser);
      setExtensionStatus(result.message);
    } catch (err) {
      setError(formatExtensionInstallError(err, state.locale));
    } finally {
      setInstallingBrowser(null);
    }
  }

  function handleCardPointerMove(event: PointerEvent<HTMLButtonElement>) {
    const el = event.currentTarget;
    const rect = el.getBoundingClientRect();
    el.style.setProperty("--mx", `${Math.round(event.clientX - rect.left)}px`);
    el.style.setProperty("--my", `${Math.round(event.clientY - rect.top)}px`);
  }

  function cycleSpeed() {
    const next = nextPlaybackRate(playbackRate);
    setPlaybackRate(next);
    if (videoRef.current) {
      videoRef.current.playbackRate = next;
    }
  }

  if (localMedia) {
    return (
      <div
        className="local-player-shell"
        onDragOver={(e) => e.preventDefault()}
        onDrop={handleDrop}
      >
        <video
          ref={videoRef}
          className="local-video"
          data-ghosttv-local="true"
          src={localMedia.url}
          controls
          autoPlay
          onLoadedMetadata={handleLocalLoadedMetadata}
          onRateChange={(e) => setPlaybackRate(e.currentTarget.playbackRate)}
          onTimeUpdate={() => persistLocalProgress(false)}
          onPause={() => persistLocalProgress(true)}
          onEnded={() => persistLocalProgress(true)}
        />
        <div className="local-overlay">
          <div className="local-top">
            <button
              type="button"
              className="local-btn"
              onClick={() => {
                persistLocalProgress(true);
                setLocalMedia(null);
              }}
            >
              <ArrowLeft size={13} />
              {t.back}
            </button>
            <span className="local-filename" title={localMedia.name}>
              {resumeHint ? `${localMedia.name} · ${resumeHint}` : localMedia.name}
            </span>
            <button type="button" className="local-btn" onClick={cycleSpeed}>
              {formatPlaybackRate(playbackRate)}
            </button>
          </div>
        </div>
      </div>
    );
  }

  const canResume =
    state.lastUrl &&
    state.lastUrl !== "ghosttv://home" &&
    /^https?:\/\//i.test(state.lastUrl);
  const primaryAdapters = SITE_ADAPTERS.filter((adapter) =>
    PRIMARY_SITE_IDS.has(adapter.id),
  );
  const extraAdapters = SITE_ADAPTERS.filter(
    (adapter) => !PRIMARY_SITE_IDS.has(adapter.id) && Boolean(adapter.homeUrl),
  );
  const selfHostedAdapters = SITE_ADAPTERS.filter(
    (adapter) => !PRIMARY_SITE_IDS.has(adapter.id) && !adapter.homeUrl,
  );

  return (
    <div
      className={`stage-root ${dragging ? "dragging" : ""}`}
      onDragOver={(e) => {
        e.preventDefault();
        setDragging(true);
      }}
      onDragLeave={() => setDragging(false)}
      onDrop={handleDrop}
    >
      <div className="ambient-bg" aria-hidden="true">
        <span className="ambient-orb orb-cyan" />
        <span className="ambient-orb orb-violet" />
      </div>
      <input
        ref={fileInputRef}
        type="file"
        accept="video/*,.mkv,.mp4,.webm,.mov"
        hidden
        onChange={handleFileChange}
      />

      <div className="hero">
        <div className="hero-left">
          <div className="hero-logo">
            <Ghost size={19} />
          </div>
          <div>
            <h1 className="hero-title">{t.playerTitle}</h1>
            <p className="hero-sub">{t.playerSub}</p>
          </div>
        </div>
        <div className="hero-actions">
          <button
            type="button"
            className={`guide-home-btn ${showGuide ? "active" : ""}`}
            onClick={() => setShowGuide((prev) => !prev)}
          >
            <BookOpen size={12} />
            {showGuide ? t.guideCloseHomeBtn : t.guideToggleHomeBtn}
          </button>
          <button
            type="button"
            className="clipboard-btn"
            title={`${t.playClipboardTitlePrefix} (${state.hotkeys.playClipboard})`}
            onClick={() => void handlePlayClipboard()}
          >
            <ClipboardPaste size={12} />
            {t.playClipboardBtn}
          </button>
          {canResume && (
            <button
              type="button"
              className="resume-btn"
              onClick={() => void navigateStage(state.lastUrl)}
            >
              <Play size={12} />
              {t.resumeLastBtn}
            </button>
          )}
        </div>
      </div>

      {showGuide && (
        <section className="home-guide-box" aria-label={t.guideHeading}>
          <div className="home-guide-grid">
            <div className="home-guide-item">
              <div className="home-guide-title">{t.guideStep1Title}</div>
              <p className="home-guide-desc">{t.guideStep1Desc}</p>
            </div>
            <div className="home-guide-item">
              <div className="home-guide-title">{t.guideStep2Title}</div>
              <p className="home-guide-desc">{t.guideStep2Desc}</p>
            </div>
            <div className="home-guide-item">
              <div className="home-guide-title">{t.guideStep3Title}</div>
              <p className="home-guide-desc">{t.guideStep3Desc}</p>
            </div>
            <div className="home-guide-item">
              <div className="home-guide-title">{t.guideStep4Title}</div>
              <p className="home-guide-desc">
                {t.guideStep4DescPrefix}
                <kbd>{state.hotkeys.toggleClickThrough || t.disabledLabel}</kbd>
                {t.guideStep4DescSuffix}
              </p>
            </div>
          </div>
        </section>
      )}

      <form className="stage-url-form" onSubmit={(e) => void handleSubmit(e)}>
        <input
          className="stage-url-input"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder={t.playerPlaceholder}
        />
        <button type="submit" className="stage-url-submit">
          {t.playBtn}
        </button>
      </form>
      {error && <div className="stage-error">{error}</div>}
      {state.handoffPortConflict && (
        <div className="stage-error">{t.portConflictWarning}</div>
      )}

      <div className="quick-grid">
        {primaryAdapters.map((adapter) => (
          <button
            type="button"
            key={adapter.id}
            className="site-card"
            onPointerMove={handleCardPointerMove}
            onClick={() => void navigateStage(adapter.homeUrl)}
          >
            <div
              className="site-badge"
              style={{ backgroundColor: adapter.accentColor }}
            >
              {adapter.shortLabel}
            </div>
            <div className="site-card-info">
              <div className="site-card-name">{adapter.name}</div>
              <div className="site-card-desc">
                {siteDescriptions[adapter.id] ?? t.siteDescDefault}
              </div>
            </div>
          </button>
        ))}

        <button
          type="button"
          className="site-card"
          onPointerMove={handleCardPointerMove}
          onClick={() => fileInputRef.current?.click()}
        >
          <div className="site-badge" style={{ backgroundColor: "#0ea5e9" }}>
            <Film size={16} />
          </div>
          <div className="site-card-info">
            <div className="site-card-name">{t.localVideoTitle}</div>
            <div className="site-card-desc">{t.localVideoDesc}</div>
          </div>
        </button>
      </div>

      {(extraAdapters.length > 0 || selfHostedAdapters.length > 0) && (
        <div className="extra-sites-strip">
          <span className="extra-sites-label">{t.extraSitesLabel}</span>
          {extraAdapters.map((adapter) => (
            <button
              type="button"
              key={adapter.id}
              className="extra-site-pill"
              onClick={() => void navigateStage(adapter.homeUrl)}
            >
              <span
                className="extra-site-dot"
                style={{ backgroundColor: adapter.accentColor }}
              />
              {adapter.name}
            </button>
          ))}
          {selfHostedAdapters.map((adapter) => (
            <span
              key={adapter.id}
              className="extra-site-pill muted"
              title={`${t.selfHostedTitlePrefix}${adapter.name}${t.selfHostedTitleSuffix}`}
            >
              <span
                className="extra-site-dot"
                style={{ backgroundColor: adapter.accentColor }}
              />
              {adapter.name}
              {t.selfHostedSuffix}
            </span>
          ))}
        </div>
      )}

      <LibraryPanel
        state={state}
        onStateChange={setState}
        onNotice={setError}
      />

      <div className="companion-bar">
        <div className="companion-copy">
          <span className="companion-title">
            <Puzzle size={13} />
            {t.companionBarTitle}
          </span>
          <span className="companion-sub">
            {extensionStatus ?? t.companionBarSub}
          </span>
        </div>
        <div className="companion-actions">
          <button
            type="button"
            className="companion-btn primary"
            disabled={installingBrowser !== null}
            onClick={() => void handleInstallExtension("edge")}
          >
            {installingBrowser === "edge" ? t.preparing : t.installEdgeBtn}
          </button>
          <button
            type="button"
            className="companion-btn"
            disabled={installingBrowser !== null}
            onClick={() => void handleInstallExtension("chrome")}
          >
            {installingBrowser === "chrome" ? t.preparing : t.chromeBtn}
          </button>
        </div>
      </div>

      <div className="hotkey-strip">
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.toggleClickThrough || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.toggleClickThrough}
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.bossKey || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.bossKey}
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.cycleCorner || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.cycleCorner}
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.playClipboard || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.playClipboard}
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.playPause || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.playPause}
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.togglePureMode || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.togglePureMode}
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.toggleDanmaku || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.toggleDanmaku}
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.toggleMute || t.disabledLabel}</kbd>{" "}
          {t.hotkeyStripLabels.toggleMute}
        </span>
        <span className="hotkey-pill">
          <Upload size={11} /> {t.hotkeyStripDrag}
        </span>
      </div>
    </div>
  );
}
