import {
  useEffect,
  useRef,
  useState,
  type ChangeEvent,
  type DragEvent,
  type FormEvent,
} from "react";
import {
  ArrowLeft,
  BookOpen,
  Captions,
  ClipboardPaste,
  Film,
  Ghost,
  ListVideo,
  Play,
  Plus,
  Puzzle,
  SkipBack,
  SkipForward,
  Trash2,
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
import { applyDocumentTheme, updateSpotlightVars } from "../shared/theme";
import {
  DEFAULT_APP_STATE,
  type AppStateSnapshot,
  type BrowserExtensionTarget,
} from "../shared/types";
import {
  isSubtitleFilename,
  isVideoFile,
  matchSubtitleIndex,
  sortFilesNaturally,
  srtToVtt,
} from "./localPlaylist";
import {
  buildLocalResumeKey,
  formatResumeTime,
  loadLocalResumeTime,
  saveLocalResumeTime,
} from "./localResume";
import "./player.css";

interface LocalTrack {
  id: string;
  url: string;
  name: string;
  resumeKey: string;
  subtitleUrl: string | null;
  subtitleName: string | null;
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
  const [playlist, setPlaylist] = useState<LocalTrack[]>([]);
  const [activeTrackIndex, setActiveTrackIndex] = useState(0);
  const [showPlaylist, setShowPlaylist] = useState(false);
  const [subtitlesEnabled, setSubtitlesEnabled] = useState(true);
  const [playbackRate, setPlaybackRate] = useState(1);
  const [localHint, setLocalHint] = useState<string | null>(null);
  const [showGuide, setShowGuide] = useState(false);

  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const subtitleInputRef = useRef<HTMLInputElement | null>(null);
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const createdBlobUrlsRef = useRef<Set<string>>(new Set());
  const hintTimerRef = useRef<number | null>(null);
  const dragDepthRef = useRef<number>(0);
  const lastSavedAtRef = useRef<number>(0);
  const appliedResumeKeyRef = useRef<string | null>(null);
  const trackSeqRef = useRef<number>(0);
  const t = getMessages(state.locale);
  const siteDescriptions: Record<string, string> = {
    bilibili: t.siteDescBilibili,
    youtube: t.siteDescYoutube,
    twitch: t.siteDescTwitch,
  };

  const activeTrack =
    playlist.length > 0
      ? (playlist[Math.min(activeTrackIndex, playlist.length - 1)] ?? null)
      : null;

  function showLocalOverlayHint(message: string) {
    setLocalHint(message);
    if (hintTimerRef.current !== null) {
      window.clearTimeout(hintTimerRef.current);
    }
    hintTimerRef.current = window.setTimeout(() => {
      setLocalHint(null);
      hintTimerRef.current = null;
    }, 2600);
  }

  function registerBlobUrl(blobUrl: string): string {
    createdBlobUrlsRef.current.add(blobUrl);
    return blobUrl;
  }

  function revokeBlobUrl(blobUrl: string | null) {
    if (!blobUrl) {
      return;
    }
    URL.revokeObjectURL(blobUrl);
    createdBlobUrlsRef.current.delete(blobUrl);
  }

  function revokeAllBlobUrls() {
    for (const url of createdBlobUrlsRef.current) {
      URL.revokeObjectURL(url);
    }
    createdBlobUrlsRef.current.clear();
  }

  useEffect(() => {
    applyDocumentTheme(state.themeMode);
  }, [state.themeMode]);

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
    const blobs = createdBlobUrlsRef.current;
    return () => {
      if (hintTimerRef.current !== null) {
        window.clearTimeout(hintTimerRef.current);
      }
      for (const url of blobs) {
        URL.revokeObjectURL(url);
      }
      blobs.clear();
    };
  }, []);

  useEffect(() => {
    const video = videoRef.current;
    if (!video || !activeTrack?.subtitleUrl) {
      return;
    }
    const syncTrackMode = () => {
      const tracks = video.textTracks;
      for (let i = 0; i < tracks.length; i += 1) {
        tracks[i].mode = subtitlesEnabled ? "showing" : "hidden";
      }
    };
    syncTrackMode();
    const timer = window.setTimeout(syncTrackMode, 120);
    return () => window.clearTimeout(timer);
  }, [activeTrack?.id, activeTrack?.subtitleUrl, subtitlesEnabled]);

  async function buildSubtitleBlobUrl(file: File): Promise<string> {
    const text = await file.text();
    const vtt = srtToVtt(text);
    const blob = new Blob([vtt], { type: "text/vtt;charset=utf-8" });
    return registerBlobUrl(URL.createObjectURL(blob));
  }

  async function attachSubtitleToActiveTrack(file: File) {
    if (!activeTrack) {
      return;
    }
    try {
      const nextSubUrl = await buildSubtitleBlobUrl(file);
      const targetId = activeTrack.id;
      setPlaylist((prev) =>
        prev.map((track) => {
          if (track.id !== targetId) {
            return track;
          }
          revokeBlobUrl(track.subtitleUrl);
          return {
            ...track,
            subtitleUrl: nextSubUrl,
            subtitleName: file.name,
          };
        }),
      );
      setSubtitlesEnabled(true);
      showLocalOverlayHint(t.localSubtitleLoaded(file.name));
    } catch {
      showLocalOverlayHint(t.localSubtitleLoadFailed);
    }
  }

  async function ingestLocalFiles(fileList: FileList | File[], append: boolean) {
    const files = Array.from(fileList);
    if (files.length === 0) {
      return;
    }
    const videoFiles = sortFilesNaturally(files.filter((file) => isVideoFile(file)));
    const subtitleFiles = sortFilesNaturally(
      files.filter((file) => isSubtitleFilename(file.name)),
    );

    if (videoFiles.length === 0 && subtitleFiles.length > 0 && activeTrack) {
      await attachSubtitleToActiveTrack(subtitleFiles[0]);
      return;
    }

    if (videoFiles.length === 0) {
      setError(t.localNoPlayableDrop);
      return;
    }

    setError(null);
    const subtitleUrlByIndex = new Map<number, string>();
    const newTracks: LocalTrack[] = [];

    for (const videoFile of videoFiles) {
      const matchedSubIdx = matchSubtitleIndex(
        videoFile.name,
        subtitleFiles,
        videoFiles.length,
      );
      let subtitleUrl: string | null = null;
      let subtitleName: string | null = null;
      if (matchedSubIdx !== -1) {
        const subFile = subtitleFiles[matchedSubIdx];
        let cached = subtitleUrlByIndex.get(matchedSubIdx);
        if (!cached) {
          try {
            cached = await buildSubtitleBlobUrl(subFile);
            subtitleUrlByIndex.set(matchedSubIdx, cached);
          } catch {
            cached = undefined;
          }
        }
        if (cached) {
          subtitleUrl = cached;
          subtitleName = subFile.name;
        }
      }

      trackSeqRef.current += 1;
      newTracks.push({
        id: `local-${trackSeqRef.current}`,
        url: registerBlobUrl(URL.createObjectURL(videoFile)),
        name: videoFile.name,
        resumeKey: buildLocalResumeKey(videoFile),
        subtitleUrl,
        subtitleName,
      });
    }

    if (append && playlist.length > 0) {
      setPlaylist((prev) => [...prev, ...newTracks]);
      if (newTracks.some((track) => track.subtitleUrl)) {
        setSubtitlesEnabled(true);
      }
      return;
    }

    for (const old of playlist) {
      revokeBlobUrl(old.url);
      revokeBlobUrl(old.subtitleUrl);
    }
    appliedResumeKeyRef.current = null;
    lastSavedAtRef.current = 0;
    setLocalHint(null);
    setPlaybackRate(1);
    setSubtitlesEnabled(true);
    setShowPlaylist(false);
    setActiveTrackIndex(0);
    setPlaylist(newTracks);
  }

  function selectTrack(index: number) {
    if (index < 0 || index >= playlist.length || index === activeTrackIndex) {
      return;
    }
    persistLocalProgress(true);
    appliedResumeKeyRef.current = null;
    lastSavedAtRef.current = 0;
    setLocalHint(null);
    setActiveTrackIndex(index);
  }

  function removeTrack(index: number) {
    const target = playlist[index];
    if (!target) {
      return;
    }
    if (index === activeTrackIndex) {
      persistLocalProgress(true);
      appliedResumeKeyRef.current = null;
    }
    revokeBlobUrl(target.url);
    revokeBlobUrl(target.subtitleUrl);
    const remaining = playlist.filter((_, i) => i !== index);
    setPlaylist(remaining);
    if (remaining.length === 0) {
      setShowPlaylist(false);
      setActiveTrackIndex(0);
    } else if (index < activeTrackIndex) {
      setActiveTrackIndex((prev) => Math.max(0, prev - 1));
    } else if (activeTrackIndex >= remaining.length) {
      setActiveTrackIndex(remaining.length - 1);
    }
  }

  function exitLocalPlayer() {
    persistLocalProgress(true);
    revokeAllBlobUrls();
    setPlaylist([]);
    setActiveTrackIndex(0);
    setShowPlaylist(false);
    setLocalHint(null);
  }

  function handleLocalLoadedMetadata() {
    const video = videoRef.current;
    if (
      !video ||
      !activeTrack ||
      appliedResumeKeyRef.current === activeTrack.resumeKey
    ) {
      return;
    }
    appliedResumeKeyRef.current = activeTrack.resumeKey;
    video.playbackRate = playbackRate;
    const savedTime = loadLocalResumeTime(activeTrack.resumeKey);
    if (savedTime === null) {
      return;
    }
    if (Number.isFinite(video.duration) && savedTime < video.duration - 3) {
      video.currentTime = savedTime;
      showLocalOverlayHint(`${t.resumePrefix} ${formatResumeTime(savedTime)}`);
    }
  }

  function persistLocalProgress(force: boolean) {
    const video = videoRef.current;
    if (!video || !activeTrack) {
      return;
    }
    const now = Date.now();
    if (!force && now - lastSavedAtRef.current < 2000) {
      return;
    }
    lastSavedAtRef.current = now;
    saveLocalResumeTime(activeTrack.resumeKey, video.currentTime, video.duration);
  }

  function handleFileChange(event: ChangeEvent<HTMLInputElement>) {
    const files = event.target.files;
    if (files && files.length > 0) {
      void ingestLocalFiles(files, playlist.length > 0);
    }
    event.target.value = "";
  }

  function handleSubtitleChange(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    if (file) {
      void attachSubtitleToActiveTrack(file);
    }
    event.target.value = "";
  }

  function handleDragEnter(event: DragEvent) {
    event.preventDefault();
    dragDepthRef.current += 1;
    setDragging(true);
  }

  function handleDragLeave(event: DragEvent) {
    event.preventDefault();
    dragDepthRef.current = Math.max(0, dragDepthRef.current - 1);
    if (dragDepthRef.current === 0) {
      setDragging(false);
    }
  }

  function handleDrop(event: DragEvent) {
    event.preventDefault();
    dragDepthRef.current = 0;
    setDragging(false);
    const files = event.dataTransfer.files;
    if (files && files.length > 0) {
      void ingestLocalFiles(files, playlist.length > 0);
    }
  }

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setError(null);
    try {
      const resolved = resolveNavigationInput(input, state.searchEngine);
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

  function cycleSpeed() {
    const next = nextPlaybackRate(playbackRate);
    setPlaybackRate(next);
    if (videoRef.current) {
      videoRef.current.playbackRate = next;
    }
  }

  if (activeTrack) {
    const hasQueue = playlist.length > 1;
    return (
      <div
        className={`local-player-shell ${showPlaylist ? "playlist-open" : ""}`}
        onDragOver={(e) => e.preventDefault()}
        onDrop={handleDrop}
      >
        <input
          ref={fileInputRef}
          type="file"
          multiple
          accept="video/*,.mkv,.mp4,.webm,.mov,.srt,.vtt"
          hidden
          onChange={handleFileChange}
        />
        <input
          ref={subtitleInputRef}
          type="file"
          accept=".srt,.vtt"
          hidden
          onChange={handleSubtitleChange}
        />
        <video
          key={activeTrack.id}
          ref={videoRef}
          className="local-video"
          data-ghosttv-local="true"
          src={activeTrack.url}
          controls
          autoPlay
          onLoadedMetadata={handleLocalLoadedMetadata}
          onRateChange={(e) => setPlaybackRate(e.currentTarget.playbackRate)}
          onTimeUpdate={() => persistLocalProgress(false)}
          onPause={() => persistLocalProgress(true)}
          onEnded={() => {
            persistLocalProgress(true);
            if (activeTrackIndex + 1 < playlist.length) {
              selectTrack(activeTrackIndex + 1);
            }
          }}
        >
          {activeTrack.subtitleUrl && (
            <track
              key={activeTrack.subtitleUrl}
              kind="subtitles"
              label={activeTrack.subtitleName ?? t.localSubtitleBtn}
              src={activeTrack.subtitleUrl}
              default
            />
          )}
        </video>
        <div className="local-overlay">
          <div className="local-top">
            <div className="local-top-group">
              <button
                type="button"
                className="local-btn"
                onClick={exitLocalPlayer}
              >
                <ArrowLeft size={13} />
                {t.back}
              </button>
              {hasQueue && (
                <>
                  <button
                    type="button"
                    className="local-btn icon-only"
                    title={t.localPrevBtn}
                    disabled={activeTrackIndex <= 0}
                    onClick={() => selectTrack(activeTrackIndex - 1)}
                  >
                    <SkipBack size={12} />
                  </button>
                  <button
                    type="button"
                    className="local-btn icon-only"
                    title={t.localNextBtn}
                    disabled={activeTrackIndex >= playlist.length - 1}
                    onClick={() => selectTrack(activeTrackIndex + 1)}
                  >
                    <SkipForward size={12} />
                  </button>
                </>
              )}
            </div>

            <span className="local-filename" title={activeTrack.name}>
              {localHint ? `${activeTrack.name} · ${localHint}` : activeTrack.name}
            </span>

            <div className="local-top-group">
              <button
                type="button"
                className={`local-btn ${activeTrack.subtitleUrl && subtitlesEnabled ? "active" : ""}`}
                title={
                  activeTrack.subtitleUrl
                    ? `${activeTrack.subtitleName ?? t.localSubtitleBtn} (${subtitlesEnabled ? t.localSubtitleOn : t.localSubtitleOff})`
                    : t.localSubtitleBtn
                }
                onClick={() => {
                  if (activeTrack.subtitleUrl) {
                    setSubtitlesEnabled((prev) => !prev);
                  } else {
                    subtitleInputRef.current?.click();
                  }
                }}
              >
                <Captions size={12} />
                {activeTrack.subtitleUrl
                  ? subtitlesEnabled
                    ? t.localSubtitleOn
                    : t.localSubtitleOff
                  : t.localSubtitleBtn}
              </button>
              <button
                type="button"
                className={`local-btn ${showPlaylist ? "active" : ""}`}
                title={t.localPlaylistBtn}
                onClick={() => setShowPlaylist((prev) => !prev)}
              >
                <ListVideo size={12} />
                <span>
                  {activeTrackIndex + 1}/{playlist.length}
                </span>
              </button>
              <button type="button" className="local-btn" onClick={cycleSpeed}>
                {formatPlaybackRate(playbackRate)}
              </button>
            </div>
          </div>

          {showPlaylist && (
            <aside className="local-playlist-drawer" aria-label={t.localPlaylistBtn}>
              <div className="local-playlist-header">
                <span>
                  {t.localPlaylistBtn} ({playlist.length})
                </span>
                <div className="local-top-group">
                  <button
                    type="button"
                    className="local-btn"
                    onClick={() => subtitleInputRef.current?.click()}
                  >
                    <Captions size={11} />
                    {t.localSubtitleBtn}
                  </button>
                  <button
                    type="button"
                    className="local-btn"
                    onClick={() => fileInputRef.current?.click()}
                  >
                    <Plus size={11} />
                    {t.localAddFilesBtn}
                  </button>
                </div>
              </div>
              <ul className="local-playlist-list">
                {playlist.map((track, idx) => (
                  <li
                    key={track.id}
                    className={`local-playlist-item ${idx === activeTrackIndex ? "active" : ""}`}
                  >
                    <button
                      type="button"
                      className="local-playlist-play"
                      onClick={() => selectTrack(idx)}
                    >
                      <span className="local-playlist-idx">{idx + 1}.</span>
                      <span className="local-playlist-name" title={track.name}>
                        {track.name}
                      </span>
                      {track.subtitleName && (
                        <span className="local-sub-tag">CC</span>
                      )}
                    </button>
                    <button
                      type="button"
                      className="local-playlist-remove"
                      title={t.localRemoveTrackTitle}
                      onClick={() => removeTrack(idx)}
                    >
                      <Trash2 size={11} />
                    </button>
                  </li>
                ))}
              </ul>
            </aside>
          )}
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
      onDragEnter={handleDragEnter}
      onDragOver={(e) => {
        e.preventDefault();
      }}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      <div className="ambient-bg" aria-hidden="true">
        <span className="ambient-orb orb-cyan" />
        <span className="ambient-orb orb-violet" />
        <span className="ambient-orb orb-prism" />
        <span className="ambient-sheen" />
      </div>
      {dragging && (
        <div className="drop-curtain" aria-live="polite">
          <div className="drop-curtain-card">
            <Upload size={22} />
            <div className="drop-curtain-title">{t.localDropHintTitle}</div>
            <div className="drop-curtain-sub">{t.localDropHintSub}</div>
          </div>
        </div>
      )}
      <input
        ref={fileInputRef}
        type="file"
        multiple
        accept="video/*,.mkv,.mp4,.webm,.mov,.srt,.vtt"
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
            onPointerMove={updateSpotlightVars}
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
          onPointerMove={updateSpotlightVars}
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
