import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getMessages, type AppLocale } from "./i18n";
import {
  DEFAULT_APP_STATE,
  DEFAULT_HOTKEYS,
  type AppStateSnapshot,
  type BackupImportMode,
  type BrowserExtensionTarget,
  type ExtensionInstallResult,
  type HotkeyMap,
  type ImportBackupResult,
  type MonitorInfo,
  type PairingInfo,
  type SettingsPatch,
  type SleepTimerAction,
  type StageMediaAction,
  type UpdateCheckInfo,
  type WindowSizePresetId,
} from "./types";

const STATE_EVENT = "ghosttv://state";
let previewState: AppStateSnapshot = { ...DEFAULT_APP_STATE };

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function fetchAppState(): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("get_state");
}

export async function navigateStage(url: string): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    previewState = {
      ...previewState,
      currentUrl: url,
      isLocalStage: url === "ghosttv://home",
    };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("navigate_stage", { url });
}

export async function playFromClipboard(): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    return DEFAULT_APP_STATE;
  }
  return invoke<AppStateSnapshot>("play_from_clipboard");
}

const INTERNAL_ERROR_PATTERN =
  /panic|hresult|0x[0-9a-f]+|stack backtrace|src-tauri|::|[a-z]:\\|\/home\/|\/users\//i;
const HAS_CJK_PATTERN = /[\u4e00-\u9fff]/;

export function formatClipboardError(
  err: unknown,
  locale: AppLocale = "zh-CN",
): string {
  const raw =
    typeof err === "string"
      ? err.trim()
      : err instanceof Error
        ? err.message.trim()
        : "";

  if (
    raw &&
    !INTERNAL_ERROR_PATTERN.test(raw) &&
    (locale === "en-US" || HAS_CJK_PATTERN.test(raw))
  ) {
    return raw;
  }
  return getMessages(locale).clipboardFallbackError;
}

export async function setClickThrough(
  enabled: boolean,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    previewState = {
      ...previewState,
      clickThrough: enabled,
      drawerOpen: enabled ? false : previewState.drawerOpen,
    };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("set_click_through", { enabled });
}

export async function setDrawerOpen(open: boolean): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    previewState = { ...previewState, drawerOpen: open };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("set_drawer_open", { open });
}

export async function updateSettings(
  patch: SettingsPatch,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    previewState = { ...previewState, ...patch };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("update_settings", { patch });
}

export async function setAutostart(
  enabled: boolean,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    previewState = { ...previewState, autostart: enabled };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("set_autostart", { enabled });
}

export async function updateHotkeys(
  hotkeys: HotkeyMap,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    previewState = { ...previewState, hotkeys, hotkeyWarnings: [] };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("update_hotkeys", { hotkeys });
}

export async function resetHotkeys(): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    previewState = {
      ...previewState,
      hotkeys: { ...DEFAULT_HOTKEYS },
      hotkeyWarnings: [],
    };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("reset_hotkeys");
}

export async function fetchPairingInfo(): Promise<PairingInfo> {
  if (!isTauriRuntime()) {
    return { paired: false, token: "", portConflict: false };
  }
  return invoke<PairingInfo>("get_pairing_info");
}

export async function regeneratePairingToken(): Promise<PairingInfo> {
  if (!isTauriRuntime()) {
    return { paired: false, token: "", portConflict: false };
  }
  return invoke<PairingInfo>("regenerate_pairing_token");
}

export async function installBrowserExtension(
  browser: BrowserExtensionTarget,
): Promise<ExtensionInstallResult> {
  if (!isTauriRuntime()) {
    return {
      dir: "",
      browser,
      launched: false,
      clipboardCopied: false,
      message: "请在 GhostTV 桌面客户端中使用一键安装浏览器插件。",
    };
  }
  return invoke<ExtensionInstallResult>("install_browser_extension", {
    browser,
  });
}

export function formatExtensionInstallError(
  err: unknown,
  locale: AppLocale = "zh-CN",
): string {
  const raw =
    typeof err === "string"
      ? err.trim()
      : err instanceof Error
        ? err.message.trim()
        : "";

  if (
    raw &&
    !INTERNAL_ERROR_PATTERN.test(raw) &&
    (locale === "en-US" || HAS_CJK_PATTERN.test(raw))
  ) {
    return raw;
  }
  return getMessages(locale).extensionInstallFallbackError;
}

export async function triggerStageAction(
  action: StageMediaAction,
): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("stage_media_action", { action });
}

export async function toggleFavorite(
  url: string,
  title?: string,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    return DEFAULT_APP_STATE;
  }
  return invoke<AppStateSnapshot>("toggle_favorite", { url, title });
}

export async function pinFavorite(url: string): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    return DEFAULT_APP_STATE;
  }
  return invoke<AppStateSnapshot>("pin_favorite", { url });
}

export async function renameFavorite(
  url: string,
  title: string,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    const cleaned = title.trim();
    if (!cleaned) {
      throw new Error(getMessages(previewState.locale).renameEmptyError);
    }
    previewState = {
      ...previewState,
      favorites: previewState.favorites.map((item) =>
        item.url === url ? { ...item, title: cleaned, customTitle: true } : item,
      ),
    };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("rename_favorite", { url, title });
}

export async function removeFavorite(url: string): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    return DEFAULT_APP_STATE;
  }
  return invoke<AppStateSnapshot>("remove_favorite", { url });
}

export async function removeHistoryItem(
  url: string,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    return DEFAULT_APP_STATE;
  }
  return invoke<AppStateSnapshot>("remove_history_item", { url });
}

export async function clearHistory(): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    return DEFAULT_APP_STATE;
  }
  return invoke<AppStateSnapshot>("clear_history");
}

export async function hideWindow(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("hide_window");
}

export async function cycleCorner(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("cycle_corner");
}

export async function setWindowSizePreset(
  preset: WindowSizePresetId,
): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("set_window_size_preset", { preset });
}

export async function checkForUpdates(): Promise<UpdateCheckInfo> {
  if (!isTauriRuntime()) {
    return {
      currentVersion: previewState.appVersion,
      latestVersion: previewState.appVersion,
      hasUpdate: false,
      releaseUrl: "https://github.com/SeasyecN/ghost-tv/releases/latest",
      publishedAt: null,
      notes: [],
    };
  }
  return invoke<UpdateCheckInfo>("check_for_updates");
}

export async function openReleasePage(url?: string): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("open_release_page", { url: url ?? null });
}

export async function setSleepTimer(
  minutes: number | null,
  action?: SleepTimerAction,
): Promise<AppStateSnapshot> {
  if (!isTauriRuntime()) {
    const nextAction = action ?? previewState.sleepTimerAction;
    const nextEndsAt =
      minutes === null
        ? action
          ? previewState.sleepTimerEndsAtMs
          : null
        : minutes <= 0
          ? null
          : Date.now() + minutes * 60_000;
    previewState = {
      ...previewState,
      sleepTimerAction: nextAction,
      sleepTimerEndsAtMs: nextEndsAt,
    };
    return { ...previewState };
  }
  return invoke<AppStateSnapshot>("set_sleep_timer", {
    minutes,
    action: action ?? null,
  });
}

export async function exportConfigBackup(): Promise<string> {
  if (!isTauriRuntime()) {
    return JSON.stringify(
      {
        format: "ghosttv-config-backup",
        schemaVersion: 1,
        appVersion: previewState.appVersion,
        exportedAt: Math.floor(Date.now() / 1000),
        config: {
          opacity: previewState.opacity,
          dodgeOpacity: previewState.dodgeOpacity,
          dodgePaddingPx: previewState.dodgePaddingPx,
          cursorDodge: previewState.cursorDodge,
          pureMode: previewState.pureMode,
          memorySaver: previewState.memorySaver,
          edgeSnap: previewState.edgeSnap,
          minimizeToTray: previewState.minimizeToTray,
          bossPauseMedia: previewState.bossPauseMedia,
          restoreGameFocus: previewState.restoreGameFocus,
          rememberClickThrough: previewState.rememberClickThrough,
          locale: previewState.locale,
          themeMode: previewState.themeMode,
          searchEngine: previewState.searchEngine,
          lastUrl: previewState.lastUrl,
          history: previewState.history,
          favorites: previewState.favorites,
          hotkeys: previewState.hotkeys,
        },
      },
      null,
      2,
    );
  }
  return invoke<string>("export_config_backup");
}

export async function importConfigBackup(
  rawJson: string,
  mode: BackupImportMode = "merge",
): Promise<ImportBackupResult> {
  if (!isTauriRuntime()) {
    const parsed = JSON.parse(rawJson) as {
      format?: string;
      schemaVersion?: number;
      config?: Partial<AppStateSnapshot>;
    };
    if (parsed.format !== "ghosttv-config-backup" || parsed.schemaVersion !== 1 || !parsed.config) {
      throw new Error(getMessages(previewState.locale).importBackupFailed);
    }
    previewState = {
      ...previewState,
      ...parsed.config,
      favorites:
        mode === "replace"
          ? (parsed.config.favorites ?? [])
          : [...previewState.favorites, ...(parsed.config.favorites ?? [])],
      history:
        mode === "replace"
          ? (parsed.config.history ?? [])
          : [...previewState.history, ...(parsed.config.history ?? [])],
    };
    return {
      snapshot: { ...previewState },
      favoritesCount: previewState.favorites.length,
      historyCount: previewState.history.length,
    };
  }
  return invoke<ImportBackupResult>("import_config_backup", {
    rawJson,
    mode,
  });
}

export async function fetchMonitors(): Promise<MonitorInfo[]> {
  if (!isTauriRuntime()) {
    return [
      {
        index: 0,
        label: "显示器 1 · 1920×1080（主屏）",
        width: 1920,
        height: 1080,
        scaleFactor: 1,
        isPrimary: true,
        isCurrent: true,
      },
    ];
  }
  return invoke<MonitorInfo[]>("get_monitors");
}

export async function moveToMonitor(index: number): Promise<MonitorInfo[]> {
  if (!isTauriRuntime()) {
    return fetchMonitors();
  }
  return invoke<MonitorInfo[]>("move_to_monitor", { index });
}

export async function resetWindowPosition(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("reset_position");
}

export async function quitApp(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("quit_app");
}

export async function startWindowDrag(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await getCurrentWindow().startDragging();
}

export async function subscribeAppState(
  onUpdate: (snapshot: AppStateSnapshot) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<AppStateSnapshot>(STATE_EVENT, (event) => {
    onUpdate(event.payload);
  });
}
