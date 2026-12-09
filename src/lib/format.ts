import type { Classification, Provenance } from "./types";

export type Tone = "bull" | "bear" | "mixed" | "none";

export const CLASSIFICATIONS: Classification[] = [
  "strongly_bullish", "bullish", "moderately_bullish", "neutral",
  "moderately_bearish", "bearish", "strongly_bearish", "insufficient_data",
];

const STYLE: Record<Classification, { tone: Tone; icon: string; label: string }> = {
  strongly_bullish: { tone: "bull", icon: "▲▲", label: "Strongly bullish" },
  bullish: { tone: "bull", icon: "▲", label: "Bullish" },
  moderately_bullish: { tone: "bull", icon: "△", label: "Moderately bullish" },
  neutral: { tone: "mixed", icon: "◆", label: "Neutral or mixed" },
  moderately_bearish: { tone: "bear", icon: "▽", label: "Moderately bearish" },
  bearish: { tone: "bear", icon: "▼", label: "Bearish" },
  strongly_bearish: { tone: "bear", icon: "▼▼", label: "Strongly bearish" },
  insufficient_data: { tone: "none", icon: "?", label: "Insufficient data" },
};

export const classificationStyle = (c: Classification) => STYLE[c];

const nf = new Intl.NumberFormat("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 });

export function formatPrice(v: number | null | undefined, prov: Provenance): string {
  if (v === null || v === undefined || !Number.isFinite(v)) return "Unknown";
  return (prov === "estimated" ? "≈" : "") + nf.format(v);
}

export function provenanceLabel(p: Provenance): string {
  return { visible: "Read from chart", estimated: "Estimated", calculated: "Calculated", external: "External", unknown: "Unknown" }[p];
}

export const toneOfBias = (b: string): Tone => (b === "bullish" ? "bull" : b === "bearish" ? "bear" : "mixed");
