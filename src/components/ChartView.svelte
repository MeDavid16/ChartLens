<script lang="ts">
  // The screenshot with an SVG annotation layer in image-fraction coordinates (0–1).
  import { ALL_ON, levelLine, type OverlayToggles } from "../lib/overlay";
  import { toneOfBias } from "../lib/format";
  import type { Report } from "../lib/types";
  let { image, report, ondropfile }: { image: string | null; report: Report | null; ondropfile: (f: File) => void } = $props();
  let annotated = $state(true);
  let show: OverlayToggles = $state({ ...ALL_ON });
  let dragging = $state(false);
  const toggles: [keyof OverlayToggles, string][] = [["levels", "Levels"], ["trendlines", "Trendlines"], ["zones", "Zones"], ["patterns", "Patterns"], ["candles", "Candles"]];
  let ex = $derived(report?.extraction);
  let candles = $derived((ex?.candle_patterns ?? []).filter((p) => p.clarity >= 0.6 && p.bbox));
  let patterns = $derived((ex?.chart_patterns ?? []).filter((p) => p.clarity >= 0.6 && p.bbox));
  const pct = (v: number) => `${(v * 100).toFixed(2)}%`;
  function drop(e: DragEvent) {
    e.preventDefault(); dragging = false;
    const f = e.dataTransfer?.files?.[0];
    if (f) ondropfile(f);
  }
</script>

<div class="chart" role="region" aria-label="Chart" class:dragging
  ondragover={(e) => { e.preventDefault(); dragging = true; }} ondragleave={() => (dragging = false)} ondrop={drop}>
  {#if image}
    <div class="frame">
      <img src={image} alt="Captured chart" />
      {#if report && annotated}
        <svg viewBox="0 0 1 1" preserveAspectRatio="none" aria-hidden="true">
          {#if show.zones}
            {#each ex?.consolidation ?? [] as z}<rect class="zone" x={z.x} y={z.y} width={z.w} height={z.h} />{/each}
          {/if}
          {#if show.levels}
            {#each report.levels as l}
              {@const ln = levelLine(l)}
              <line class="lvl {ln.tone}" class:dashed={ln.dashed} x1="0" x2="1" y1={ln.y} y2={ln.y} />
            {/each}
          {/if}
          {#if show.trendlines}
            {#each ex?.trendlines ?? [] as t}<line class="trend" x1={t.x1} y1={t.y1} x2={t.x2} y2={t.y2} />{/each}
          {/if}
          {#if show.patterns}
            {#each patterns as p}<rect class="pat {toneOfBias(p.bias)}" x={p.bbox!.x} y={p.bbox!.y} width={p.bbox!.w} height={p.bbox!.h} />{/each}
          {/if}
          {#if show.candles}
            {#each candles as p}<rect class="pat {toneOfBias(p.bias)}" x={p.bbox!.x} y={p.bbox!.y} width={p.bbox!.w} height={p.bbox!.h} />{/each}
          {/if}
        </svg>
        <div class="labels">
          {#if show.levels}{#each report.levels as l}{@const ln = levelLine(l)}<span class="tag {ln.tone}" style="top:{pct(ln.y)}">{ln.label}</span>{/each}{/if}
          {#if show.patterns}{#each patterns as p}<span class="ptag" style="left:{pct(p.bbox!.x)};top:{pct(p.bbox!.y)}">{p.name}</span>{/each}{/if}
          {#if show.candles}{#each candles as p}<span class="ptag" style="left:{pct(p.bbox!.x)};top:{pct(p.bbox!.y)}">{p.name}</span>{/each}{/if}
        </div>
      {/if}
    </div>
    {#if report}
      <div class="controls">
        <div class="seg" role="group" aria-label="View">
          <button class:on={!annotated} onclick={() => (annotated = false)}>Original</button>
          <button class:on={annotated} onclick={() => (annotated = true)}>Annotated</button>
        </div>
        {#if annotated}
          {#each toggles as [k, label]}<label><input type="checkbox" bind:checked={show[k]} /> {label}</label>{/each}
          <span class="muted legend">Dashed = estimated position</span>
        {/if}
      </div>
    {/if}
  {:else}
    <div class="empty">
      <p class="big">Capture a chart to begin</p>
      <p class="muted">Press your capture hotkey anywhere, paste a screenshot, or drop an image here.</p>
    </div>
  {/if}
</div>

<style>
  .chart { display: flex; flex-direction: column; gap: 8px; min-height: 0; height: 100%; }
  .chart.dragging { outline: 2px dashed var(--signal); outline-offset: -4px; }
  .frame { position: relative; align-self: flex-start; max-width: 100%; max-height: calc(100% - 44px); }
  img { display: block; max-width: 100%; max-height: 100%; object-fit: contain; border-radius: var(--radius-s); }
  svg, .labels { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  svg * { vector-effect: non-scaling-stroke; fill: none; stroke-width: 1.5; }
  .lvl.bull { stroke: var(--bull); } .lvl.bear { stroke: var(--bear); } .dashed { stroke-dasharray: 6 4; }
  .trend { stroke: var(--signal); stroke-width: 1.5; }
  .zone { fill: var(--mixed); fill-opacity: .12; stroke: var(--mixed); stroke-opacity: .5; stroke-dasharray: 3 3; }
  .pat { fill-opacity: .08; stroke-width: 1.5; } .pat.bull { stroke: var(--bull); fill: var(--bull); } .pat.bear { stroke: var(--bear); fill: var(--bear); } .pat.mixed { stroke: var(--mixed); fill: var(--mixed); }
  .tag { position: absolute; right: 4px; transform: translateY(-100%); font-size: 11px; padding: 0 4px; background: color-mix(in srgb, var(--panel) 80%, transparent); border-radius: 3px; }
  .tag.bull { color: var(--bull); } .tag.bear { color: var(--bear); }
  .ptag { position: absolute; transform: translateY(-100%); font-size: 11px; padding: 0 4px; background: color-mix(in srgb, var(--panel) 80%, transparent); border-radius: 3px; }
  .controls { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; font-size: 13px; }
  .seg { display: inline-flex; } .seg button { border-radius: 0; } .seg button:first-child { border-radius: 4px 0 0 4px; } .seg button:last-child { border-radius: 0 4px 4px 0; }
  .seg button.on { background: var(--signal); color: var(--on-signal); border-color: var(--signal); }
  .legend { font-size: 12px; }
  .empty { flex: 1; display: grid; place-content: center; text-align: center; border: 1px dashed var(--rule); border-radius: var(--radius-m); padding: 40px; }
  .big { font-size: 18px; font-weight: 600; margin: 0 0 4px; }
</style>
