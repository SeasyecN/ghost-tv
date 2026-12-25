import { useEffect, useRef, useState } from "react";
import {
  Bookmark,
  Check,
  ClipboardPaste,
  FolderOpen,
  KeyRound,
  Puzzle,
  RefreshCw,
} from "lucide-react";
import { buildOneClickBookmarklet } from "../../adapters/bookmarklet";
import { SITE_ADAPTERS } from "../../adapters/registry";
import {
  fetchPairingInfo,
  formatClipboardError,
  formatExtensionInstallError,
  installBrowserExtension,
  navigateStage,
  playFromClipboard,
  quitApp,
  regeneratePairingToken,
  resetWindowPosition,
} from "../../shared/tauri";
import type {
  AppStateSnapshot,
  BrowserExtensionTarget,
} from "../../shared/types";

async function copyTextToClipboard(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // Fall back to execCommand below.
  }

  try {
    const textarea = document.createElement("textarea");
    textarea.value = text;
    textarea.setAttribute("readonly", "");
    textarea.style.position = "fixed";
    textarea.style.opacity = "0";
    document.body.appendChild(textarea);
    textarea.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(textarea);
    return ok;
  } catch {
    return false;
  }
}

interface CompanionPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice: (message: string | null) => void;
}

export function CompanionPanel({
  state,
  onStateChange,
  onNotice,
}: CompanionPanelProps) {
  const [bookmarkletCopied, setBookmarkletCopied] = useState(false);
  const [pairingCopied, setPairingCopied] = useState(false);
  const [pairingStatus, setPairingStatus] = useState<string | null>(null);
  const [extensionStatus, setExtensionStatus] = useState<string | null>(null);
  const [installingBrowser, setInstallingBrowser] =
    useState<BrowserExtensionTarget | null>(null);
  const copiedTimerRef = useRef<number | null>(null);
  const pairingTimerRef = useRef<number | null>(null);
  const mountedRef = useRef(true);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      if (copiedTimerRef.current !== null) {
        window.clearTimeout(copiedTimerRef.current);
        copiedTimerRef.current = null;
      }
      if (pairingTimerRef.current !== null) {
        window.clearTimeout(pairingTimerRef.current);
        pairingTimerRef.current = null;
      }
    };
  }, []);

  async function handleCopyBookmarklet() {
    onNotice(null);
    const code = buildOneClickBookmarklet({ autoGhost: true });
    const copied = await copyTextToClipboard(code);

    if (!copied) {
      onNotice("复制书签代码失败，请稍后重试。");
      return;
    }

    if (!mountedRef.current) {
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

  async function handleCopyPairingToken() {
    onNotice(null);
    setPairingStatus(null);
    try {
      const info = await fetchPairingInfo();
      if (!info.paired || !info.token) {
        onNotice("本地配对凭证尚未生成，请点击「重新生成配对码」。");
        return;
      }
      const copied = await copyTextToClipboard(info.token);
      if (!copied) {
        onNotice("复制配对码失败，请稍后重试。");
        return;
      }
      if (!mountedRef.current) {
        return;
      }
      setPairingCopied(true);
      setPairingStatus(
        "已复制配对码：仅用于手动解压 zip 的浏览器扩展，勿泄露给陌生网页。",
      );
      if (pairingTimerRef.current !== null) {
        window.clearTimeout(pairingTimerRef.current);
      }
      pairingTimerRef.current = window.setTimeout(() => {
        setPairingCopied(false);
        pairingTimerRef.current = null;
      }, 2200);
    } catch {
      onNotice("读取配对码失败，请稍后重试。");
    }
  }

  async function handleRegeneratePairingToken() {
    onNotice(null);
    setPairingStatus(null);
    try {
      const info = await regeneratePairingToken();
      const copied = info.token ? await copyTextToClipboard(info.token) : false;
      if (!mountedRef.current) {
        return;
      }
      setPairingStatus(
        copied
          ? "已重新生成并复制配对码；内置一键安装插件已同步更新，手动 zip 插件请重新粘贴。"
          : "已重新生成配对码；内置一键安装插件已同步更新，手动 zip 插件请重新复制粘贴。",
      );
    } catch {
      onNotice("重新生成配对码失败，请检查本地应用目录权限。");
    }
  }

  async function handlePlayClipboard() {
    onNotice(null);
    try {
      const next = await playFromClipboard();
      onStateChange(next);
    } catch (err) {
      onNotice(formatClipboardError(err));
    }
  }

  async function handleInstallExtension(browser: BrowserExtensionTarget) {
    onNotice(null);
    setExtensionStatus(null);
    setInstallingBrowser(browser);
    try {
      const result = await installBrowserExtension(browser);
      if (mountedRef.current) {
        setExtensionStatus(result.message);
      }
    } catch (err) {
      onNotice(formatExtensionInstallError(err));
    } finally {
      if (mountedRef.current) {
        setInstallingBrowser(null);
      }
    }
  }

  return (
    <>
      {state.handoffPortConflict && (
        <div className="warning-box">
          本地直连端口 17892 已被其他程序占用，为保护登录态安全已停止直连接收 Cookie。关闭占用程序并重启 GhostTV 即可恢复；期间仍可使用剪贴板热键或 ghosttv:// 播放。
        </div>
      )}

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
            直接播剪贴板链接 ({state.hotkeys.playClipboard || "已禁用"})
          </button>
        </div>
        <div className="drawer-actions">
          <button
            type="button"
            className={`secondary-btn ${pairingCopied ? "copied" : ""}`}
            onClick={() => void handleCopyPairingToken()}
          >
            {pairingCopied ? (
              <>
                <Check size={13} />
                已复制配对码 ✓
              </>
            ) : (
              <>
                <KeyRound size={13} />
                复制配对码（手动 zip 插件）
              </>
            )}
          </button>
          <button
            type="button"
            className="secondary-btn"
            onClick={() => void handleRegeneratePairingToken()}
          >
            <RefreshCw size={13} />
            重新生成配对码
          </button>
        </div>
        {pairingStatus && (
          <div className="install-status-box">{pairingStatus}</div>
        )}
      </section>

      <section className="panel">
        <div className="panel-heading">内置站点适配器 · 一键切换</div>
        <div className="adapter-pills">
          {SITE_ADAPTERS.filter((adapter) => Boolean(adapter.homeUrl)).map(
            (adapter) => (
              <button
                type="button"
                key={adapter.id}
                className="adapter-pill"
                onClick={() =>
                  void navigateStage(adapter.homeUrl).then(onStateChange)
                }
              >
                <span
                  className="site-dot"
                  style={{ backgroundColor: adapter.accentColor }}
                />
                {adapter.name}
              </button>
            ),
          )}
          <button
            type="button"
            className="adapter-pill"
            onClick={() =>
              void navigateStage("ghosttv://home").then(onStateChange)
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
    </>
  );
}
