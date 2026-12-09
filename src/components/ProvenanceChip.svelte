<script lang="ts">
  import { provenanceLabel } from "../lib/format";
  import type { Provenance } from "../lib/types";
  let { p }: { p: Provenance } = $props();
</script>
<span class="chip {p}" title="Source: {provenanceLabel(p)}">{provenanceLabel(p)}</span>
<style>
  .chip { font-size: 11px; padding: 1px 6px; border-radius: 10px; border: 1px solid var(--rule); color: var(--muted); white-space: nowrap; }
  .visible, .calculated { border-color: var(--signal); color: var(--signal); }
  .estimated { border-style: dashed; }
</style>
