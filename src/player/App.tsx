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
  ClipboardPaste,
  Film,
  Ghost,
  Play,
  Puzzle,
  Upload,
} from "lucide-react";
import { SITE_ADAPTERS, resolveNavigationInput } from "../adapters/registry";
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

const SITE_DESCRIPTIONS: Record<string, string> = {
  bilibili: "保留原画与原生弹幕 · 支持视频/番剧/直播",
  youtube: "自动纯净满窗 · 支持长视频与直播",
  twitch: "隐藏侧栏聊天 · 极简游戏直播小窗",
};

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

  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const lastSavedAtRef = useRef<number>(0);
  const appliedResumeKeyRef = useRef<string | null>(null);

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
      setResumeHint(`已续播 ${formatResumeTime(savedTime)}`);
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
      setError(
        err instanceof Error ? err.message : "请输入有效的 http/https 链接。",
      );
    }
  }

  async function handlePlayClipboard() {
    setError(null);
    try {
      const next = await playFromClipboard();
      setState(next);
    } catch (err) {
      setError(formatClipboardError(err));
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
      setError(formatExtensionInstallError(err));
    } finally {
      setInstallingBrowser(null);
    }
  }

  function cycleSpeed() {
    const speeds = [1, 1.25, 1.5, 2, 0.75];
    const idx = speeds.indexOf(playbackRate);
    const next = speeds[(idx + 1) % speeds.length];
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
              返回
            </button>
            <span className="local-filename" title={localMedia.name}>
              {resumeHint ? `${localMedia.name} · ${resumeHint}` : localMedia.name}
            </span>
            <button type="button" className="local-btn" onClick={cycleSpeed}>
              {playbackRate}x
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
            <h1 className="hero-title">GhostTV 小电视</h1>
            <p className="hero-sub">
              游戏无边框悬浮 · 鼠标穿透 · 光标靠近自动虚化躲避
            </p>
          </div>
        </div>
        <div className="hero-actions">
          <button
            type="button"
            className="clipboard-btn"
            title={`读取剪贴板中的视频链接并立即播放 (${state.hotkeys.playClipboard})`}
            onClick={() => void handlePlayClipboard()}
          >
            <ClipboardPaste size={12} />
            一键播剪贴板
          </button>
          {canResume && (
            <button
              type="button"
              className="resume-btn"
              onClick={() => void navigateStage(state.lastUrl)}
            >
              <Play size={12} />
              继续上次
            </button>
          )}
        </div>
      </div>

      <form className="stage-url-form" onSubmit={(e) => void handleSubmit(e)}>
        <input
          className="stage-url-input"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="粘贴视频/直播/Jellyfin/Plex 链接、BV号或搜索词..."
        />
        <button type="submit" className="stage-url-submit">
          播放
        </button>
      </form>
      {error && <div className="stage-error">{error}</div>}
      {state.handoffPortConflict && (
        <div className="stage-error">
          本地直连端口 17892 已被其他程序占用，已暂停直连接收 Cookie（不影响剪贴板热键与 ghosttv:// 播放）。
        </div>
      )}

      <div className="quick-grid">
        {primaryAdapters.map((adapter) => (
          <button
            type="button"
            key={adapter.id}
            className="site-card"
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
                {SITE_DESCRIPTIONS[adapter.id] ?? "自动适配纯视频悬浮"}
              </div>
            </div>
          </button>
        ))}

        <button
          type="button"
          className="site-card"
          onClick={() => fileInputRef.current?.click()}
        >
          <div className="site-badge" style={{ backgroundColor: "#0ea5e9" }}>
            <Film size={16} />
          </div>
          <div className="site-card-info">
            <div className="site-card-name">本地视频</div>
            <div className="site-card-desc">
              点击选择或直接拖入 MP4 / WebM / MKV
            </div>
          </div>
        </button>
      </div>

      {(extraAdapters.length > 0 || selfHostedAdapters.length > 0) && (
        <div className="extra-sites-strip">
          <span className="extra-sites-label">更多站点</span>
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
              title={`请在上方地址栏直接输入自建 ${adapter.name} 服务地址`}
            >
              <span
                className="extra-site-dot"
                style={{ backgroundColor: adapter.accentColor }}
              />
              {adapter.name}（地址栏输入）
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
            内置浏览器插件 · 一键摸鱼免弹窗直连
          </span>
          <span className="companion-sub">
            {extensionStatus ??
              "自动复制目录并拉起扩展页：开启「开发人员模式」→「加载解压缩的扩展」→ Ctrl+V 回车"}
          </span>
        </div>
        <div className="companion-actions">
          <button
            type="button"
            className="companion-btn primary"
            disabled={installingBrowser !== null}
            onClick={() => void handleInstallExtension("edge")}
          >
            {installingBrowser === "edge" ? "准备中..." : "一键安装 Edge 插件"}
          </button>
          <button
            type="button"
            className="companion-btn"
            disabled={installingBrowser !== null}
            onClick={() => void handleInstallExtension("chrome")}
          >
            {installingBrowser === "chrome" ? "准备中..." : "Chrome"}
          </button>
        </div>
      </div>

      <div className="hotkey-strip">
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.toggleClickThrough || "已禁用"}</kbd> 穿透锁定
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.bossKey || "已禁用"}</kbd> 老板键
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.cycleCorner || "已禁用"}</kbd> 四角瞬移
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.playClipboard || "已禁用"}</kbd> 播剪贴板
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.playPause || "已禁用"}</kbd> 播放/暂停
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.togglePureMode || "已禁用"}</kbd> 纯净模式
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.toggleDanmaku || "已禁用"}</kbd> 弹幕开关
        </span>
        <span className="hotkey-pill">
          <kbd>{state.hotkeys.toggleMute || "已禁用"}</kbd> 静音切换
        </span>
        <span className="hotkey-pill">
          <Upload size={11} /> 支持直接拖入本地视频
        </span>
      </div>
    </div>
  );
}
