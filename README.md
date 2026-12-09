# ChartLens AI

Capture any financial chart on your screen and get an evidence-based technical read: a 0–100 score, a separate confidence rating, the bullish and bearish evidence, support and resistance levels, and what would invalidate the read. Every number shows where it came from: read from the chart, estimated, calculated, or external.

Personal edition, stage 1. Windows 11 and macOS (Apple Silicon).

## How it works

1. Press **Ctrl+Shift+C** (Cmd+Shift+C on Mac) anywhere and drag a box around a chart, or paste a screenshot, drop an image, or open a file.
2. An AI vision model describes what it sees: swings, levels, indicators printed on the chart, patterns. It reports observations only.
3. ChartLens scores those observations with fixed, tested rules. The AI never produces the score.
4. You get the report, an annotated chart you can toggle, and optional AI-written scenarios that are discarded if they contain any number not in the analysis.

**Which AI is used:** your own graphics card first (Ollama or LM Studio, free and private), then Gemini's free tier, then Claude only if you set a daily spending limit above $0 or approve a single paid call when asked.

## Install

Download the latest build from the repository's **Actions** tab (artifact `ChartLensAI-Windows` or `ChartLensAI-macOS`) or from **Releases**. See [docs/INSTALL.md](docs/INSTALL.md), then [docs/AI-SETUP.md](docs/AI-SETUP.md).

## Project layout

| Path | What it is |
|---|---|
| `crates/core` | All analysis logic, no GUI: types, tolerant AI-reply parser, image prep and capture geometry, axis mapping, scoring, confidence, report, AI clients, local-first provider chain with spend cap, storage, pipeline. |
| `src-tauri` | Desktop shell: hotkey, multi-monitor capture overlay, OS keyring, commands, `--bench`. |
| `src` | Svelte 5 + TypeScript interface. |
| `dev/preview` | Renders the main view in a browser with a sample report, for visual review. |
| `docs` | Design, plan, install, AI setup, limitations. |

## Develop

```bash
npm ci
cargo test -p chartlens-core      # engine tests
npm test && npm run check         # UI tests and type check
npx tauri dev                     # run the app (needs Rust, Node, and on Windows the VS C++ build tools)
```

GitHub Actions runs the tests on every push and builds the Windows installer, a portable .exe and a macOS .dmg. Tagging `v*` attaches them to a Release.

## Performance

Run `ChartLensAI.exe --bench` (or `"ChartLens AI.app/Contents/MacOS/ChartLensAI" --bench`). After ten idle seconds it writes `bench.json` with startup time, idle memory and screen-capture time, then quits. Installer sizes appear in each CI build summary. Measured results go in [docs/LIMITATIONS.md](docs/LIMITATIONS.md); none are claimed until measured.

## Disclaimer

ChartLens AI is an educational and informational financial analysis tool. It is not a financial advisor, investment adviser, broker, or fiduciary. Its analyses are generated using artificial intelligence, technical indicators, market data, and third-party information, which may be incomplete, delayed, inaccurate, or incorrectly interpreted. Nothing provided by this application constitutes personalized investment advice, a recommendation to buy or sell securities, or a guarantee of future performance. Technical analysis scores represent analytical assessments, not probabilities of investment success. Investing involves risk, including the potential loss of principal. Users are responsible for independently verifying information and making their own investment decisions.
