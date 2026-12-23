import {
  useEffect,
  useRef,
  useState,
  type FormEvent,
  type WheelEvent,
} from "react";
import {
  ArrowLeft,
  Bookmark,
  Check,
  ClipboardPaste,
  EyeOff,
  FolderOpen,
  Ghost,
  Home,
  Puzzle,
  RotateCw,
  ShieldCheck,
  SlidersHorizontal,
  Tv,
  X,
} from "lucide-react";
import { buildOneClickBookmarklet } from "../adapters/bookmarklet";
import {
  SITE_ADAPTERS,
  matchAdapter,
  resolveNavigationInput,
} from "../adapters/registry";
import {
  fetchAppState,
  formatClipboardError,
  formatExtensionInstallError,
  hideWindow,
  installBrowserExtension,
  navigateStage,
  playFromClipboard,
  quitApp,
  resetWindowPosition,
  setClickThrough,
  setDrawerOpen,
  startWindowDrag,
  subscribeAppState,
  triggerStageAction,
  updateSettings,
} from "../shared/tauri";
import {
  DEFAULT_APP_STATE,
  type AppStateSnapshot,
  type BrowserExtensionTarget,
} from "../shared/types";
import "./chrome.css";

export function ChromeApp() {
  const [state, setState] = useState<AppStateSnapshot>(DEFAULT_APP_STATE);
  const [urlInput, setUrlInput] = useState("");
  const [editingUrl, setEditingUrl] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [bookmarkletCopied, setBookmarkletCopied] = useState(false);
  const [extensionStatus, setExtensionStatus] = useState<string | null>(null);
  const [installingBrowser, setInstallingBrowser] =
    useState<BrowserExtensionTarget | null>(null);
  const copiedTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (copiedTimerRef.current !== null) {
        window.clearTimeout(copiedTimerRef.current);
      }
    };
  }, []);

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
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && state.drawerOpen) {
        void setDrawerOpen(false).then(setState);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [state.drawerOpen]);

  const displayedUrl = editingUrl
    ? urlInput
    : state.isLocalStage
      ? ""
      : state.currentUrl;

  const activeAdapter = matchAdapter(state.currentUrl);

  async function handleSubmitUrl(event: FormEvent) {
    event.preventDefault();
    setNotice(null);
    try {
      const resolved = resolveNavigationInput(urlInput);
      const next = await navigateStage(resolved.url);
      setState(next);
      setEditingUrl(false);
    } catch (err) {
      setNotice(
        err instanceof Error ? err.message : "Unable to open this address.",
      );
    }
  }

  function handleOpacityWheel(event: WheelEvent) {
    event.preventDefault();
    const delta = event.deltaY < 0 ? 0.05 : -0.05;
    const nextOpacity = Math.max(
      0.2,
      Math.min(1, Math.round((state.opacity + delta) * 100) / 100),
    );
    void updateSettings({ opacity: nextOpacity }).then(setState);
  }

  async function handleCopyBookmarklet() {
    setNotice(null);
    const code = buildOneClickBookmarklet({ autoGhost: true });
    let copied = false;
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(code);
        copied = true;
      }
    } catch {
      copied = false;
    }

    if (!copied) {
      try {
        const textarea = document.createElement("textarea");
        textarea.value = code;
        textarea.setAttribute("readonly", "");
        textarea.style.position = "fixed";
        textarea.style.opacity = "0";
        document.body.appendChild(textarea);
        textarea.select();
        copied = document.execCommand("copy");
        document.body.removeChild(textarea);
      } catch {
        copied = false;
      }
    }

    if (!copied) {
      setNotice("复制书签代码失败，请稍后重试。");
      return;
    }

    setBookmarkletCopied(true);
    if (copiedTimerRef.current !== null) {
      window.clearTimeout(copiedTimerRef.current);
    }
    copiedTimerRef.current = window.setTimeout(() => {
      setBookmarkletCopied(false);
      copiedTimerRef.current = null;
    }, 2000);
  }

  async function handlePlayClipboard() {
    setNotice(null);
    try {
      const next = await playFromClipboard();
      setState(next);
    } catch (err) {
      setNotice(formatClipboardError(err));
    }
  }

  async function handleInstallExtension(browser: BrowserExtensionTarget) {
    setNotice(null);
    setExtensionStatus(null);
    setInstallingBrowser(browser);
    try {
      const result = await installBrowserExtension(browser);
      setExtensionStatus(result.message);
    } catch (err) {
      setNotice(formatExtensionInstallError(err));
    } finally {
      setInstallingBrowser(null);
    }
  }

  const hotkeyRows = [
    ["穿透锁定 / 解锁", state.hotkeys.toggleClickThrough],
    ["老板键隐身 / 呼出", state.hotkeys.bossKey],
    ["一键播剪贴板链接", state.hotkeys.playClipboard],
    ["播放 / 暂停", state.hotkeys.playPause],
    ["快退 10 秒", state.hotkeys.seekBackward],
    ["快进 10 秒", state.hotkeys.seekForward],
    ["透明度 +10%", state.hotkeys.opacityUp],
    ["透明度 -10%", state.hotkeys.opacityDown],
    ["纯净小电视模式", state.hotkeys.togglePureMode],
    ["B站弹幕开关", state.hotkeys.toggleDanmaku],
    ["静音切换", state.hotkeys.toggleMute],
  ];

  return (
    <div className="chrome-shell">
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
            onClick={() => void navigateStage("ghosttv://home").then(setState)}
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

        <button
          type="button"
          className={`icon-btn ${state.pureMode ? "active" : ""}`}
          title={`纯净小电视模式 (${state.hotkeys.togglePureMode})`}
          onClick={() =>
            void updateSettings({ pureMode: !state.pureMode }).then(setState)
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
            void setDrawerOpen(!state.drawerOpen).then(setState)
          }
        >
          {Math.round(state.opacity * 100)}%
        </button>

        <button
          type="button"
          className="ghost-btn"
          title={`锁定鼠标穿透并隐藏顶栏 (${state.hotkeys.toggleClickThrough} 解锁)`}
          onClick={() => void setClickThrough(true).then(setState)}
        >
          <Ghost size={13} />
          <span className="ghost-label">穿透</span>
        </button>

        <button
          type="button"
          className={`icon-btn ${state.drawerOpen ? "active" : ""}`}
          title="设置与快捷键"
          onClick={() =>
            void setDrawerOpen(!state.drawerOpen).then(setState)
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
          onClick={() =>
            void (state.minimizeToTray ? hideWindow() : quitApp())
          }
        >
          <X size={14} />
        </button>
      </header>

      {notice && <div className="error-banner">{notice}</div>}

      {state.drawerOpen && (
        <main className="drawer">
          <div className="drawer-header">
            <h1 className="drawer-title">
              GhostTV 控制中心
              <span className="anticheat-badge">
                <ShieldCheck size={12} />
                零注入 · 防作弊安全
              </span>
            </h1>
            <button
              type="button"
              className="secondary-btn"
              onClick={() => void setDrawerOpen(false).then(setState)}
            >
              返回画面 (Esc)
            </button>
          </div>

          <div className="drawer-grid">
            <section className="panel">
              <div className="panel-heading">悬浮与幽灵躲避</div>

              <div className="slider-row">
                <div className="slider-top">
                  <span>窗口透明度</span>
                  <span className="slider-val">
                    {Math.round(state.opacity * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={20}
                  max={100}
                  step={1}
                  value={Math.round(state.opacity * 100)}
                  onChange={(e) =>
                    void updateSettings({
                      opacity: Number(e.target.value) / 100,
                    }).then(setState)
                  }
                />
              </div>

              <div className="control-row">
                <div className="control-label">
                  <span>光标靠近自动虚化躲避</span>
                  <span className="control-sub">
                    穿透模式下鼠标移入画面自动变极淡
                  </span>
                </div>
                <button
                  type="button"
                  aria-label="切换光标自动躲避"
                  className={`switch ${state.cursorDodge ? "on" : ""}`}
                  onClick={() =>
                    void updateSettings({
                      cursorDodge: !state.cursorDodge,
                    }).then(setState)
                  }
                />
              </div>

              <div className="slider-row">
                <div className="slider-top">
                  <span>躲避时透明底限</span>
                  <span className="slider-val">
                    {Math.round(state.dodgeOpacity * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={4}
                  max={50}
                  step={1}
                  value={Math.round(state.dodgeOpacity * 100)}
                  onChange={(e) =>
                    void updateSettings({
                      dodgeOpacity: Number(e.target.value) / 100,
                    }).then(setState)
                  }
                />
              </div>

              <div className="control-row">
                <div className="control-label">
                  <span>纯净小电视模式</span>
                  <span className="control-sub">
                    自动隐藏侧边栏与评论区，保留原生弹幕
                  </span>
                </div>
                <button
                  type="button"
                  aria-label="切换纯净模式"
                  className={`switch ${state.pureMode ? "on" : ""}`}
                  onClick={() =>
                    void updateSettings({ pureMode: !state.pureMode }).then(
                      setState,
                    )
                  }
                />
              </div>

              <div className="control-row">
                <div className="control-label">
                  <span>贴边磁吸定位</span>
                  <span className="control-sub">拖到屏幕边缘与四角自动吸附</span>
                </div>
                <button
                  type="button"
                  aria-label="切换贴边磁吸"
                  className={`switch ${state.edgeSnap ? "on" : ""}`}
                  onClick={() =>
                    void updateSettings({ edgeSnap: !state.edgeSnap }).then(
                      setState,
                    )
                  }
                />
              </div>

              <div className="control-row">
                <div className="control-label">
                  <span>点关闭时最小化到托盘</span>
                  <span className="control-sub">随时从右下角托盘唤回</span>
                </div>
                <button
                  type="button"
                  aria-label="切换托盘常驻"
                  className={`switch ${state.minimizeToTray ? "on" : ""}`}
                  onClick={() =>
                    void updateSettings({
                      minimizeToTray: !state.minimizeToTray,
                    }).then(setState)
                  }
                />
              </div>

              <div className="control-row">
                <div className="control-label">
                  <span>老板键联动暂停/恢复</span>
                  <span className="control-sub">
                    隐身时自动暂停视频，呼出时自动续播
                  </span>
                </div>
                <button
                  type="button"
                  aria-label="切换老板键联动暂停与恢复"
                  className={`switch ${state.bossPauseMedia ? "on" : ""}`}
                  onClick={() =>
                    void updateSettings({
                      bossPauseMedia: !state.bossPauseMedia,
                    }).then(setState)
                  }
                />
              </div>
            </section>

            <section className="panel">
              <div className="panel-heading">游戏内全局热键（免 Alt-Tab）</div>
              <div className="hotkey-list">
                {hotkeyRows.map(([label, combo]) => (
                  <div className="hotkey-item" key={label}>
                    <span>{label}</span>
                    <kbd className="kbd">{combo}</kbd>
                  </div>
                ))}
              </div>
              {state.hotkeyWarnings.length > 0 && (
                <div className="warning-box">
                  部分快捷键可能与其他软件冲突，可通过系统托盘菜单随时操作。
                </div>
              )}
            </section>
          </div>

          <section className="panel">
            <div className="panel-heading">一键摸鱼 · 浏览器直连</div>
            <div className="drawer-actions">
              <button
                type="button"
                className="primary-action-btn"
                disabled={installingBrowser !== null}
                onClick={() => void handleInstallExtension("edge")}
              >
                <Puzzle size={13} />
                {installingBrowser === "edge"
                  ? "正在准备..."
                  : "一键安装 Edge 插件"}
              </button>
              <button
                type="button"
                className="secondary-btn"
                disabled={installingBrowser !== null}
                onClick={() => void handleInstallExtension("chrome")}
              >
                <Puzzle size={13} />
                {installingBrowser === "chrome"
                  ? "正在准备..."
                  : "安装 Chrome 插件"}
              </button>
              <button
                type="button"
                className="secondary-btn"
                disabled={installingBrowser !== null}
                onClick={() => void handleInstallExtension("open_folder")}
              >
                <FolderOpen size={13} />
                打开插件目录
              </button>
            </div>
            {extensionStatus && (
              <div className="install-status-box">{extensionStatus}</div>
            )}
            <p className="quick-connect-tip">
              ① 点击上方按钮自动释放内置插件、复制目录并拉起浏览器扩展页 → ②
              打开「开发人员模式」→「加载解压缩的扩展」→ Ctrl+V
              回车（支持免弹窗直连与当前站点登录态同步）。
            </p>
            <div className="drawer-actions">
              <button
                type="button"
                className={`secondary-btn ${bookmarkletCopied ? "copied" : ""}`}
                onClick={() => void handleCopyBookmarklet()}
              >
                {bookmarkletCopied ? (
                  <>
                    <Check size={13} />
                    已复制书签代码 ✓
                  </>
                ) : (
                  <>
                    <Bookmark size={13} />
                    免安装书签脚本 (Bookmarklet)
                  </>
                )}
              </button>
              <button
                type="button"
                className="secondary-btn"
                onClick={() => void handlePlayClipboard()}
              >
                <ClipboardPaste size={13} />
                直接播剪贴板链接 ({state.hotkeys.playClipboard})
              </button>
            </div>
          </section>

          <section className="panel">
            <div className="panel-heading">内置站点适配器 · 一键切换</div>
            <div className="adapter-pills">
              {SITE_ADAPTERS.map((adapter) => (
                <button
                  type="button"
                  key={adapter.id}
                  className="adapter-pill"
                  onClick={() =>
                    void navigateStage(adapter.homeUrl).then(setState)
                  }
                >
                  <span
                    className="site-dot"
                    style={{ backgroundColor: adapter.accentColor }}
                  />
                  {adapter.name}
                </button>
              ))}
              <button
                type="button"
                className="adapter-pill"
                onClick={() =>
                  void navigateStage("ghosttv://home").then(setState)
                }
              >
                <span
                  className="site-dot"
                  style={{ backgroundColor: "#38bdf8" }}
                />
                本地视频 / 首页
              </button>
            </div>
            <div className="drawer-actions">
              <button
                type="button"
                className="secondary-btn"
                onClick={() => void resetWindowPosition()}
              >
                重置窗口位置与尺寸
              </button>
              <button
                type="button"
                className="secondary-btn"
                onClick={() => void quitApp()}
              >
                完全退出 GhostTV
              </button>
            </div>
          </section>
        </main>
      )}
    </div>
  );
}
