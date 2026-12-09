<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorOf } from "../lib/api";
  import type { AnalyzeResult, HistoryItem } from "../lib/types";
  let { onopen, onclose }: { onopen: (r: AnalyzeResult) => void; onclose: () => void } = $props();
  let items: HistoryItem[] = $state([]);
  let error = $state("");
  const load = async () => { items = await api.historyList().catch((e) => { error = errorOf(e).message; return []; }); };
  onMount(load);
  async function del(id: string) { await api.historyDelete(id); await load(); }
  async function delAll() { if (confirm("Delete every saved analysis and screenshot?")) { await api.historyDeleteAll(); await load(); } }
  async function open(id: string) { try { onopen(await api.historyLoad(id)); } catch (e) { error = errorOf(e).message; } }
</script>
<div class="page">
  <header><h1>History</h1><div class="grow"></div>{#if items.length}<button class="danger" onclick={delAll}>Delete all</button>{/if}<button onclick={onclose}>Back</button></header>
  {#if error}<p class="tone-bear">{error}</p>{/if}
  {#if items.length === 0}<p class="muted">No saved analyses yet. Each chart you analyse is saved here on this computer.</p>{/if}
  <table>
    <tbody>
      {#each items as h}
        <tr>
          <td>{new Date(h.created_at).toLocaleString()}</td><td><strong>{h.ticker ?? "—"}</strong></td><td>{h.classification}</td>
          <td class="num">{h.score ?? "—"}</td>
          <td class="act"><button onclick={() => open(h.id)}>Open</button><button onclick={() => del(h.id)} aria-label="Delete">Delete</button></td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
<style>
  .page { padding: 16px 20px; height: 100vh; overflow: auto; } header { display: flex; gap: 8px; align-items: center; }
  h1 { font-size: 20px; margin: 0 0 12px; } .grow { flex: 1; }
  table { width: 100%; border-collapse: collapse; } td { padding: 6px 8px; border-bottom: 1px solid var(--rule); } .num { text-align: right; }
  .act { text-align: right; white-space: nowrap; } .act button { margin-left: 6px; } .danger { border-color: var(--bear); color: var(--bear); }
</style>
