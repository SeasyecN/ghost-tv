import type { PointerEvent } from "react";
import type { ThemeMode } from "./types";

/**
 * Applies the selected theme mode onto `<html>` so CSS custom properties and
 * `color-scheme` stay synchronized with the Windows system theme or explicit override.
 */
export function applyDocumentTheme(mode: ThemeMode): void {
  if (typeof document === "undefined") {
    return;
  }
  const root = document.documentElement;
  if (root.dataset.theme !== mode) {
    root.dataset.theme = mode;
  }
}

/**
 * Zero-rerender pointer spotlight updater for frosted interactive surfaces.
 */
export function updateSpotlightVars(event: PointerEvent<HTMLElement>): void {
  const el = event.currentTarget;
  const rect = el.getBoundingClientRect();
  el.style.setProperty("--mx", `${Math.round(event.clientX - rect.left)}px`);
  el.style.setProperty("--my", `${Math.round(event.clientY - rect.top)}px`);
}
