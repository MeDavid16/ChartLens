# ChartLens AI — Stage 1 (MVP) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A working Windows/macOS desktop app that captures a chart (hotkey box, paste, drop, open), analyses it with a local-first AI chain, scores it deterministically, and shows an annotated, provenance-labelled report.

**Architecture:** Cargo workspace. `crates/core` is a pure Rust library (no Tauri, no GUI) holding every rule: types, image utilities, scoring, report assembly, AI clients, provider chain, storage, pipeline. `src-tauri` is a thin Tauri 2 shell (windows, hotkey, capture, keyring, commands). `src/` is a Svelte 5 + TypeScript UI. Everything testable runs headless on Linux CI; GitHub Actions builds Windows and macOS installers.

**Tech Stack:** Rust (stable), Tauri 2, Svelte 5, TypeScript, Vite, Vitest; crates: serde/serde_json, image, xcap, reqwest (rustls), tokio, rusqlite (bundled), keyring, base64, regex, thiserror, wiremock (dev); Tauri plugins: global-shortcut, clipboard-manager, dialog.

**Spec:** `docs/superpowers/specs/2026-12-09-chartlens-design.md` (requirements source: `docs/original-spec.md`)

## Global Constraints

- Never fabricate values: unknown → `None`/`null`, shown as "Unknown" in neutral gray.
- Every displayed value carries `Provenance`: `Visible | Estimated | Calculated | External | Unknown`.
- Score is computed only by `core::scoring`; no LLM output is ever parsed as a score.
- Bands: 85–100 Strongly bullish · 70–84 Bullish · 55–69 Moderately bullish · 45–54 Neutral or mixed · 30–44 Moderately bearish · 15–29 Bearish · 0–14 Strongly bearish.
- Default weights: trend 25, momentum 20, volume 15, support/resistance 15, MA alignment 10, chart patterns 10, candles 5.
- Insufficient Data when supported weight < 40% of total or trend unsupported.
- Score caption (verbatim): "This score is an analytical assessment, not a probability. A score of 80 does not mean an 80% chance the price will rise."
- Disclaimer text: verbatim from `docs/original-spec.md` §19, on every report and in Settings/first launch.
- AI order: Local (OpenAI-compatible: Ollama/LM Studio) → Gemini (free tier) → Claude (paid). Daily spend cap default **$0.00**; paid provider never called when today's spend + estimate > cap.
- Secrets only in OS keyring (`keyring` crate, service `ChartLensAI`); never in settings JSON, logs, or the WebView.
- No telemetry. No trading. All data calls read-only.
- Default hotkey `CommandOrControl+Shift+C`.
- Image normalised coordinates: all model-returned positions are fractions 0.0–1.0 of the image (x from left, y from top).

## Review Focus

1. Local model replies with prose around JSON, trailing commas, or wrong types (`"price": "$123.40"`, `"clarity": "high"`) → parse what is recoverable, null the rest, never crash (Task 2).
2. Desktop GPU asleep / Ollama not running → the chain moves on within the 3 s connect timeout instead of hanging on the 90 s request timeout (Task 9).
3. Secondary monitor at 150% scale positioned left of primary (negative coordinates) → the crop is exactly the boxed region (Task 3).
4. A 40×40 accidental snip or an 8K pasted image → tiny rejected with a clear message, huge downscaled before sending (Task 3).
5. Model claims values it cannot know (RSI 140, clarity 3.0, RSI "visible" while no RSI indicator is listed) → clamped or discarded and logged as a data-integrity note (Task 2).

---

### Task 1: Workspace scaffold and core types

**Files:**
- Create: `Cargo.toml` (workspace: `crates/core`, `src-tauri`), `crates/core/Cargo.toml`, `crates/core/src/lib.rs`, `crates/core/src/model.rs`
- Create: `package.json`, `vite.config.ts`, `tsconfig.json`, `svelte.config.js`, `index.html`, `src/main.ts`, `src/App.svelte` (placeholder text "ChartLens AI"), `.gitignore`
- Create: `src-tauri/` via `npm create tauri-app` equivalent (Tauri 2, identifier `com.davidwu.chartlens`, productName `ChartLens AI`)
- Test: `crates/core/src/model.rs` (`#[cfg(test)]`)

**Interfaces:**
- Produces (in `core::model`), all `Serialize + Deserialize + Clone + Debug`:
  - `enum Provenance { Visible, Estimated, Calculated, External, Unknown }`
  - `struct Obs<T> { value: T, provenance: Provenance, evidence: String }`
  - `enum Timeframe { M1, M5, M15, M30, H1, H4, D1, W1, MN1, Other(String) }` with `is_intraday(&self) -> bool`
  - `enum Bias { Bullish, Bearish, Neutral }`; `enum Direction { Up, Down, Sideways }`
  - `struct AxisLabel { value: f64, y: f64 }`
  - `struct IndicatorReading { name: String, params: Option<String>, value: Option<f64>, state: Option<String>, provenance: Provenance }`
  - `struct Swing { high: bool, x: f64, y: f64, price: Option<f64> }`
  - `struct LevelObs { support: bool, y: f64, price: Option<f64>, touches: u32, provenance: Provenance }`
  - `struct LineObs { x1: f64, y1: f64, x2: f64, y2: f64, label: String }`
  - `struct BoxN { x: f64, y: f64, w: f64, h: f64 }`
  - `struct PatternObs { name: String, bias: Bias, clarity: f64, bbox: Option<BoxN> }`
  - `struct VolumeObs { visible: bool, trend: Option<Direction>, confirms_price: Option<bool>, recent_spike: bool }`
  - `struct MomentumObs { accelerating: Option<bool>, divergence: Option<Bias> }`
  - `struct MaObs { stacked: Bias, price_above: Vec<u32>, price_below: Vec<u32> }`
  - `struct Extraction { ticker: Option<Obs<String>>, price_shown: Option<Obs<f64>>, timeframe: Option<Obs<Timeframe>>, date_range: Option<Obs<String>>, chart_type: Option<String>, log_scale: Option<bool>, axis_labels: Vec<AxisLabel>, indicators: Vec<IndicatorReading>, candles_visible: Option<u32>, last_price_y: Option<f64>, swings: Vec<Swing>, trend: Option<(Direction, f64)>, consolidation: Vec<BoxN>, gaps: Vec<BoxN>, levels: Vec<LevelObs>, trendlines: Vec<LineObs>, chart_patterns: Vec<PatternObs>, candle_patterns: Vec<PatternObs>, volume: Option<VolumeObs>, momentum: Option<MomentumObs>, ma: Option<MaObs>, notes: Vec<String> }` with `#[serde(default)]` on every field.

- [ ] **Step 1:** Write test `extraction_roundtrip_defaults`: `serde_json::from_str::<Extraction>("{}")` succeeds with all `None`/empty; a full sample JSON (fixture `crates/core/tests/fixtures/extraction_full.json`) round-trips equal.
- [ ] **Step 2:** Run `cargo test -p chartlens-core` → FAIL (types missing).
- [ ] **Step 3:** Implement the types above in `model.rs`; `Timeframe` deserialises from strings "1m","5m","15m","30m","1h","4h","1D","1W","1M" (case-insensitive, also "daily","weekly","monthly"), else `Other`.
- [ ] **Step 4:** Run `cargo test -p chartlens-core` → PASS; `npm install && npm run build` → succeeds.
- [ ] **Step 5:** Commit `feat: workspace scaffold and core types`.

### Task 2: Tolerant extraction parser and sanitiser

**Files:**
- Create: `crates/core/src/parse.rs`
- Test: `crates/core/src/parse.rs` tests + `crates/core/tests/fixtures/model_replies/*.txt`

**Interfaces:**
- Consumes: `Extraction` (Task 1).
- Produces: `fn parse_extraction(reply: &str) -> Result<(Extraction, Vec<String>), ParseError>` — returns sanitised extraction plus integrity notes. `enum ParseError { NoJson, Invalid(String) }`.

- [ ] **Step 1:** Write tests:
  - `prose_wrapped_json`: reply `"Sure! ```json\n{...}\n``` Hope this helps"` parses.
  - `trailing_commas_and_string_numbers`: `"price_shown":{"value":"$123.40",...}` → `123.40`; `"clarity":"high"` → pattern dropped + note containing `"clarity"`.
  - `clamps_out_of_range`: RSI reading `value: 140` → reading `value: None` + note; pattern `clarity: 3.0` → `1.0`; coordinates outside 0–1 → clamped.
  - `visible_indicator_value_requires_indicator_name`: an `IndicatorReading` with empty name is dropped.
  - `no_json_errors`: `"I cannot analyze this"` → `Err(ParseError::NoJson)`.
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Implement: locate first `{` … matching `}` (brace depth, string-aware); strip trailing commas with regex `,\s*([}\]])`; parse to `serde_json::Value`; walk known numeric fields coercing strings by stripping `$ , %` and parsing; unparseable → remove field + note; then `serde_json::from_value::<Extraction>`; then sanitise: RSI/Stoch values outside 0–100 → None, ADX outside 0–100 → None, clarity clamp 0–1, coordinates clamp 0–1, trend strength clamp 0–1, negative prices → None.
- [ ] **Step 4:** Run → PASS.
- [ ] **Step 5:** Commit `feat: tolerant extraction parser`.

### Task 3: Image utilities and capture geometry

**Files:**
- Create: `crates/core/src/imaging.rs`
- Test: in-module tests

**Interfaces:**
- Produces:
  - `struct Prepared { png: Vec<u8>, width: u32, height: u32, quality: ImageQuality }`
  - `struct ImageQuality { sharpness: f64, contrast: f64, score: f64 }` (each 0–1)
  - `fn prepare(bytes: &[u8]) -> Result<Prepared, ImageError>` — decode PNG/JPEG/WebP; reject if either side < 200 px (`ImageError::TooSmall{w,h}`, message "That selection is too small to analyse — box at least 200×200 pixels."); downscale so long side ≤ 1600 px (Lanczos3); compute quality on the downscaled image.
  - `struct MonitorGeom { x: i32, y: i32, width: u32, height: u32, scale: f64 }` (physical px origin and size)
  - `fn selection_to_physical(m: &MonitorGeom, css_x: f64, css_y: f64, css_w: f64, css_h: f64) -> (u32, u32, u32, u32)` — returns crop rect in that monitor's own image pixels (multiply by `scale`, round, clamp to monitor size).
  - `fn crop(img: &image::RgbaImage, rect: (u32,u32,u32,u32)) -> image::RgbaImage`

- [ ] **Step 1:** Write tests:
  - `rejects_tiny`: 40×40 PNG → `TooSmall`.
  - `downscales_8k`: 7680×4320 → long side 1600, aspect preserved ±1 px.
  - `quality_blur_lower_than_sharp`: checkerboard vs same image Gaussian-blurred σ=4 → sharp.sharpness > blurred.sharpness.
  - `selection_mixed_dpi_negative_origin`: monitor `{x:-2880,y:0,width:2880,height:1620,scale:1.5}`, CSS selection (100,200,400,300) → `(150,300,600,450)`.
  - `selection_clamped_to_monitor`.
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Implement. Sharpness = variance of Laplacian on grayscale normalised by 1000, clamped 1.0; contrast = stddev of luminance / 128 clamped; score = 0.6·sharpness + 0.4·contrast.
- [ ] **Step 4:** Run → PASS.
- [ ] **Step 5:** Commit `feat: image preparation and DPI-aware crop geometry`.

### Task 4: Axis mapping (pixel → price)

**Files:** Create `crates/core/src/axis.rs` (tests in-module)

**Interfaces:**
- Produces: `struct AxisMap { log: bool, a: f64, b: f64 }`; `fn fit(labels: &[AxisLabel], log_hint: Option<bool>) -> Option<AxisMap>`; `impl AxisMap { fn price_at(&self, y: f64) -> f64 }`; `fn fill_level_prices(ex: &mut Extraction, map: &AxisMap)` sets `price` and `provenance = Estimated` on levels/swings that have none; `last price` estimate via `last_price_y`.

- [ ] **Step 1:** Tests: `linear_fit_two_labels` (y 0.1→200, 0.9→100; price_at(0.5)=150); `log_fit` (y 0.1→1000, 0.9→10, log=true; price_at(0.5)≈100 ±0.5); `none_with_one_label`; `rejects_non_monotonic` (labels whose values increase downward → None); `fills_levels_as_estimated` (existing `Visible` prices untouched).
- [ ] **Step 2:** Run → FAIL. **Step 3:** Least-squares fit on (y, value) or (y, ln value). **Step 4:** PASS. **Step 5:** Commit `feat: axis mapping`.

### Task 5: Scoring engine

**Files:** Create `crates/core/src/scoring/mod.rs`, `crates/core/src/scoring/rules.rs` (tests in each)

**Interfaces:**
- Produces:
  - `enum Category { Trend, Momentum, Volume, SupportResistance, MaAlignment, ChartPatterns, Candles }`
  - `struct Weights(pub [(Category, f64); 7])` with `Default` = spec weights.
  - `struct CategoryScore { category: Category, subscore: f64, support: f64, evidence: Vec<Evidence> }`
  - `struct Evidence { text: String, bias: Bias, provenance: Provenance }`
  - `enum Classification { StronglyBullish, Bullish, ModeratelyBullish, Neutral, ModeratelyBearish, Bearish, StronglyBearish, InsufficientData }` with `fn from_score(s: u8) -> Self` and `fn label(&self) -> &'static str` (spec band names).
  - `struct ScoreResult { score: Option<u8>, classification: Classification, categories: Vec<CategoryScore>, supported_weight: f64 }`
  - `fn score(ex: &Extraction, price: Option<f64>, w: &Weights) -> ScoreResult`

Rules (each returns `CategoryScore`; "supported" = support ≥ 0.4):
- **Trend:** classify consecutive swing highs (HH/LH) and lows (HL/LL) from the last 4 of each; structure = (HH+HL−LH−LL)/(count); trend obs `(dir, s)` gives ±s. subscore = 50 + 50·mean(available components). support = min(1, swings/4) if swings ≥2, else 0.6 if trend obs, else 0.
- **Momentum:** RSI value v → 20 + 60·clamp((v−30)/40,0,1); MACD state "bullish"/"bearish" → 65/35; momentum.accelerating with trend dir → ±10; divergence Bullish/Bearish → ±20. Average components. support 1.0 if any indicator value/state, 0.5 if only momentum obs, else 0.
- **Volume:** unsupported if `volume` None or `!visible`. confirms_price=true → 50 ± 20 toward trend direction; false → 50 ∓ 15; spike adds ±5 toward trend. support 0.8 when confirms known, else 0.4.
- **Support/Resistance:** needs `last_price_y` and ≥1 level. Nearest support below / resistance above by y. Price above a resistance-tagged level by >1% of chart height → 75 (breakout); below a support by >1% → 25 (breakdown); within 15% of height above support → 60; within 15% below resistance → 40; else 50. support = min(1, levels·0.3).
- **MA alignment:** stacked Bullish/Bearish/Neutral → 80/20/50; adjust ±5 per extra MA price is above/below, clamp 0–100. support 0.8 if `ma` present.
- **Chart patterns / Candles:** consider only clarity ≥ 0.6; m = Σ(sign·clarity)/Σclarity; subscore = 50 + 40·m (patterns) or 50 + 30·m (candles); support = max clarity among considered, 0 if none.
- **Combine:** renormalise weights over supported; Insufficient if supported weight < 0.40 or trend unsupported; score = round(Σ w·subscore).

- [ ] **Step 1:** Tests: `classic_uptrend_scores_bullish` (fixture extraction with HH/HL ×3, RSI 62, MA stacked bullish, volume confirms → score in 70–84, Bullish); `downtrend_bearish` (mirror → 15–29); `no_trend_is_insufficient`; `missing_categories_renormalise_not_neutral` (only trend + momentum supported, both 80 → score 80, not pulled toward 50); `weak_patterns_ignored` (clarity 0.5 pattern changes nothing); `bands_exact` (14→StronglyBearish, 15→Bearish, 44, 45, 54, 55, 69, 70, 84, 85 boundaries).
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `feat: deterministic scoring engine`.

### Task 6: Confidence

**Files:** Create `crates/core/src/scoring/confidence.rs`

**Interfaces:** `struct Confidence { value: u8, level: ConfidenceLevel, reasons: Vec<String> }`; `enum ConfidenceLevel { Low, Medium, High }`; `fn confidence(ex: &Extraction, q: &ImageQuality, s: &ScoreResult) -> Confidence`.

Formula (0–100): 100 × (0.20·quality.score + 0.10·timeframe_known + 0.15·axis_readable(≥2 labels) + 0.15·min(1, candles_visible/60) + 0.20·supported_weight + 0.10·agreement + 0.10·pattern_clarity) − conflict_penalty. agreement = 1 − min(1, stdev(supported subscores)/30); pattern_clarity = max clarity of considered patterns, 0.5 if none; conflict_penalty = 10 if any supported subscore ≥ 65 and another ≤ 35. Level: ≥70 High, 40–69 Medium, <40 Low. Each sub-50% factor adds a reason string (e.g. "Timeframe not identified").

- [ ] **Step 1:** Tests `blurry_lowers_confidence`, `missing_timeframe_reason_present`, `conflict_penalty_applied`, `levels_thresholds`. **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `feat: confidence rating`.

### Task 7: Report assembly and narrative guard

**Files:** Create `crates/core/src/report.rs`, `crates/core/src/narrative.rs`, `crates/core/src/disclaimer.rs`

**Interfaces:**
- `disclaimer.rs`: `pub const DISCLAIMER: &str` (verbatim spec §19); `pub const SCORE_CAPTION: &str` (Global Constraints text).
- `report.rs`:
  - `struct LevelRow { kind: String /* "Support"|"Resistance" */, price: Option<f64>, y: f64, provenance: Provenance, touches: u32 }`
  - `struct Scenarios { bull: String, base: String, bear: String }`
  - `struct Report { id: String, created_at: String /* RFC3339 */, mode: Mode, provider: String, ticker: Option<Obs<String>>, timeframe: Option<Obs<Timeframe>>, price_shown: Option<Obs<f64>>, score: ScoreResult, confidence: Confidence, primary_trend: String, momentum: String, volume: String, patterns: Vec<PatternObs>, bullish: Vec<Evidence>, bearish: Vec<Evidence>, conflicts: Vec<String>, levels: Vec<LevelRow>, breakout_above: Option<f64>, breakdown_below: Option<f64>, invalidation: Vec<String>, limitations: Vec<String>, summary: String, scenarios: Scenarios, integrity_notes: Vec<String>, disclaimer: String, extraction: Extraction }`
  - `enum Mode { Quick, Professional, Deep }`
  - `fn assemble(ex: Extraction, notes: Vec<String>, q: &ImageQuality, mode: Mode, provider: &str) -> Report` — runs axis fill, score, confidence; builds text fields from templates; `limitations` always includes "Screenshot shows a historical period; it is not a live quote." and, for intraday timeframes, "Intraday chart: trend read is short-term only; indicators are those shown on the chart."; Insufficient → summary "Insufficient data for a reliable technical read." + reasons.
  - `primary_trend` for intraday timeframe must contain "intraday" and never "long-term".
- `narrative.rs`: `fn guard(llm_text: &str, allowed: &[f64]) -> Result<String, Vec<String>>` — every number in text (regex `-?\d[\d,]*\.?\d*`) must be within 0.5% of an allowed value, or be an integer 1–10, or a band boundary; returns offending tokens on failure. `fn allowed_numbers(r: &Report) -> Vec<f64>`.

- [ ] **Step 1:** Tests: `insufficient_report_has_no_score_and_reasons`; `intraday_trend_text_short_term`; `disclaimer_present_verbatim`; `guard_accepts_known_numbers` ("Support near 101.5" with 101.50 allowed); `guard_rejects_invented` ("RSI is 72" with no 72 → Err(["72"])); `breakout_from_nearest_resistance`.
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `feat: report assembly and narrative guard`.

### Task 8: AI prompts and provider clients

**Files:** Create `crates/core/src/ai/mod.rs`, `ai/prompts.rs`, `ai/openai_compat.rs`, `ai/gemini.rs`, `ai/anthropic.rs`; Test `crates/core/tests/ai_clients.rs` (wiremock)

**Interfaces:**
- `enum ProviderKind { Local, Gemini, Anthropic }`
- `struct ProviderConfig { id: String, kind: ProviderKind, label: String, endpoint: String, model: String, enabled: bool, paid: bool, usd_per_mtok_in: f64, usd_per_mtok_out: f64 }`
- `struct AiReply { text: String, input_tokens: u32, output_tokens: u32 }`
- `#[async_trait] trait AiProvider: Send + Sync { fn config(&self) -> &ProviderConfig; async fn vision(&self, system: &str, user: &str, png: &[u8]) -> Result<AiReply, AiError>; async fn text(&self, system: &str, user: &str) -> Result<AiReply, AiError>; }`
- `enum AiError { Unreachable(String), Timeout, Auth, RateLimited, Http(u16, String), BadResponse(String) }`
- `fn build(cfg: &ProviderConfig, api_key: Option<String>) -> Box<dyn AiProvider>`
- `prompts::EXTRACTION_SYSTEM: &str`, `prompts::extraction_user(manual_ticker: Option<&str>) -> String`, `prompts::NARRATIVE_SYSTEM`, `prompts::narrative_user(report_json: &str) -> String`.

Details: HTTP client with connect timeout 3 s, request timeout 90 s (local) / 60 s (cloud), temperature 0. OpenAI-compatible: `POST {endpoint}/chat/completions`, image as `data:image/png;base64,…` in `image_url`, `response_format: {"type":"json_object"}` for vision. Gemini: `POST {endpoint}/models/{model}:generateContent` with header `x-goog-api-key`, `inline_data`, `generationConfig.responseMimeType = "application/json"`. Anthropic: `POST {endpoint}/messages`, headers `x-api-key`, `anthropic-version: 2023-06-01`, base64 image block. Extraction prompt lists every `Extraction` field with types, the normalised-coordinate rule, and the rules "Report only what is visible. Use null when not visible. Mark provenance 'visible' only for values printed on the chart; otherwise 'estimated'. Do not compute indicators." Narrative prompt: "Use only numbers present in the input. No probabilities, no price targets, no buy/sell instructions."

- [ ] **Step 1:** Tests per client against wiremock: correct path/headers/body shape (assert JSON contains model and base64 prefix `iVBOR`), parses text + token usage; 401 → `Auth`; 429 → `RateLimited`; connection refused on unused port → `Unreachable` in < 4 s.
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `feat: AI provider clients`.

### Task 9: Provider chain, spend ledger, local-only

**Files:** Create `crates/core/src/ai/chain.rs`; Test in-module (mock providers)

**Interfaces:**
- Consumes: `AiProvider` (Task 8), `Store` spend methods (Task 11 — define the trait here: `trait SpendLedger { fn spent_today(&self) -> f64; fn record(&self, provider: &str, usd: f64); }`).
- Produces: `struct ChainPolicy { local_only: bool, daily_cap_usd: f64 }`; `struct ChainOutcome { reply: AiReply, provider_label: String, attempts: Vec<(String, String)> /* (label, error) */ }`; `enum ChainError { AllFailed(Vec<(String,String)>), NeedsPaidConsent { label: String, est_usd: f64 } }`; `async fn run_vision(providers: &[Box<dyn AiProvider>], policy: &ChainPolicy, ledger: &dyn SpendLedger, system: &str, user: &str, png: &[u8], validate: impl Fn(&str) -> bool) -> Result<ChainOutcome, ChainError>` and `run_text` equivalent.

Rules: iterate enabled providers in order; `local_only` skips non-Local; a reply failing `validate` counts as failure and moves on; paid provider: estimate = (1500 in + 2000 out tokens) × prices; if `spent_today + est > cap` → skip and, if nothing later succeeds, return `NeedsPaidConsent`; after a paid success record actual cost from token usage.

- [ ] **Step 1:** Tests: `falls_through_unreachable_local_to_gemini`; `invalid_json_moves_to_next`; `local_only_never_calls_cloud`; `zero_cap_returns_needs_consent_not_call` (mock Anthropic call counter stays 0); `records_paid_spend`.
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `feat: local-first provider chain with spend cap`.

### Task 10: Redaction and secrets abstraction

**Files:** Create `crates/core/src/redact.rs`, `crates/core/src/secrets.rs`

**Interfaces:** `fn redact(s: &str) -> String` (masks `sk-…`, `sk-ant-…`, `AIza…`, `Bearer …`, `x-api-key: …`, `key=…` query params → `***`); `trait SecretStore: Send + Sync { fn get(&self, name: &str) -> Option<String>; fn set(&self, name: &str, value: &str) -> Result<(), String>; fn delete(&self, name: &str) -> Result<(), String>; }`; `struct MemorySecrets` (tests); keyring impl lives in `src-tauri` (Task 13).

- [ ] **Step 1:** Tests `redacts_known_key_shapes`, `leaves_normal_text`. **Step 2–4:** FAIL → implement → PASS. **Step 5:** Commit `feat: log redaction and secret store trait`.

### Task 11: Local storage (settings, history, spend)

**Files:** Create `crates/core/src/store.rs`, `crates/core/src/settings.rs`

**Interfaces:**
- `struct Settings { hotkey: String, theme: String /* "dark"|"light" */, mode: Mode, local_only: bool, daily_cap_usd: f64, providers: Vec<ProviderConfig>, first_launch_done: bool, keep_history: bool, compact_on_top: bool }` with `Default` = providers `[Local "Ollama (this PC)" http://localhost:11434/v1 model "qwen2.5vl:7b", Gemini https://generativelanguage.googleapis.com/v1beta model "gemini-3.7-flash" (paid=false), Anthropic https://api.anthropic.com/v1 model "claude-sonnet-5-5" (paid=true, enabled=false)]`, cap 0.0, hotkey `CommandOrControl+Shift+C`. Model tags are verified in Task 17 Step 1 and these defaults updated if needed.
- `fn presets() -> Vec<(&'static str, ProviderConfig)>`: "RTX 5090 (32 GB)", "12–16 GB GPU / Mac M4", "Use my desktop over the network" (endpoint `http://<host>:11434/v1`, host entered by user).
- `struct Store` over SQLite file `{app_data}/chartlens.db`: `fn open(path) -> Result<Store>`, `fn save_report(&self, r: &Report, png: &[u8])`, `fn list(&self, limit: u32) -> Vec<HistoryItem { id, created_at, ticker, classification, score }>`, `fn load(&self, id) -> Option<(Report, Vec<u8>)>`, `fn delete(&self, id)`, `fn delete_all(&self)`; implements `SpendLedger` (day = local date).
- Settings JSON at `{app_data}/settings.json`, `fn load_settings(dir) -> Settings`, `fn save_settings(dir, &Settings)`; test asserts the file never contains the substring "key" values (no secret fields exist on the struct).

- [ ] **Step 1:** Tests `history_roundtrip`, `delete_all_empties`, `spend_resets_by_day`, `settings_default_cap_zero`. **Step 2–4.** **Step 5:** Commit `feat: settings, history and spend storage`.

### Task 12: Analysis pipeline and self-test

**Files:** Create `crates/core/src/pipeline.rs`, `crates/core/tests/pipeline.rs`, fixtures `crates/core/tests/fixtures/charts/*.png` (generated by `crates/core/examples/gen_fixtures.rs`: synthetic candlestick charts — uptrend, downtrend, sideways, tiny, blurred — drawn with `image` + known axis labels)

**Interfaces:**
- `struct AnalyzeRequest { image: Vec<u8>, mode: Mode, manual_ticker: Option<String> }`
- `enum Stage { Preparing, Reading, Scoring, Writing, Done }`
- `async fn analyze(req: AnalyzeRequest, providers: &[Box<dyn AiProvider>], policy: &ChainPolicy, ledger: &dyn SpendLedger, progress: impl Fn(Stage)) -> Result<Report, PipelineError>`
- `enum PipelineError { Image(ImageError), Ai(ChainError), Unreadable }`

Flow: prepare → chain vision with `validate = |t| parse_extraction(t).is_ok()` → parse → a manual ticker replaces the detected one with provenance `External`, evidence "entered by user" → assemble → if mode ≠ Quick: chain text narrative → `guard` → on Ok replace summary + scenarios (narrative JSON `{summary,bull,base,bear}`), on Err keep templates and add integrity note "AI summary discarded: contained numbers not in the analysis".

- [ ] **Step 1:** Tests with a mock provider returning canned replies: `uptrend_fixture_bullish_end_to_end`; `garbage_reply_then_fallback`; `hallucinated_narrative_discarded`; `tiny_image_error`; `quick_mode_skips_narrative` (text call count 0).
- [ ] **Step 2–4.** **Step 5:** Commit `feat: analysis pipeline`.

### Task 13: Tauri shell — commands, keyring, capture, ingestion

**Files:** Create/modify `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/capture.rs`, `src-tauri/src/keyring_store.rs`, `src-tauri/src/state.rs`

**Interfaces (Tauri commands, camelCase in TS):**
- `start_capture() -> ()` — hide main window, grab all monitors via `xcap` into `AppState.frozen: Vec<(MonitorGeom, RgbaImage)>`, open one window per monitor labelled `overlay-{i}` (decorations false, always on top, skip taskbar, position/size = monitor), loading route `#/overlay?i={i}`.
- `overlay_image(i: usize) -> String` — data URL of frozen monitor `i` (PNG).
- `finish_capture(i: usize, x: f64, y: f64, w: f64, h: f64) -> ()` — crop via `selection_to_physical`, close overlays, show main window, emit `image-ready` with base64 PNG. `cancel_capture()` closes overlays and re-shows main.
- `analyze(image_b64: String, mode: String, ticker: Option<String>) -> Report` — emits `analyze-progress` events with `Stage`.
- `get_settings() -> Settings`, `save_settings(s: Settings)`, `set_secret(name, value)`, `has_secret(name) -> bool`, `delete_secret(name)`, `test_provider(id) -> Result<String,String>` (sends tiny text prompt), `history_list`, `history_load`, `history_delete`, `history_delete_all`, `read_clipboard_image() -> Option<String>`, `set_compact(on: bool)`.
- Global shortcut registered from settings at startup and on `save_settings`.
- `keyring_store.rs`: `KeyringSecrets` implements `core::secrets::SecretStore` with service `ChartLensAI`.
- Logging: `tracing` to `{app_data}/logs/chartlens.log`, every line through `redact`.

- [ ] **Step 1:** `cargo check -p chartlens-app` (Linux with webkit2gtk dev libs) → FAIL before code exists.
- [ ] **Step 2:** Implement commands and capture.
- [ ] **Step 3:** `cargo check` and `cargo clippy -- -D warnings` → PASS. Manual capture verification happens in Task 17 on David's PC.
- [ ] **Step 4:** Commit `feat: tauri shell with capture, keyring and commands`.

### Task 14: UI — main analysis view

**Files:** Create `src/lib/types.ts` (mirrors Report/Settings), `src/lib/api.ts`, `src/lib/format.ts`, `src/lib/overlay.ts`, `src/components/Toolbar.svelte`, `ChartView.svelte`, `ScoreGauge.svelte`, `ConfidenceBadge.svelte`, `EvidenceList.svelte`, `LevelsTable.svelte`, `ReportDetails.svelte`, `ProvenanceChip.svelte`, `Disclaimer.svelte`, `src/styles/theme.css`; Test `src/lib/*.test.ts`

**Interfaces:**
- `format.ts`: `classificationStyle(c: Classification): { color: string; icon: "▲▲"|"▲"|"△"|"■"|"▽"|"▼"|"▼▼"|"?"; label: string }` (green bullish, red bearish, amber neutral, gray insufficient — icon always shown so colour is never the only cue); `formatPrice(v: number|null, prov: Provenance): string` ("≈" prefix for Estimated, "Unknown" for null).
- `overlay.ts`: `levelLine(l: LevelRow): { y: number; dashed: boolean; label: string }` (dashed when provenance ≠ Visible/Calculated); `type OverlayToggles = { levels: boolean; trendlines: boolean; patterns: boolean; zones: boolean; candles: boolean }`.
- Layout per design §8: toolbar (Capture · Paste · Open · ticker input · mode select · Analyze), left ChartView (original/annotated toggle, overlay toggles; SVG overlay `viewBox="0 0 1 1" preserveAspectRatio="none"`, fills ≤ 0.35 opacity), right gauge + caption + confidence + evidence + levels table; collapsible details; Disclaimer footer. Drag-and-drop and Ctrl+V on the window; progress stages shown while analysing; `NeedsPaidConsent` shows a dialog "Local and free AI were unavailable. Use Claude for about $X.XX?" (Yes raises today's allowance by that estimate once).

- [ ] **Step 1:** Vitest tests: `classificationStyle_all_have_icons`, `estimated_price_prefixed`, `null_price_unknown`, `estimated_levels_dashed`.
- [ ] **Step 2:** FAIL. **Step 3:** Implement components. **Step 4:** `npm test` PASS; `npm run build` PASS.
- [ ] **Step 5:** Commit `feat: main analysis UI`.

### Task 15: UI — capture overlay, settings, first launch, compact, history

**Files:** Create `src/routes/Overlay.svelte`, `src/components/Settings.svelte`, `FirstLaunch.svelte`, `CompactView.svelte`, `History.svelte`; modify `src/App.svelte` (hash routing: `#/overlay` vs main)

Behaviour:
- Overlay: full-window frozen image, 45% dark veil, clear rectangle under drag, size readout, Esc → `cancel_capture`, mouse-up with w,h ≥ 8 → `finish_capture`.
- Settings: provider list (reorder up/down, enable, endpoint, model, presets dropdown, "Test" button, key field writing via `set_secret` and showing only "Key saved ✓"), local-only switch, daily cap, hotkey field, theme, mode, history keep/delete-all, full disclaimer, privacy text "Cloud providers receive the chart image. Gemini's free tier may use it to improve Google's products."
- First launch: disclaimer + privacy + "Set up local AI" checklist (install Ollama, `ollama pull <model>`, Test) → sets `first_launch_done`.
- Compact: classification, score, confidence, top bullish reason, top bearish risk; toggles always-on-top.
- History: list with ticker/classification/score/time; open; delete; delete all.

- [ ] **Step 1:** Vitest test for `src/lib/selection.ts`: `normaliseDrag(x0,y0,x1,y1)` returns positive w/h for drags in any direction.
- [ ] **Step 2–4:** FAIL → implement → PASS, `npm run build` PASS.
- [ ] **Step 5:** Commit `feat: overlay, settings, first launch, compact mode, history`.

### Task 16: CI, repository, documentation

**Files:** Create `.github/workflows/ci.yml`, `README.md`, `docs/INSTALL.md`, `docs/AI-SETUP.md`, `docs/LIMITATIONS.md`, `THIRD_PARTY_NOTICES.md`, `src-tauri/src/bench.rs` (`--bench` flag)

- CI jobs: `test` (ubuntu: `cargo test --workspace --exclude chartlens-app`, `npm ci && npm test && npm run build`); `build` matrix windows-latest + macos-latest (`tauri-apps/tauri-action`, uploads NSIS installer, portable exe, .dmg as artifacts; on tag `v*` creates a Release); report installer sizes in job summary.
- `--bench` prints JSON: cold start ms (process start → window ready), idle RSS MB after 10 s, capture-to-overlay ms (simulated), and writes `bench.json` next to the exe.
- AI-SETUP: per-machine steps for 5090 desktop, 4080 laptop, Mac mini M4, GPU-less laptops (network endpoint; Ollama `OLLAMA_HOST=0.0.0.0` and firewall note), Gemini free key, optional Claude key.
- THIRD_PARTY_NOTICES generated from `cargo metadata` + `npm ls --json` licenses (script `scripts/licenses.mjs`).
- Repo: private `MeDavid16/ChartLens` (create with `gh repo create --private` if David's GitHub auth is available here; otherwise David creates it and adds access).

- [ ] **Step 1:** Push; CI `test` job → green; `build` job → artifacts present for Windows and macOS.
- [ ] **Step 2:** Commit `chore: CI, docs, bench`.

### Task 17: Verification and handoff

- [ ] **Step 1:** Verify current model tags (Ollama library / LM Studio / Gemini model list) by web search; update `Settings::default` and presets; rerun tests.
- [ ] **Step 2:** Full local run: `cargo test --workspace --exclude chartlens-app`, `npm test`, `npm run build` — all pass; record counts.
- [ ] **Step 3:** CI green on final commit; download artifacts.
- [ ] **Step 4:** Hand David a test checklist for his PC: hotkey capture on each monitor (incl. scaled one), paste, drop, open; Ollama on the 5090; desktop-over-network from a GPU-less laptop; Gemini fallback with Ollama stopped; zero-cap consent dialog; `--bench` output.
- [ ] **Step 5:** Update `docs/LIMITATIONS.md` with anything unverified; commit `docs: stage 1 verification`.
