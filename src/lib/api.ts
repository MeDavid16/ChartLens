import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AnalyzeResult, HistoryItem, Mode, ProviderConfig, Settings, Stage } from "./types";

export const api = {
  startCapture: () => invoke<void>("start_capture"),
  overlayImage: (i: number) => invoke<string>("overlay_image", { i }),
  finishCapture: (i: number, x: number, y: number, w: number, h: number) => invoke<void>("finish_capture", { i, x, y, w, h }),
  cancelCapture: () => invoke<void>("cancel_capture"),
  analyze: (imageB64: string, mode: Mode, ticker: string | null, allowUsd: number | null = null) =>
    invoke<AnalyzeResult>("analyze", { imageB64, mode, ticker, allowUsd }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings_cmd", { settings }),
  presets: () => invoke<[string, ProviderConfig][]>("get_presets"),
  setSecret: (name: string, value: string) => invoke<void>("set_secret", { name, value }),
  hasSecret: (name: string) => invoke<boolean>("has_secret", { name }),
  deleteSecret: (name: string) => invoke<void>("delete_secret", { name }),
  testProvider: (id: string) => invoke<string>("test_provider", { id }),
  spentToday: () => invoke<number>("spent_today"),
  historyList: () => invoke<HistoryItem[]>("history_list"),
  historyLoad: (id: string) => invoke<AnalyzeResult>("history_load", { id }),
  historyDelete: (id: string) => invoke<void>("history_delete", { id }),
  historyDeleteAll: () => invoke<void>("history_delete_all"),
  readClipboardImage: () => invoke<string | null>("read_clipboard_image"),
  setCompact: (on: boolean) => invoke<void>("set_compact", { on }),
  disclaimer: () => invoke<[string, string]>("disclaimer"),
};

export const onImageReady = (f: (dataUrl: string) => void): Promise<UnlistenFn> => listen<string>("image-ready", (e) => f(e.payload));
export const onProgress = (f: (s: Stage) => void): Promise<UnlistenFn> => listen<Stage>("analyze-progress", (e) => f(e.payload));

/** Tauri rejects with our CmdError object; normalise anything else to a message. */
export function errorOf(e: unknown): { kind: "message"; message: string } | { kind: "needs_consent"; message: string; label: string; est_usd: number } {
  if (e && typeof e === "object" && "kind" in e) return e as never;
  return { kind: "message", message: String(e) };
}

export function readFileAsDataUrl(f: File): Promise<string> {
  return new Promise((res, rej) => { const r = new FileReader(); r.onload = () => res(String(r.result)); r.onerror = () => rej(r.error); r.readAsDataURL(f); });
}
