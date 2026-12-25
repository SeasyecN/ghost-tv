import { useEffect, useState } from "react";
import { RefreshCw } from "lucide-react";
import {
  fetchMonitors,
  moveToMonitor,
  setAutostart,
  updateSettings,
} from "../../shared/tauri";
import type { AppStateSnapshot, MonitorInfo } from "../../shared/types";

interface OverlaySettingsPanelProps {
  state: AppStateSnapshot;
  onStateChange: (snapshot: AppStateSnapshot) => void;
  onNotice?: (message: string | null) => void;
}

export function OverlaySettingsPanel({
  state,
  onStateChange,
  onNotice,
}: OverlaySettingsPanelProps) {
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [movingMonitor, setMovingMonitor] = useState<number | null>(null);

  useEffect(() => {
    let active = true;
    void fetchMonitors()
      .then((list) => {
        if (active) {
          setMonitors(list);
        }
      })
      .catch(() => {
        if (active) {
          setMonitors([]);
        }
      });
    return () => {
      active = false;
    };
  }, []);

  function refreshMonitors() {
    onNotice?.(null);
    void fetchMonitors()
      .then(setMonitors)
      .catch(() => onNotice?.("获取显示器列表失败，请稍后重试。"));
  }

  function handleMoveMonitor(index: number) {
    onNotice?.(null);
    setMovingMonitor(index);
    void moveToMonitor(index)
      .then(setMonitors)
      .catch((err) => {
        onNotice?.(
          typeof err === "string"
            ? err
            : err instanceof Error
              ? err.message
              : "移动窗口到目标显示器失败。",
        );
      })
      .finally(() => setMovingMonitor(null));
  }
  return (
    <section className="panel">
      <div className="panel-heading">悬浮与幽灵躲避</div>

      <div className="slider-row">
        <div className="slider-top">
          <span>窗口透明度</span>
          <span className="slider-val">{Math.round(state.opacity * 100)}%</span>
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
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>光标靠近自动虚化躲避</span>
          <span className="control-sub">穿透模式下鼠标移入画面自动变极淡</span>
        </div>
        <button
          type="button"
          aria-label="切换光标自动躲避"
          className={`switch ${state.cursorDodge ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              cursorDodge: !state.cursorDodge,
            }).then(onStateChange)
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
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>解锁唤出鼠标，重锁回游戏</span>
          <span className="control-sub">
            FPS/3D 锁视角下，解锁穿透自动切出鼠标，重新锁定免 Alt+Tab 回到游戏
          </span>
        </div>
        <button
          type="button"
          aria-label="切换解锁唤出鼠标与重锁回游戏"
          className={`switch ${state.restoreGameFocus ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              restoreGameFocus: !state.restoreGameFocus,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>纯净小电视模式</span>
          <span className="control-sub">自动隐藏侧边栏与评论区，保留原生弹幕</span>
        </div>
        <button
          type="button"
          aria-label="切换纯净模式"
          className={`switch ${state.pureMode ? "on" : ""}`}
          onClick={() =>
            void updateSettings({ pureMode: !state.pureMode }).then(
              onStateChange,
            )
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>游戏省内存模式</span>
          <span className="control-sub">
            纯净模式下拦截隐藏推荐图与上报、开启低内存目标，小窗优先 720P 节省内存与显存
          </span>
        </div>
        <button
          type="button"
          aria-label="切换游戏省内存模式"
          className={`switch ${state.memorySaver ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              memorySaver: !state.memorySaver,
            }).then(onStateChange)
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
              onStateChange,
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
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>老板键联动暂停/恢复</span>
          <span className="control-sub">隐身时自动暂停视频，呼出时自动续播</span>
        </div>
        <button
          type="button"
          aria-label="切换老板键联动暂停与恢复"
          className={`switch ${state.bossPauseMedia ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              bossPauseMedia: !state.bossPauseMedia,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>开机自动启动</span>
          <span className="control-sub">
            写入当前用户启动项（HKCU Run，免管理员权限）
          </span>
        </div>
        <button
          type="button"
          aria-label="切换开机自动启动"
          className={`switch ${state.autostart ? "on" : ""}`}
          onClick={() => {
            onNotice?.(null);
            void setAutostart(!state.autostart)
              .then(onStateChange)
              .catch((err) => {
                onNotice?.(
                  typeof err === "string"
                    ? err
                    : err instanceof Error
                      ? err.message
                      : "更新开机自启设置失败，请稍后重试。",
                );
              });
          }}
        />
      </div>

      <div className="control-row">
        <div className="control-label">
          <span>启动时记住穿透锁定状态</span>
          <span className="control-sub">
            下次启动自动恢复退出前是否处于鼠标穿透锁定（可在托盘随时解锁）
          </span>
        </div>
        <button
          type="button"
          aria-label="切换启动时记住穿透锁定状态"
          className={`switch ${state.rememberClickThrough ? "on" : ""}`}
          onClick={() =>
            void updateSettings({
              rememberClickThrough: !state.rememberClickThrough,
            }).then(onStateChange)
          }
        />
      </div>

      <div className="monitor-switcher">
        <div className="monitor-switcher-header">
          <span>目标显示器</span>
          <button
            type="button"
            className="inline-link-btn"
            onClick={refreshMonitors}
          >
            <RefreshCw size={11} />
            刷新
          </button>
        </div>
        <div className="adapter-pills">
          {monitors.map((mon) => (
            <button
              type="button"
              key={`${mon.index}-${mon.width}x${mon.height}`}
              className={`adapter-pill ${mon.isCurrent ? "active" : ""}`}
              disabled={movingMonitor !== null}
              title={`将 GhostTV 移至${mon.label}居中`}
              onClick={() => handleMoveMonitor(mon.index)}
            >
              <span
                className="site-dot"
                style={{
                  backgroundColor: mon.isCurrent ? "#38bdf8" : "#64748b",
                }}
              />
              {mon.label}
            </button>
          ))}
        </div>
        {monitors.length <= 1 && (
          <span className="control-sub">
            当前仅检测到 1 台显示器，接入外接屏后可一键切换（托盘也支持「移至下一块屏幕」）。
          </span>
        )}
      </div>
    </section>
  );
}
