<script lang="ts">
  import ProvenanceChip from "./ProvenanceChip.svelte";
  import type { Evidence } from "../lib/types";
  let { title, items, tone }: { title: string; items: Evidence[]; tone: "bull" | "bear" } = $props();
</script>
<div class="ev {tone}">
  <h2><span class="tone-{tone}" aria-hidden="true">{tone === "bull" ? "▲" : "▼"}</span> {title}</h2>
  {#if items.length === 0}<p class="muted none">None found</p>{/if}
  <ul>{#each items as e}<li><span>{e.text}</span> <ProvenanceChip p={e.provenance} /></li>{/each}</ul>
</div>
<style>
  .ev { border-left: 3px solid var(--rule); padding-left: 10px; }
  .ev.bull { border-left-color: var(--bull); } .ev.bear { border-left-color: var(--bear); }
  ul { list-style: none; margin: 0; padding: 0; } li { display: flex; justify-content: space-between; gap: 8px; padding: 3px 0; }
  .none { margin: 0; font-size: 13px; }
</style>
