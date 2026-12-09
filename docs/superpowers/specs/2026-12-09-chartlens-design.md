# ChartLens AI — Design (personal edition, v1)

Date: 2026-12-09 · Owner: David Wu · Source requirements: `docs/original-spec.md`

## 1. Intent and why

David wants a fast desktop tool he uses daily: press a hotkey, box any financial
chart on screen (TradingView, Schwab, Fidelity, Webull, Yahoo, Thinkorswim…),
and get an honest, evidence-based technical read: bullish / bearish / neutral /
conflicting, with a transparent score, a separate confidence rating, and clear
provenance for every number. Market, macro and ticker news sit beside the chart
read but never override it.

This edition is **for David's personal use**. A commercial edition is a planned
later rebuild; v1 is built so most of it carries over (same stack), but
commercial concerns (data licensing for redistribution, installer signing,
Store listing, onboarding polish for strangers) are out of scope now.

## 2. Goals, non-goals, anti-goals

**Goals**
- Snipping-Tool-fast capture: global hotkey → frozen screen → drag a box → analysis starts.
- Also: clipboard paste, drag-and-drop, file open (PNG/JPEG/WebP), multi-monitor, high-DPI.
- Structured report per original spec §6, annotated overlay per §7, score/confidence per §5.
- Strict provenance: every value tagged **Visible / Estimated / Calculated / External / Unknown**, with timestamps.
- Works with no market-data keys (chart-only analysis) and degrades gracefully offline.
- Small and light; measured benchmarks reported, not claimed.

**Non-goals (v1)**
- Commercial data licensing, code signing, MSIX/Store packaging, auto-update.
- Unusual options activity, short interest, institutional flows (no reliable free source).
- Historical replay / scoring validation UI, alerts, watchlists (spec §17 → later phases).

**Anti-goals (failure even if it "works")**
- Any invented number: RSI, price, volume, headline, link, date.
- An LLM-produced score. The score must come from deterministic code.
- Presenting the score as a probability, or giving buy/sell instructions or price targets.
- News or macro silently changing the technical classification.
- API keys in plaintext files or logs; screenshots sent to a cloud model without a visible notice.
- Any trading/brokerage capability.

## 3. Constraints

- Windows 11 first; macOS where practical.
- Stack: **Tauri 2 + Svelte 5 + TypeScript** frontend, **Rust** backend (David chose this over a Python build reusing SnapTranslate).
- Free data tiers (verified 2026-12-09):
  - Massive (ex-Polygon) free: end-of-day bars, ~2 years history, 5 calls/min → daily/weekly charts only.
  - Finnhub free: 60 calls/min; quotes, company profile, company news, earnings calendar, recommendation trends. **US stock candles are NOT free** (premium since ~2025).
  - FRED: free key; yields (DGS10, DGS2), VIX (VIXCLS), dollar index (DTWEXBGS), WTI (DCOILWTICO), CPI/PPI/PCE/payrolls/GDP, release calendar.
  - SEC EDGAR: free, no key, requires a descriptive User-Agent.
  - Alpha Vantage free: 25 req/day — optional fallback only.
- Free quotes are delayed; the UI must say so.
- Vision AI costs money per call (David's own keys). Daily spend cap enforced locally.

## 4. Approaches considered

| Approach | Trade-off | Decision |
|---|---|---|
| A. Python + PyInstaller, reuse SnapTranslate capture code | Fastest to a working tool; ~40–60 MB exe, ~100–150 MB RAM; would be thrown away for the commercial rebuild | Not chosen |
| **B. Tauri 2 + Svelte + Rust** | Small/fast, carries into commercial edition; capture code written fresh; needs Rust/Node toolchain to build the exe | **Chosen by David** |
| C. Web page / artifact | Cannot take global-hotkey screenshots | Rejected |

## 5. Architecture

```
┌──────────── Svelte UI (WebView2) ─────────────┐
│ Main window · Compact mode · Capture overlay  │
│ Report · Annotation canvas · Settings         │
└──────────────┬────────────────────────────────┘
               │ Tauri commands / events (typed)
┌──────────────▼──────── Rust core ─────────────────────────────┐
│ capture/     xcap multi-monitor grab, crop, DPI mapping        │
│ ai/          Provider trait: Anthropic, OpenAI-compatible      │
│              (OpenAI, LM Studio, Ollama), Gemini               │
│ data/        Adapters: Massive, Finnhub, FRED, EDGAR, AlphaV   │
│              cache (SQLite), rate limiter, dedupe, retry       │
│ indicators/  deterministic SMA/EMA/RSI/MACD/BB/ATR/ADX/Stoch/  │
│              OBV/VWAP(daily)/Ichimoku from OHLCV               │
│ scoring/     deterministic engine, weights, confidence         │
│ secrets/     keyring (Windows Credential Manager / Keychain)   │
│ store/       SQLite history, settings, spend ledger            │
└───────────────────────────────────────────────────────────────┘
```

Key rule: **all network calls and all secrets live in Rust.** The WebView never
sees an API key. Logs pass through a redactor.

### 5.1 Capture
- Global shortcut (default `Ctrl+Shift+C`, configurable) via `tauri-plugin-global-shortcut`.
- On trigger: hide main window, grab every monitor with `xcap` (physical pixels), show one
  borderless always-on-top overlay window per monitor displaying the frozen image dimmed;
  drag-select, Esc cancels, Enter/mouse-up confirms. Selection maps logical→physical px per monitor scale.
- Other ingestion: Ctrl+V / Paste button (clipboard image), drag-and-drop, file picker.
- Optional always-on-top compact window; optional tray icon.

### 5.2 Analysis pipeline (per screenshot)
1. **Preflight (local):** size, blur estimate (variance of Laplacian), contrast → `image_quality` score.
2. **Vision extraction (LLM, 1 call):** model returns strict JSON (schema in
   `schemas/extraction.json`), *observations only*, each with `provenance`
   (`visible` | `estimated`) and `evidence` text + optional pixel box:
   ticker, price shown, timeframe, date range, chart type, scale, axes readable?,
   indicators visible (with read values only if printed on the chart), swing
   highs/lows sequence, levels (price if axis readable, else pixel y),
   candlestick/chart pattern *candidates* with clarity 0–1, volume behaviour, gaps.
   Unknown fields must be `null`, never guessed. Response validated; one retry on
   schema failure; then "Unexpected AI response" error state.
3. **Pixel→price mapping:** if ≥2 axis labels are read with positions, fit linear (or log
   if detected) mapping in code; levels get computed prices tagged *Estimated*.
4. **Verified data (optional):** if ticker known/confirmed AND timeframe is daily/weekly/monthly
   AND Massive key present → fetch bars, compute indicators in Rust, tag *Calculated*
   with data timestamp. Intraday charts: no calculated indicators in v1 (free tier has none) — stated in Limitations.
5. **Scoring (deterministic, §6).**
6. **Narrative (LLM, 1 call, text-only):** given the computed features + score JSON,
   writes executive summary, bull/base/bear scenarios, invalidation conditions.
   It may not introduce numbers absent from the input; a post-check rejects any
   number in the output not found in the input set (then falls back to a templated summary).
7. **Context (parallel, optional):** macro panel, ticker panel, news (§7).

Quick Scan = steps 1–2, 5, templated summary. Professional = all, news on.
Deep Research = Professional + weekly/monthly bars for multi-timeframe confirmation + more news.

### 5.3 Annotation
SVG layer over the screenshot (not burned in): S/R lines, trendlines, zones,
pattern outlines, candle markers. Solid = verified price, dashed = estimated.
Per-overlay toggles, original/annotated toggle, ≤35% opacity fills, labels outside the plot where possible.
Export renders a flattened PNG.

## 6. Scoring engine

Categories and default weights per original spec (trend 25, momentum 20, volume 15,
S/R 15, MA alignment 10, chart patterns 10, candles 5). Each category produces
`{ subscore 0–100, support 0–1, evidence[] }` from rules over the features; never from LLM free text.

- A category is **supported** if `support ≥ 0.4`. Unsupported categories are excluded and
  remaining weights renormalised.
- If supported weight < 40% of total, or trend is unsupported → **Insufficient Data** (no number shown).
- Confidence (0–100, shown as Low/Medium/High) = weighted mix of image quality, timeframe known,
  axis readable, history length (# candles visible), coverage (supported weight %),
  indicator agreement (spread of subscores), pattern clarity; minus conflict penalty.
- Bands per spec (85–100 Strongly bullish … 0–14 Strongly bearish). Always shown with:
  "A score of 80 is an assessment, not an 80% chance of rising."
- Weights user-editable in Settings (phase 4); engine is pure functions with unit tests.
- Timeframe rules: intraday screenshot → trend labelled "intraday/short-term"; never long-term.

## 7. Context intelligence

**Macro panel** (FRED + Finnhub ETF quotes SPY/QQQ/DIA/IWM, GLD for gold): latest values,
change, timestamp, delayed flag. Risk regime (Strongly risk-on … Strongly risk-off) from a
documented rule set (VIX level/trend, 10y–2y spread change, equity index trend vs 50-day, dollar trend),
with the reasons listed. Upcoming catalysts from FRED release dates + Finnhub earnings date.

**Ticker panel** (Finnhub + EDGAR): name, sector, delayed quote, % change, market cap, next earnings,
last EPS surprise, recommendation trends, recent 8-K/10-Q/Form 4 filings, company news.

**News**: items only from provider responses (headline, source, published time, URL are copied
from data, never generated). Dedupe by normalised URL + headline similarity. LLM classifies each
item (relevance, bullish/bearish/neutral/uncertain, magnitude, horizon, old-event flag) with
articles wrapped as untrusted data, no tools, JSON-only output, length-capped inputs.

**Composite**: technical 60 / macro 20 / news 20, renormalised if a part is missing; shown
separately from the technical classification, with disagreement callouts.

## 8. UI

Dark default + light. Main view: toolbar (Capture · Paste · Open · ticker field · mode · Analyze),
left = chart (original/annotated toggle, overlay toggles), right = gauge (score + label + icon/text,
not colour alone), confidence badge, bullish/bearish evidence lists, S/R table with provenance chips,
collapsible: macro, ticker/news, catalysts, full report, limitations. Disclaimer footer on every report.
Compact mode: classification, score, confidence, top reason, top risk. First-launch screen with full disclaimer
and a privacy notice (which providers receive the image).

## 9. Security & privacy
Keys in OS keyring only; settings JSON holds no secrets. Log redaction for keys/tokens/Authorization headers.
Cloud-mode banner: "This analysis sends the image to <provider>". Local-only toggle disables all
cloud AI and network data. History (images + reports) stored locally; "Delete all" in settings.
No telemetry. Read-only APIs only.

## 10. Quality
- Rust unit tests: indicators (against reference values), scoring, axis mapping, redaction, dedupe.
- TS unit tests (Vitest): UI state, schema validation.
- Integration: provider adapters against recorded fixtures; failure modes (401, 429, timeout, malformed).
- Pipeline tests with a mock AI provider returning canned extractions (hallucination / malformed cases).
- Benchmark set: synthetic charts rendered from real OHLCV with known labels (trend, levels) +
  screenshots David captures and labels; consistency = same image ×3 → score spread.
- Performance: installer size, idle RAM, cold start, capture-to-overlay latency, measured on David's PC.

## 11. Phases
1. **MVP:** capture (all ingestion paths), Anthropic + OpenAI-compatible providers, extraction,
   scoring, templated + LLM summary, annotation, settings/keyring, history, disclaimer, tests.
2. **Verified data:** Massive bars + Rust indicators + multi-timeframe (daily/weekly).
3. **Context:** macro panel + regime, ticker panel, news analysis, composite, catalysts.
4. **Extras:** export PDF/MD/TXT, copy, weights editor, compare, cost tracking UI, Gemini adapter, tray.

## 12. Decided by David
- Personal use first; commercial rebuild later.
- Option B stack (Tauri + Svelte + Rust).
- Free data providers acceptable.

- Builds via **GitHub Actions** in a private repo (proposed name `MeDavid16/ChartLens`): every push
  builds the Windows installer (NSIS .exe + portable .exe) and a macOS .dmg as downloadable artifacts;
  tagged pushes create a Release. Nothing to install on David's PC.
- David uses **intraday, daily and weekly/monthly** charts. Daily+ get verified indicators in phase 2;
  intraday relies on values visible on the chart (labelled Visible/Estimated) and says so in Limitations.

## 13. Builder's calls (Claude's, correctable)
- Default vision provider: Anthropic Claude (David already has a key from SnapTranslate); model name is a setting, not hardcoded.
- Default hotkey `Ctrl+Shift+C`; default daily spend cap $2.00, warning at 80%.
- Insufficient-Data threshold: supported weight < 40% or trend unsupported.
- Unsigned builds (Windows SmartScreen will warn on first run; acceptable for personal use).
- Benchmarks are measured on David's PC with a bundled `--bench` command; CI reports only installer size.

## 14. Left to the builder
Crate/library choices within the stack, file layout, exact rule thresholds (documented in code
and Settings), visual styling within §8, test tooling details.
