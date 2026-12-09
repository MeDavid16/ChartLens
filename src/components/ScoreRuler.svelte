<script lang="ts">
  // Seven classification bands on one ruler; the marker shows where this chart falls.
  import { classificationStyle } from "../lib/format";
  import type { Classification } from "../lib/types";
  let { score, classification, caption }: { score: number | null; classification: Classification; caption: string } = $props();
  const bands = [
    { from: 0, to: 15, tone: "bear", strong: true }, { from: 15, to: 30, tone: "bear" }, { from: 30, to: 45, tone: "bear", soft: true },
    { from: 45, to: 55, tone: "mixed" }, { from: 55, to: 70, tone: "bull", soft: true }, { from: 70, to: 85, tone: "bull" }, { from: 85, to: 100, tone: "bull", strong: true },
  ];
  let style = $derived(classificationStyle(classification));
</script>
<section class="ruler" aria-label="Technical score">
  <div class="headline tone-{style.tone}">
    <span class="icon" aria-hidden="true">{style.icon}</span>
    <span class="label">{style.label}</span>
    {#if score !== null}<span class="num">{score}</span><span class="of muted">/100</span>{/if}
  </div>
  <div class="track" class:empty={score === null}>
    {#each bands as b}
      <div class="band {b.tone}" class:strong={b.strong} class:soft={b.soft} style="left:{b.from}%;width:{b.to - b.from}%"></div>
    {/each}
    {#if score !== null}<div class="marker" style="left:{score}%"></div>{/if}
  </div>
  <div class="ticks muted" aria-hidden="true"><span>Bearish</span><span>Neutral</span><span>Bullish</span></div>
  <p class="caption muted">{score === null ? "Not enough visible evidence for a score. See limitations below." : caption}</p>
</section>
<style>
  .headline { display: flex; align-items: baseline; gap: 8px; }
  .icon { font-size: 18px; } .label { font-size: 20px; font-weight: 600; flex: 1; }
  .num { font-size: 40px; font-weight: 700; line-height: 1; } .of { font-size: 14px; }
  .track { position: relative; height: 12px; margin: 12px 0 4px; border-radius: 6px; overflow: visible; background: var(--panel-2); }
  .band { position: absolute; top: 0; bottom: 0; opacity: .55; }
  .band.soft { opacity: .3; } .band.strong { opacity: .85; }
  .band.bull { background: var(--bull); } .band.bear { background: var(--bear); } .band.mixed { background: var(--mixed); }
  .track.empty .band { background: var(--none); opacity: .25; }
  .band:first-child { border-radius: 6px 0 0 6px; } .band:last-child { border-radius: 0 6px 6px 0; }
  .marker { position: absolute; top: -6px; width: 4px; height: 24px; margin-left: -2px; background: var(--ink); border-radius: 2px; box-shadow: 0 0 0 2px var(--panel); }
  .ticks { display: flex; justify-content: space-between; font-size: 11px; }
  .caption { font-size: 12px; margin: 8px 0 0; }
</style>
