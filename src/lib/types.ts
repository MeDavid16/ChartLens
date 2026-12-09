// Mirrors crates/core serde output (snake_case).
export type Provenance = "visible" | "estimated" | "calculated" | "external" | "unknown";
export type Bias = "bullish" | "bearish" | "neutral";
export type Classification =
  | "strongly_bullish" | "bullish" | "moderately_bullish" | "neutral"
  | "moderately_bearish" | "bearish" | "strongly_bearish" | "insufficient_data";
export type Mode = "quick" | "professional" | "deep";
export type Stage = "preparing" | "reading" | "scoring" | "writing" | "done";

export interface Obs<T> { value: T; provenance: Provenance; evidence: string }
export interface BoxN { x: number; y: number; w: number; h: number }
export interface PatternObs { name: string; bias: Bias; clarity: number; bbox: BoxN | null }
export interface LineObs { x1: number; y1: number; x2: number; y2: number; label: string }
export interface Evidence { text: string; bias: Bias; provenance: Provenance }
export interface CategoryScore { category: string; subscore: number; support: number; evidence: Evidence[] }
export interface ScoreResult { score: number | null; classification: Classification; categories: CategoryScore[]; supported_weight: number }
export interface Confidence { value: number; level: "low" | "medium" | "high"; reasons: string[] }
export interface LevelRow { kind: "Support" | "Resistance"; price: number | null; y: number; provenance: Provenance; touches: number }
export interface Scenarios { bull: string; base: string; bear: string }
export interface Extraction {
  trendlines: LineObs[]; consolidation: BoxN[]; gaps: BoxN[];
  chart_patterns: PatternObs[]; candle_patterns: PatternObs[];
  indicators: { name: string; params: string | null; value: number | null; state: string | null; provenance: Provenance }[];
  date_range: Obs<string> | null; chart_type: string | null;
}
export interface Report {
  id: string; created_at: string; mode: Mode; provider: string;
  ticker: Obs<string> | null; timeframe: Obs<string> | null; price_shown: Obs<number> | null; last_price_estimate: number | null;
  score: ScoreResult; confidence: Confidence;
  primary_trend: string; momentum: string; volume: string; patterns: PatternObs[];
  bullish: Evidence[]; bearish: Evidence[]; conflicts: string[]; levels: LevelRow[];
  breakout_above: number | null; breakdown_below: number | null; invalidation: string[]; limitations: string[];
  summary: string; scenarios: Scenarios; summary_by_ai: boolean; integrity_notes: string[]; disclaimer: string;
  extraction: Extraction;
}
export interface AnalyzeResult { report: Report; image: string }
export type ProviderKind = "local" | "gemini" | "anthropic";
export interface ProviderConfig {
  id: string; kind: ProviderKind; label: string; endpoint: string; model: string;
  enabled: boolean; paid: boolean; usd_per_mtok_in: number; usd_per_mtok_out: number;
}
export interface Settings {
  hotkey: string; theme: "dark" | "light"; mode: Mode; local_only: boolean; daily_cap_usd: number;
  providers: ProviderConfig[]; first_launch_done: boolean; keep_history: boolean; compact_on_top: boolean;
}
export interface HistoryItem { id: string; created_at: string; ticker: string | null; classification: string; score: number | null }
export type CmdError = { kind: "message"; message: string } | { kind: "needs_consent"; message: string; label: string; est_usd: number };
