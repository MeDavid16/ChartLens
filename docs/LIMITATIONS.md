# Known limitations (stage 1)

## Not built yet (later stages)
- Verified price history and calculated indicators (stage 2). In stage 1 every indicator value comes from what is printed on the chart; nothing is computed from market data.
- Market and macro panel, ticker news, catalyst calendar, composite score (stage 3).
- Export to PDF/Markdown/text, copy report, custom scoring weights, side-by-side comparison, system tray, cost-history view (stage 4).

## Analysis
- Local models (especially the 8B model) can misread charts. The scoring rules, the "Insufficient data" result and the confidence rating limit the damage, but they cannot detect a confident misreading. Check the annotated chart: if the drawn levels don't sit on the chart's real levels, distrust the read.
- Prices for levels are estimated from the price-axis labels the AI reads. If those labels are misread, every estimated price is off. Estimated values are always marked ≈ and drawn dashed.
- Scoring thresholds are reasonable defaults, not statistically validated. The score is not a probability.
- Intraday charts are read as short-term only.

## Verification status
- Engine and UI logic are covered by automated tests (Linux CI).
- Not yet verified on real hardware: hotkey capture on each monitor (including scaled monitors), clipboard paste of real screenshots, Ollama on the RTX 5090, desktop-over-network, the Gemini fallback, and the macOS Screen Recording prompt. These are on the hand-test checklist.
- Installer size is measured by CI (well under the 30 MB target). Startup time and idle memory are not yet measured: run `--bench` on each machine and record the results here.

## Builds
- Unsigned: Windows SmartScreen and macOS Gatekeeper warn on first run (see INSTALL.md).
- macOS build is Apple Silicon only.

## Measured benchmarks
| Machine | Startup to window | Idle memory (app) | Capture time | Installer size |
|---|---|---|---|---|
| GitHub CI build (2026-12-09) | — | — | — | Windows download 6.4 MB (installer + portable .exe, zipped); macOS .dmg download 3.6 MB |
| _David's machines: run `--bench`_ | | | | |
