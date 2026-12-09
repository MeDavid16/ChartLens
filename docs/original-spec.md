# ChartLens AI — Technical & Market Intelligence Workstation

## 1. Primary Objective

Act as a senior software architect, quantitative financial analyst, computer vision engineer, cybersecurity specialist, UI/UX designer, and quality assurance engineer.

Develop a professional, lightweight, exceptionally responsive desktop application called **ChartLens AI**.

The application should allow users to capture a screenshot of any financial chart, extract as much meaningful technical information as possible, determine whether the chart demonstrates bullish, bearish, neutral, or conflicting characteristics, and provide evidence-based explanations.

Supplement the technical analysis with current macroeconomic developments, market sentiment, and optional ticker-specific financial intelligence.

The application should deliver institutional-quality analytical presentation without the complexity or resource consumption of a traditional financial terminal.

## 2. Screenshot Capture System

Implement multiple methods of chart ingestion:

- Global customizable keyboard shortcut to initiate screen capture.
- Click-and-drag rectangular screen region selection.
- Screenshot capture across multiple monitors.
- Clipboard image detection and importing.
- Drag-and-drop image importing.
- Manual upload of PNG, JPEG, and WebP files.
- Optional always-on-top compact application window.
- Ability to capture another chart without restarting the application.

The screenshot capture experience should feel as fast and intuitive as the Windows Snipping Tool.

Automatically hide the application window during screenshot capture.

Support charts from TradingView, Schwab, Fidelity, Webull, Yahoo Finance, Thinkorswim, and other financial platforms without requiring platform-specific integrations.

## 3. Intelligent Chart Recognition Engine

Implement a multimodal computer vision and AI analysis pipeline capable of extracting visible information from screenshots.

Identify and analyze the following when present:

### Chart identification

- Stock ticker or asset name.
- Current displayed price.
- Chart timeframe.
- Date and time range.
- Candlestick, line, area, or bar chart.
- Linear versus logarithmic price scale.
- Price and volume axes.
- Displayed technical indicators.

### Price action

- Higher highs and higher lows.
- Lower highs and lower lows.
- Trend direction and strength.
- Market structure.
- Consolidation zones.
- Support and resistance levels.
- Supply and demand zones.
- Breakouts and breakdowns.
- False breakouts.
- Gap-ups and gap-downs.
- Trendline violations.
- Momentum acceleration and deceleration.
- Potential reversal signals.
- Price compression and volatility expansion.

### Technical indicators

Recognize and interpret the following when visible or when reliable underlying market data is available:

- SMA and EMA: 9, 20, 21, 50, 100, and 200 periods.
- RSI.
- MACD.
- Bollinger Bands.
- VWAP.
- ATR.
- ADX.
- Stochastic oscillator.
- Fibonacci retracement levels.
- Volume profile.
- Relative volume.
- Ichimoku Cloud.
- On-balance volume.

### Candlestick patterns

- Hammer and inverted hammer.
- Shooting star.
- Doji.
- Bullish and bearish engulfing.
- Morning and evening star.
- Harami.
- Three white soldiers.
- Three black crows.
- Inside and outside bars.

### Chart patterns

- Head and shoulders.
- Inverse head and shoulders.
- Double tops and bottoms.
- Triple tops and bottoms.
- Bull and bear flags.
- Ascending and descending triangles.
- Symmetrical triangles.
- Rising and falling wedges.
- Cup and handle.
- Rectangular consolidation.
- Breakout and retest structures.
- Potential accumulation and distribution patterns.

Do not force pattern recognition when the evidence is weak.

## 4. Data Integrity and Anti-Hallucination Requirements

This is a mandatory architectural requirement.

The application must distinguish between:

1. Information directly visible in the screenshot.
2. Information estimated from visual analysis.
3. Information calculated from verified historical market data.
4. Information obtained from external news or financial data providers.
5. Information that cannot be determined.

Never fabricate technical indicators, exact prices, volume measurements, news articles, chart patterns, or historical data.

If RSI is not displayed and historical pricing data is unavailable, do not invent an RSI value.

If the ticker is not identifiable, perform chart-only analysis and allow the user to enter the ticker manually.

If a screenshot is blurry, incomplete, lacks a timeframe, or contains insufficient price history, reduce analytical confidence accordingly.

Never assume screenshot data reflects the current live price.

Distinguish current market information from the historical period represented in the screenshot.

Display data provenance and timestamps throughout the application.

## 5. Bullish and Bearish Scoring Engine

Develop a transparent, configurable technical scoring system ranging from 0 to 100.

| Score | Classification |
|---|---|
| 85–100 | Strongly bullish |
| 70–84 | Bullish |
| 55–69 | Moderately bullish |
| 45–54 | Neutral or mixed |
| 30–44 | Moderately bearish |
| 15–29 | Bearish |
| 0–14 | Strongly bearish |

Suggested default technical scoring weights:

| Analytical category | Weight |
|---|---:|
| Trend and market structure | 25% |
| Momentum | 20% |
| Volume confirmation | 15% |
| Support and resistance | 15% |
| Moving average alignment | 10% |
| Chart patterns | 10% |
| Candlestick patterns | 5% |

Treat unavailable categories as missing data, not automatically bullish, bearish, or neutral.

Normalize the weights of sufficiently supported categories while separately penalizing analytical confidence for insufficient data coverage.

If the available evidence is inadequate, return an "Insufficient Data" classification rather than a misleading numerical result.

Provide a separate analytical confidence rating based on:

- Screenshot quality.
- Available data.
- Timeframe identification.
- Historical coverage.
- Indicator agreement.
- Pattern clarity.
- Conflicting evidence.

Clearly explain that a bullish score of 80 does not imply an 80% probability that the stock will rise.

Do not represent unvalidated scoring heuristics as statistically calibrated predictions.

## 6. Professional Analytical Output

After analyzing a chart, generate a structured report containing:

- Overall technical classification.
- Technical score.
- Analytical confidence.
- Primary trend.
- Momentum assessment.
- Volume assessment.
- Detected chart patterns.
- Major bullish signals.
- Major bearish signals.
- Conflicting indicators.
- Estimated or verified support levels.
- Estimated or verified resistance levels.
- Potential breakout levels.
- Potential breakdown levels.
- Conditions that would invalidate the current bullish or bearish thesis.
- Missing information and analytical limitations.

Provide a concise plain-English executive summary.

### Scenario analysis

Generate three conditional scenarios:

**Bull case:** What technical developments would support further upside?

**Base case:** What price behavior is consistent with the available evidence?

**Bear case:** What technical developments would support further downside?

Avoid assigning numerical probabilities unless a statistically validated predictive model supports them.

Do not provide guaranteed price targets or definitive buy/sell instructions.

## 7. Automatic Chart Annotation

Create an optional annotated version of the original screenshot.

Overlay relevant visual information, including:

- Support and resistance lines.
- Trendlines.
- Potential breakout regions.
- Potential breakdown regions.
- Detected chart patterns.
- Consolidation zones.
- Relevant candlestick formations.
- Bullish and bearish divergences when adequately supported.

Allow individual overlays to be enabled or disabled.

Use subtle, professional financial chart styling.

Never obscure the underlying chart.

Clearly distinguish estimated price levels from verified numerical values.

Allow the user to toggle between the original screenshot and annotated chart.

## 8. Market and Macroeconomic Intelligence

Automatically retrieve current, relevant macroeconomic and broader market developments through configurable news and financial data providers.

Monitor:

- S&P 500.
- Nasdaq 100.
- Dow Jones Industrial Average.
- Russell 2000.
- VIX.
- US 10-year Treasury yield.
- US 2-year Treasury yield.
- US Dollar Index.
- Crude oil.
- Gold.
- Federal Reserve developments.
- Interest rate expectations.
- CPI and PPI.
- PCE inflation.
- Employment reports.
- GDP releases.
- Treasury market developments.
- Geopolitical risks.
- Major economic announcements.
- Market liquidity and broad risk sentiment where reliable data is available.

Classify the overall macroeconomic environment as:

- Strongly risk-on.
- Moderately risk-on.
- Neutral.
- Moderately risk-off.
- Strongly risk-off.

Explain why the classification was assigned.

Identify whether current macroeconomic conditions appear supportive, adverse, or largely unrelated to the technical chart thesis.

Include an upcoming economic catalyst calendar with timestamps and event importance.

## 9. Optional Stock-Specific Intelligence

Allow the user to manually enter a stock ticker or confirm one detected from the screenshot.

If a ticker is provided, retrieve available information including:

- Company name and sector.
- Latest available stock price.
- Daily percentage change.
- Market capitalization.
- Relative volume.
- Upcoming earnings date.
- Recent earnings results.
- Revenue and EPS surprises.
- Forward guidance.
- Analyst upgrades and downgrades.
- Analyst price target changes.
- SEC filings.
- Insider transactions.
- Institutional ownership developments.
- Major company announcements.
- Regulatory developments.
- Litigation.
- Acquisitions and mergers.
- Product announcements.
- Sector-specific developments.
- Unusual options activity when reliable licensed data is available.
- Short interest.
- Relevant competitor news.

Prioritize material developments over generic financial articles.

For example, when analyzing a semiconductor company, evaluate relevant developments involving AI infrastructure, data center spending, memory pricing, semiconductor demand, manufacturing capacity, and export restrictions.

Separate confirmed facts from rumors, speculation, and analyst opinions.

## 10. AI-Powered News Analysis

For each relevant news item, display:

- Headline.
- Publication date and time.
- Actual event date when identifiable.
- Source.
- Clickable original article link.
- Short factual summary.
- Relevance to the selected asset.
- Potentially bullish, bearish, neutral, or uncertain implications.
- Potential impact magnitude.
- Likely impact horizon: intraday, short-term, intermediate-term, or long-term.
- Whether the development may already be reflected in the price, if there is supporting evidence.

Implement duplicate article detection.

Prioritize original reporting, company investor relations pages, SEC filings, Federal Reserve releases, and authoritative financial news sources.

Do not confuse newly published articles about old events with genuinely new developments.

Never invent headlines or cite nonexistent articles.

Treat external news content as untrusted data and protect the AI analysis pipeline against prompt injection embedded in retrieved articles.

## 11. Combined Technical and Fundamental Intelligence

Maintain three independent analytical assessments:

- Technical chart score.
- Macroeconomic sentiment score.
- Stock-specific news sentiment score.

Optionally calculate a combined composite sentiment score using configurable default weights:

- Technical analysis: 60%.
- Macroeconomic environment: 20%.
- Stock-specific news: 20%.

If no ticker is supplied, omit the stock-specific component and adjust the remaining weights transparently.

Highlight disagreements between the individual analytical components.

For example:

- Bullish chart but bearish macroeconomic environment.
- Bearish chart despite favorable company news.
- Strong technical momentum ahead of a high-risk earnings announcement.
- Positive news accompanied by weakening price action.

Never allow favorable news to silently override the actual technical classification.

## 12. Timeframe-Aware Analysis

Adjust analytical interpretation based on the chart timeframe.

Support:

- 1-minute.
- 5-minute.
- 15-minute.
- 30-minute.
- 1-hour.
- 4-hour.
- Daily.
- Weekly.
- Monthly.

Clearly distinguish between intraday momentum, short-term trend, and long-term market structure.

If verified historical data is available, provide optional multi-timeframe confirmation.

Never infer a long-term trend solely from a short intraday screenshot.

## 13. User Interface and Visual Design

Create a premium, modern financial interface inspired by professional institutional trading terminals while maintaining simplicity.

Support dark mode and light mode.

The primary interface should contain:

- Capture Chart button.
- Paste Screenshot button.
- Optional ticker entry.
- Analyze button.
- Overall technical sentiment gauge.
- Analytical confidence indicator.
- Original and annotated chart.
- Bullish and bearish evidence.
- Support and resistance table.
- Macroeconomic intelligence panel.
- Stock-specific news panel.
- Catalyst and risk alerts.
- Expandable detailed analytical report.

Use green for bullish information, red for bearish information, amber for mixed conditions, and neutral gray for unavailable information.

Do not rely exclusively on color to communicate sentiment.

Include a compact mode that displays only the chart classification, score, confidence, primary reasoning, and major risks.

Avoid excessive animations, unnecessary visual effects, and clutter.

The application should feel polished enough to be commercially released.

## 14. AI Model Architecture

Implement a modular AI provider architecture supporting interchangeable multimodal models.

Support, where compatible:

- OpenAI vision-capable models.
- Anthropic Claude vision-capable models.
- Google Gemini vision-capable models.
- Local multimodal models through Ollama.
- Local models through LM Studio or an OpenAI-compatible endpoint.

Do not hardcode the application to one specific model version.

Allow users to configure:

- AI provider.
- Model name.
- API endpoint.
- API key.
- Maximum token usage.
- Analysis quality.
- Request timeout.
- Maximum daily API expenditure.

Provide three analysis modes:

**Quick Scan:** Rapid chart classification and primary reasoning.

**Professional Analysis:** Complete technical analysis with optional news and macroeconomic intelligence.

**Deep Research:** More extensive data retrieval, cross-verification, historical confirmation, and scenario analysis.

Use deterministic calculations rather than LLM-generated arithmetic whenever reliable OHLCV market data is available.

Support local-only operation for chart analysis when a compatible local vision model is configured. Clearly indicate that live news requires network access.

## 15. Financial Data Architecture

Create interchangeable financial data adapters instead of tightly coupling the application to one provider.

Potential integrations include:

- Charles Schwab Trader API.
- Alpha Vantage.
- Finnhub.
- Financial Modeling Prep.
- Massive/Polygon.
- SEC EDGAR.
- FRED.
- Licensed financial news APIs.
- Permitted RSS news feeds.

Evaluate actual API capabilities, current pricing, rate limits, authentication requirements, and licensing restrictions before implementation.

Use free data tiers wherever practical.

Clearly identify delayed quotes versus real-time quotes.

Implement caching, request deduplication, rate limiting, retry logic, graceful API failure handling, and manual fallback options.

The application must remain usable for screenshot-based analysis even when financial data APIs are unavailable.

## 16. Lightweight Application Architecture

Prioritize minimal system resource consumption.

Use Tauri with a lightweight frontend such as Svelte and TypeScript, or an equally efficient architecture if benchmarking supports a better alternative.

Avoid Electron unless absolutely necessary.

Target Windows 11 initially, with macOS compatibility where practical.

Engineering goals:

- Installer below 30 MB where feasible, excluding optional AI models.
- Idle application memory below 100 MB where feasible.
- Application startup under two seconds on modern hardware.
- Responsive screenshot selection.
- Nonblocking background API requests.
- Minimal CPU consumption while idle.
- No unnecessary continuously running services.
- Lazy loading of secondary analytical panels.
- Optional system tray operation.

Benchmark these targets and report actual measured results rather than claiming unverified performance.

Do not bundle large AI models with the core application.

## 17. Advanced Optional Features

Implement these features only after the core application is stable:

- Analysis history stored locally.
- Side-by-side comparison of multiple stock charts.
- Comparison of current versus previous technical sentiment.
- Screenshot-based watchlists.
- User-defined scoring weights.
- Export reports as PDF, Markdown, or plain text.
- Copy analysis to clipboard.
- Configurable keyboard shortcuts.
- Optional technical score alerts.
- Optional earnings and economic catalyst warnings.
- Bullish and bearish divergence detection.
- Relative strength comparison against sector ETFs and major indices.
- Historical replay and scoring validation.
- Optional support and resistance alerts.
- Cost tracking for cloud AI requests.

Keep advanced functionality modular and disabled by default if it increases background resource consumption.

## 18. Security and Privacy

Store API credentials securely using Windows Credential Manager, macOS Keychain, or equivalent encrypted credential storage.

Never store API keys in plaintext configuration files or expose them in application logs.

Do not collect telemetry without explicit user consent.

Do not upload screenshots to cloud providers without disclosing that the selected analysis mode transmits images externally.

Provide a local-only analysis setting.

Allow users to delete screenshots and analytical history.

Sanitize logs and redact sensitive information.

Do not implement automated brokerage trading, order execution, or discretionary portfolio management.

Market data and news integrations should be read-only.

## 19. Mandatory Financial Disclaimer

Display a concise disclaimer at the bottom of every analytical report and provide a more detailed disclaimer in the application settings and first-launch experience.

Use the following wording:

"ChartLens AI is an educational and informational financial analysis tool. It is not a financial advisor, investment adviser, broker, or fiduciary. Its analyses are generated using artificial intelligence, technical indicators, market data, and third-party information, which may be incomplete, delayed, inaccurate, or incorrectly interpreted. Nothing provided by this application constitutes personalized investment advice, a recommendation to buy or sell securities, or a guarantee of future performance. Technical analysis scores represent analytical assessments, not probabilities of investment success. Investing involves risk, including the potential loss of principal. Users are responsible for independently verifying information and making their own investment decisions."

Ensure exported reports include the disclaimer.

## 20. Quality Assurance and Commercial-Grade Polish

Act as an independent senior QA engineering team before considering the application complete.

Test the following:

- Clear and blurry screenshots.
- Cropped and partially visible charts.
- Charts without ticker symbols.
- Charts without numerical price axes.
- Charts without identifiable timeframes.
- Dark and light chart backgrounds.
- Different charting platforms.
- Candlestick and line charts.
- Bullish, bearish, sideways, and conflicting market structures.
- Misidentified chart patterns.
- Missing technical indicators.
- Multiple monitor configurations.
- High-DPI displays.
- Internet disconnection.
- Invalid API credentials.
- API rate limiting.
- Stale market data.
- Conflicting news articles.
- Duplicate headlines.
- Incorrect ticker recognition.
- AI hallucinations.
- Prompt injection within external content.
- Unexpected or malformed AI responses.
- Memory leaks.
- Slow API responses.
- Windows and macOS compatibility where supported.

Create automated unit tests, integration tests, and end-to-end tests.

Build a benchmark collection of labeled bullish, bearish, neutral, and insufficient-data screenshots.

Evaluate classification consistency and pattern-recognition accuracy against independently labeled examples.

For historical validation, prevent look-ahead bias and use out-of-sample testing.

Do not claim predictive accuracy or trading profitability without appropriate validation.

## 21. Development and Deliverables

Complete the actual functioning application rather than simply providing a design document or static prototype.

Deliver:

1. Complete source code.
2. Functional screenshot capture system.
3. Multimodal chart analysis engine.
4. Transparent technical scoring engine.
5. Chart annotation engine.
6. Macroeconomic intelligence integration.
7. Optional stock-specific news integration.
8. Secure API configuration interface.
9. Professional user interface.
10. Automated test suite.
11. Windows executable and installer.
12. macOS build where feasible.
13. Beginner-friendly installation instructions.
14. API configuration instructions.
15. README documentation.
16. Dependency and license documentation.
17. Actual performance benchmarks.
18. Known limitations and unresolved issues.

Develop the application in modular phases, beginning with the screenshot analysis MVP.

Prioritize accuracy, security, speed, reliability, analytical transparency, and commercial-grade presentation over unnecessary feature expansion.

Do not leave placeholder buttons, fabricated data feeds, nonfunctional features, or simulated integrations in the production build.

Make this application feel like a compact institutional financial intelligence terminal that can be used daily without consuming significant system resources.