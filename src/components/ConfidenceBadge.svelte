<script lang="ts">
  import type { Confidence } from "../lib/types";
  let { c }: { c: Confidence } = $props();
  const word = { low: "Low", medium: "Medium", high: "High" };
</script>
<div class="conf">
  <span class="pips" aria-hidden="true">{#each [0, 1, 2] as i}<i class:on={i < { low: 1, medium: 2, high: 3 }[c.level]}></i>{/each}</span>
  <span><strong>{word[c.level]} confidence</strong> <span class="muted">({c.value}/100)</span></span>
</div>
{#if c.reasons.length}<ul class="reasons muted">{#each c.reasons as r}<li>{r}</li>{/each}</ul>{/if}
<style>
  .conf { display: flex; align-items: center; gap: 8px; }
  .pips { display: inline-flex; gap: 3px; } .pips i { width: 10px; height: 10px; border-radius: 2px; background: var(--rule); }
  .pips i.on { background: var(--signal); }
  .reasons { margin: 4px 0 0 18px; padding: 0; font-size: 12px; }
</style>
