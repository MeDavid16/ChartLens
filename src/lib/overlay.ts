import { formatPrice, type Tone } from "./format";
import type { LevelRow } from "./types";

export type OverlayToggles = { levels: boolean; trendlines: boolean; patterns: boolean; zones: boolean; candles: boolean };
export const ALL_ON: OverlayToggles = { levels: true, trendlines: true, patterns: true, zones: true, candles: true };

/** Estimated levels are dashed; only read-from-chart or calculated prices are solid. */
export function levelLine(l: LevelRow): { y: number; dashed: boolean; label: string; tone: Tone } {
  const dashed = !(l.provenance === "visible" || l.provenance === "calculated");
  const price = l.price === null ? "(no price)" : formatPrice(l.price, l.provenance);
  return { y: l.y, dashed, label: `${l.kind} ${price}`, tone: l.kind === "Support" ? "bull" : "bear" };
}
