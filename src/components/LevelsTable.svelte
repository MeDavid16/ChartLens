<script lang="ts">
  import { formatPrice } from "../lib/format";
  import ProvenanceChip from "./ProvenanceChip.svelte";
  import type { Report } from "../lib/types";
  let { r }: { r: Report } = $props();
</script>
<h2>Support and resistance</h2>
{#if r.levels.length === 0}<p class="muted">No clear levels found.</p>{:else}
<table>
  <thead><tr><th>Level</th><th class="num">Price</th><th class="num">Touches</th><th>Source</th></tr></thead>
  <tbody>
    {#each r.levels as l}
      <tr><td class={l.kind === "Support" ? "tone-bull" : "tone-bear"}>{l.kind}</td><td class="num">{formatPrice(l.price, l.provenance)}</td><td class="num">{l.touches || "–"}</td><td><ProvenanceChip p={l.provenance} /></td></tr>
    {/each}
  </tbody>
</table>
{/if}
<dl>
  <div><dt>Breakout above</dt><dd>{formatPrice(r.breakout_above, "estimated")}</dd></div>
  <div><dt>Breakdown below</dt><dd>{formatPrice(r.breakdown_below, "estimated")}</dd></div>
</dl>
<style>
  table { width: 100%; border-collapse: collapse; font-size: 13px; }
  th { text-align: left; font-weight: 500; color: var(--muted); border-bottom: 1px solid var(--rule); padding: 4px 6px; }
  td { padding: 4px 6px; border-bottom: 1px solid var(--rule); } .num { text-align: right; }
  dl { display: flex; gap: 24px; margin: 10px 0 0; } dt { font-size: 12px; color: var(--muted); } dd { margin: 0; font-weight: 600; }
</style>
