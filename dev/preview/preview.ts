// Renders the main view in a plain browser with a stubbed Tauri bridge, for visual review.
import { mount } from "svelte";
import "../../src/styles/theme.css";
import Main from "../../src/routes/Main.svelte";
import report from "./report.json";
import chart from "./chart.png?inline";

(window as any).__TAURI_INTERNALS__ = { invoke: async () => null, transformCallback: () => 0 };
const theme = new URLSearchParams(location.search).get("theme") ?? "dark";
document.documentElement.dataset.theme = theme;
const settings = { hotkey: "CommandOrControl+Shift+C", theme, mode: "professional", local_only: false, daily_cap_usd: 0, providers: [], first_launch_done: true, keep_history: true, compact_on_top: true };
const empty = new URLSearchParams(location.search).has("empty");
mount(Main, { target: document.getElementById("app")!, props: {
  settings: settings as any, disclaimer: report.disclaimer, caption: "This score is an analytical assessment, not a probability. A score of 80 does not mean an 80% chance the price will rise.",
  result: empty ? null : ({ report, image: chart } as any), onopen: () => {} } });
